use crate::text_input::TextInputBackend;
use enigo::{Enigo, Keyboard, Settings};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    Security::{
        GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL,
        TOKEN_QUERY, TokenIntegrityLevel,
    },
    System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
};

pub(crate) struct WindowsTextInputBackend;

fn integrity(process: HANDLE) -> Option<u32> {
    // The token label includes a variable-length SID. Keep the buffer pointer-aligned.
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut buffer = [0usize; 64];
        let mut size = 0;
        let ok = GetTokenInformation(
            token,
            TokenIntegrityLevel,
            buffer.as_mut_ptr().cast(),
            std::mem::size_of_val(&buffer) as u32,
            &mut size,
        );
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let sid = (*buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let index = (*GetSidSubAuthorityCount(sid)).checked_sub(1)?;
        Some(*GetSidSubAuthority(sid, index.into()))
    }
}

impl TextInputBackend for WindowsTextInputBackend {
    fn can_type(&self) -> bool {
        unsafe {
            let mut pid = 0;
            if GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) == 0 {
                return false;
            }
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return false;
            }
            let target = integrity(process);
            CloseHandle(process);
            matches!((target,integrity(GetCurrentProcess())),(Some(other),Some(own)) if other<=own)
        }
    }
    fn request_type_access(&mut self) {}
    fn type_text(&mut self, text: &str) -> Result<(), String> {
        Enigo::new(&Settings::default())
            .map_err(|e| e.to_string())?
            .text(text)
            .map_err(|e| e.to_string())
    }
    fn copy_to_clipboard(&mut self, text: &str) -> Result<(), String> {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_text(text))
            .map_err(|e| format!("Could not copy Dictation text to the clipboard: {e}"))
    }
}

pub fn overlay_message(error: String) -> String {
    if error == "No speech detected"
        || error.starts_with("Copied to clipboard")
        || error.starts_with("Text may not have been fully inserted")
        || error.starts_with("Could not copy Dictation text")
    {
        error
    } else {
        "Dictation failed".into()
    }
}
