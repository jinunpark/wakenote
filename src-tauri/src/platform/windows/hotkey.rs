use crate::dictation::{
    DictationHotkeyMode, DictationModifierShortcuts, DictationShortcutEvent, ModifierShortcut,
    PhysicalModifierKey::*,
};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

fn sample(down: impl Fn(u16) -> bool) -> ModifierShortcut {
    let [lc, rc, la, ra, ls, rs, lw, rw] = [
        VK_LCONTROL,
        VK_RCONTROL,
        VK_LMENU,
        VK_RMENU,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_LWIN,
        VK_RWIN,
    ]
    .map(down);
    let mut keys = [
        (lc, LeftControl),
        (rc, RightControl),
        (la, LeftAlt),
        (ra, RightAlt),
        (ls, LeftShift),
        (rs, RightShift),
        (lw, LeftCommand),
        (rw, RightCommand),
    ]
    .into_iter()
    .filter_map(|(pressed, key)| pressed.then_some(key));
    match (keys.next(), keys.next()) {
        (Some(key), None) => ModifierShortcut::Physical(key),
        _ => ModifierShortcut::new(lc || rc, la || ra, ls || rs, lw || rw),
    }
}

pub fn current() -> ModifierShortcut {
    sample(|key| unsafe { GetAsyncKeyState(key.into()) < 0 })
}

pub fn install(
    runtime: Arc<Mutex<DictationModifierShortcuts>>,
    dispatch: impl Fn(DictationShortcutEvent, DictationHotkeyMode) + Send + 'static,
) -> Result<(), String> {
    thread::Builder::new()
        .name("dictation-modifier-shortcut".into())
        .spawn(move || {
            loop {
                let events = runtime
                    .lock()
                    .map(|mut r| r.handle_modifiers(current()))
                    .unwrap_or_default();
                for (event, mode) in events {
                    dispatch(event, mode);
                }
                thread::sleep(Duration::from_millis(15));
            }
        })
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_dictation_modifier_events() {
        use DictationShortcutEvent::{Pressed, Released};
        let mode = DictationHotkeyMode::Hold;
        for (shortcut, keys) in [
            ("ctrl+shift", vec![VK_LCONTROL, VK_RSHIFT]),
            ("rightctrl", vec![VK_RCONTROL]),
        ] {
            let mut runtime = DictationModifierShortcuts::default();
            runtime
                .register(
                    crate::dictation::modifier_shortcut(shortcut)
                        .unwrap()
                        .unwrap(),
                    mode,
                )
                .unwrap();
            // Registration latches the shortcut until the first idle poll.
            assert!(runtime.handle_modifiers(sample(|_| false)).is_empty());
            let pressed = sample(|key| keys.contains(&key));
            assert_eq!(pressed.canonical_string().as_deref(), Some(shortcut));
            assert_eq!(runtime.handle_modifiers(pressed), vec![(Pressed, mode)]);
            assert!(runtime.handle_modifiers(pressed).is_empty());
            assert_eq!(
                runtime.handle_modifiers(sample(|_| false)),
                vec![(Released, mode)]
            );
        }
    }
}
