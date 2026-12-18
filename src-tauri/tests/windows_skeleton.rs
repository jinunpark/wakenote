#![cfg(windows)]

use std::path::PathBuf;
use wakenote::settings::{AppSettings, expand_user_path};

#[test]
fn expand_user_path_with_only_userprofile() {
    assert!(std::env::var_os("HOME").is_none());
    let profile = PathBuf::from(std::env::var_os("USERPROFILE").unwrap());
    assert_eq!(expand_user_path("~"), profile);
    assert_eq!(expand_user_path("~/models"), profile.join("models"));
    assert_eq!(expand_user_path(r"~\models"), profile.join("models"));
}

#[test]
fn windows_defaults() {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    let settings = AppSettings::default();
    assert!(settings.show_tray_icon);
    assert_eq!(
        PathBuf::from(settings.model_directory),
        local.join(r"WakeNote\models")
    );
}

#[test]
fn overlay_is_nonactivating_and_click_through() {
    use windows::Win32::UI::WindowsAndMessaging::*;
    let style = wakenote::platform::windows::overlay::extended_style(WS_EX_TOPMOST);
    for flag in [
        WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
        WS_EX_LAYERED,
        WS_EX_TRANSPARENT,
        WS_EX_TOPMOST,
    ] {
        assert!(style.contains(flag));
    }
}

#[test]
fn recycle_result_controls_bundle_and_day_index() {
    use std::fs;
    use wakenote::{commands::refresh_transcript_day_index_for_recording_path, trash::*};
    for fail in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let day = root.path().join("20260807");
        fs::create_dir(&day).unwrap();
        let audio = day.join("260807-120000-mic.m4a");
        let paths = ["m4a", "txt", "json", "error.txt"].map(|ext| audio.with_extension(ext));
        for path in &paths {
            fs::write(path, "recording").unwrap();
        }
        let entries = || {
            let index: serde_json::Value =
                serde_json::from_slice(&fs::read(day.join("all.json")).unwrap()).unwrap();
            index["entries"].as_array().unwrap().clone()
        };
        refresh_transcript_day_index_for_recording_path(&audio).unwrap();
        assert_eq!(entries().len(), 1);
        let bundle = move_recording_bundle_to_trash(&audio).unwrap().unwrap();
        let bin = root.path().join("bin");
        let result = finish_trashed_bundle_with(&bundle, |bundle| {
            assert!(entries().is_empty());
            if fail {
                return Err("recycle failed".into());
            }
            fs::rename(&bundle.trash_path, &bin).map_err(|e| e.to_string())
        });
        assert_eq!(result.is_err(), fail);
        assert!(!bundle.trash_path.exists());
        for path in paths {
            assert_eq!(path.exists(), fail);
            let location = if fail {
                path
            } else {
                bin.join(path.file_name().unwrap())
            };
            assert_eq!(fs::read_to_string(location).unwrap(), "recording");
        }
        if fail {
            assert_eq!(entries()[0]["text"], "recording");
        } else {
            assert!(entries().is_empty());
        }
    }
}
