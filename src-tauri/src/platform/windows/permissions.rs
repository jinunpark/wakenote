use crate::permissions::{PermissionGrantStatus, PermissionState};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};

fn consent(key: &str) -> Option<String> {
    let key = super::wide(key.as_ref());
    let mut value = [0u16; 32];
    let mut size = std::mem::size_of_val(&value) as u32;
    // RegGetValueW takes the buffer size in bytes and terminates REG_SZ.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            windows_sys::core::w!("Value"),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            value.as_mut_ptr().cast(),
            &mut size,
        )
    };
    (status == 0).then(|| {
        String::from_utf16_lossy(&value)
            .trim_end_matches(char::from(0))
            .to_owned()
    })
}

pub fn microphone() -> PermissionGrantStatus {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";
    match (
        consent(KEY).as_deref(),
        consent(&format!(r"{KEY}\NonPackaged")).as_deref(),
    ) {
        (Some("Deny"), _) | (_, Some("Deny")) => PermissionGrantStatus::Denied,
        (Some("Allow"), _) | (_, Some("Allow")) => PermissionGrantStatus::Granted,
        _ => PermissionGrantStatus::Unknown,
    }
}

pub fn granted() -> PermissionState {
    PermissionState {
        status: PermissionGrantStatus::Granted,
        label: "Allowed",
        detail: "Windows requires no separate permission.",
        can_request: false,
        can_open_settings: false,
    }
}

#[test]
fn windows_permissions() {
    let snapshot = crate::permissions::permission_snapshot();
    for state in [snapshot.accessibility, snapshot.screen_recording] {
        assert_eq!(state.status, PermissionGrantStatus::Granted);
        assert!(!state.can_request && !state.can_open_settings);
    }
    assert!(!snapshot.microphone.can_request && snapshot.microphone.can_open_settings);
    assert_eq!(
        crate::permissions::microphone_permission_settings_request().target,
        "ms-settings:privacy-microphone"
    );
}

pub fn snapshot() -> crate::permissions::AppPermissions {
    let mut microphone = crate::permissions::microphone_permission_state_for_status(microphone());
    microphone.can_request = false;
    microphone.can_open_settings = true;
    if microphone.status != PermissionGrantStatus::Granted {
        microphone.detail = "Check microphone access for desktop apps in Windows Settings.";
    }
    crate::permissions::AppPermissions {
        accessibility: granted(),
        screen_recording: granted(),
        microphone,
    }
}
