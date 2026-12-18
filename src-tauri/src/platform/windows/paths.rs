use std::path::PathBuf;

pub fn model_directory() -> String {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("Windows requires LOCALAPPDATA"))
        .join("WakeNote")
        .join("models")
        .to_string_lossy()
        .into_owned()
}
