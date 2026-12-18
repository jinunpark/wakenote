#[cfg(windows)]
pub mod windows;

#[derive(serde::Serialize)]
pub struct PlatformCapabilities {
    platform: &'static str,
    supports_dock_icon: bool,
    supports_menu_bar_level: bool,
    supports_permission_drag_shelf: bool,
    supports_updater: bool,
    supports_per_app_system_audio: bool,
}

pub fn capabilities() -> PlatformCapabilities {
    let mac = cfg!(target_os = "macos");
    PlatformCapabilities {
        platform: std::env::consts::OS,
        supports_dock_icon: mac,
        supports_menu_bar_level: mac,
        supports_permission_drag_shelf: mac,
        supports_updater: mac,
        supports_per_app_system_audio: mac,
    }
}

pub fn command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    windows::process::no_window(&mut command);
    command
}

pub fn opener() -> &'static str {
    if cfg!(windows) {
        "explorer.exe"
    } else {
        "/usr/bin/open"
    }
}
