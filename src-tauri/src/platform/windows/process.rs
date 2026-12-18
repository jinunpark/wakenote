use std::os::windows::process::CommandExt;
use std::process::Command;

pub fn no_window(command: &mut Command) -> &mut Command {
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    command.creation_flags(CREATE_NO_WINDOW)
}
