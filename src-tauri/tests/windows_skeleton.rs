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
