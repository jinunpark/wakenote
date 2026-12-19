pub mod audio_cue;
mod audio_target;
pub mod hotkey;
pub mod microphone_level;
pub mod overlay;
pub mod paths;
pub mod permissions;
pub mod process;
pub mod system_audio;
pub mod text_input;
pub mod trash;

struct ComApartment(bool);

impl ComApartment {
    fn enter() -> windows::core::Result<Self> {
        let hr = wasapi::initialize_mta();
        // A Tauri UI thread may already own a single-threaded apartment.
        if hr == windows::Win32::Foundation::RPC_E_CHANGED_MODE {
            return Ok(Self(false));
        }
        hr.ok()?;
        Ok(Self(true))
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { wasapi::deinitialize() };
        }
    }
}

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain([0]).collect()
}

pub fn open(target: impl AsRef<std::ffi::OsStr>) -> Result<(), String> {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let target = wide(target.as_ref());
    // The target is NUL-terminated and lives through the synchronous API call.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if result <= 32 {
        Err(format!("ShellExecuteW failed ({result})"))
    } else {
        Ok(())
    }
}

pub fn reveal(path: &Path, select: bool) -> Result<(), String> {
    if !select {
        return open(path);
    }
    super::command("explorer.exe")
        .arg("/select,")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn free_space(path: &Path) -> std::io::Result<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let path = wide(path.as_os_str());
    let mut bytes = 0;
    // Query bytes available to this caller, ignoring volume-wide totals.
    if unsafe { GetDiskFreeSpaceExW(path.as_ptr(), &mut bytes, null_mut(), null_mut()) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(bytes)
}
