use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

pub fn extended_style(current: WINDOW_EX_STYLE) -> WINDOW_EX_STYLE {
    current | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT
}

pub fn show(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let hwnd = HWND(window.hwnd()?.0);
    // Apply before every show because the window backend can rewrite extended styles.
    unsafe {
        let current = WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32);
        let style = extended_style(current);
        if current != style {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style.0 as isize);
            if !WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32).contains(style) {
                return Err(
                    std::io::Error::other("Failed to set non-activating overlay styles").into(),
                );
            }
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

pub fn hide(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    // Native show bypasses Tao's visibility flag, so Tao can skip a matching hide.
    let hwnd = HWND(window.hwnd()?.0);
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    Ok(())
}
