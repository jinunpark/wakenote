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
