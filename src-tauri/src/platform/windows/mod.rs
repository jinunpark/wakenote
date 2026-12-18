pub mod audio_cue;
mod audio_target;
pub mod hotkey;
pub mod microphone_level;
pub mod paths;
pub mod process;
pub mod system_audio;
pub mod text_input;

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
