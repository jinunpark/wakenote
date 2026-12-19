use std::path::Path;
use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::HSTRING,
};

pub fn recycle(path: &Path) -> Result<(), String> {
    // Shell file operations require an STA, irrespective of the caller's apartment.
    let path = HSTRING::from(path.as_os_str());
    std::thread::Builder::new()
        .spawn(move || unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|e| e.to_string())?;
            let result = recycle_in_apartment(&path);
            CoUninitialize();
            result.map_err(|e| e.to_string())
        })
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "Recycle Bin thread failed".to_string())?
}

fn recycle_in_apartment(path: &HSTRING) -> windows::core::Result<()> {
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(path, None)?;
        let operation: IFileOperation =
            CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
        operation.SetOperationFlags(
            FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE | FOF_SILENT | FOF_NOCONFIRMATION | FOF_NOERRORUI,
        )?;
        operation.DeleteItem(&item, None)?;
        operation.PerformOperations()?;
        if operation.GetAnyOperationsAborted()?.as_bool() {
            return Err(windows::core::Error::new(
                windows::Win32::Foundation::E_ABORT,
                "Recycle Bin move aborted",
            ));
        }
        Ok(())
    }
}
