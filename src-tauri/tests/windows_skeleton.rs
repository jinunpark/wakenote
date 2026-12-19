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

#[path = "../src/platform/windows/audio_target.rs"]
mod audio_target;

#[test]
fn loopback_scope_depends_on_build_and_target() {
    use audio_target::application_target;
    assert_eq!(application_target(20347, Some(7)), None);
    assert_eq!(application_target(20348, Some(7)), Some(7));
    assert_eq!(application_target(22621, Some(7)), Some(7));
    assert_eq!(application_target(22621, None), None);
}

#[test]
fn browser_audio_includes_the_same_image_tree_only() {
    let table = [
        (4, (3, "chrome.exe".into())),
        (3, (2, "Chrome.exe".into())),
        (2, (1, "chrome.exe".into())),
        (1, (0, "explorer.exe".into())),
    ]
    .into();
    assert_eq!(audio_target::root_pid(4, &table), 2);
}

#[test]
fn microphone_endpoint_id_survives_settings_json() {
    let json = serde_json::json!({"id":"input-0-mic","label":"Mic","core_audio_uid":"{0.0.1.00000000}.{1234}"});
    let entry: wakenote::settings::CaptureMicrophoneEntry =
        serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(entry).unwrap(), json);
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

#[test]
fn windows_ignores_stale_local_qwen_choices_and_keeps_whisper_and_cloud() {
    use wakenote::commands::AppBackend;
    let tmp = tempfile::tempdir().unwrap();
    let models = tmp.path().join("models");
    std::fs::create_dir(&models).unwrap();
    let saved = serde_json::json!({
        "model_directory": models,
        "selected_model": "qwen3-asr-0.6b",
        "meeting_model": "qwen3-asr-1.7b",
        "transcription_options": { "cost_limit_fallback_model_id": "qwen3-asr-1.7b" },
        "auto_transcript_input_model": "qwen3-asr-0.6b",
        "dictation_model": "qwen3-asr-1.7b"
    });
    std::fs::write(tmp.path().join("settings.json"), saved.to_string()).unwrap();
    let backend = AppBackend::load_from_dir(tmp.path()).unwrap();
    let settings = backend.settings();
    assert_eq!(settings.selected_model, "whisper-medium");
    assert_eq!(settings.effective_meeting_model(), "whisper-medium");
    assert!(settings.auto_transcript_input_model.is_empty());
    assert!(
        settings
            .transcription_options
            .cost_limit_fallback_model_id
            .is_none()
    );
    assert!(settings.dictation_model.is_empty());
    for malformed in [false, true] {
        if malformed {
            std::fs::write(models.join("model-registry.json"), "{").unwrap();
        }
        let registry = backend.model_registry();
        assert!(registry.iter().all(|m| m.provider_runtime != "qwen3-asr"));
        assert!(registry.iter().any(|m| m.id == "whisper-medium"));
        assert!(
            registry
                .iter()
                .any(|m| m.id == "openrouter-qwen3-asr-flash")
        );
    }
}

#[test]
fn queued_whisper_job_becomes_runnable_when_download_finishes() {
    use wakenote::commands::AppBackend;
    use wakenote::models::ModelStore;
    use wakenote::settings::SettingsPatch;

    let tmp = tempfile::tempdir().unwrap();
    let mut backend = AppBackend::default();
    backend.update_settings(SettingsPatch {
        model_directory: Some(tmp.path().to_string_lossy().into_owned()),
        transcription_enabled: Some(true),
        ..SettingsPatch::default()
    });
    let audio = tmp.path().join("pending.wav");
    std::fs::write(&audio, b"fixture").unwrap();
    backend.enqueue_audio_file(audio, Some("whisper-medium".into()));
    let mut prepared = backend.prepare_model_download("whisper-medium").unwrap();
    assert!(!backend.should_process_transcriptions());

    // Use a tiny local payload to exercise installation without running inference.
    prepared.model.checksum_sha256 =
        Some("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".into());
    ModelStore::new(tmp.path())
        .download_model_with(&prepared.model, |_| {
            Ok(std::io::Cursor::new(b"hello".to_vec()))
        })
        .unwrap();
    assert!(backend.should_process_transcriptions());
    let started = backend.start_next_transcription_job().unwrap();
    assert_eq!(started.job.model_id, "whisper-medium");
}
