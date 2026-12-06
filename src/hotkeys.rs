use std::mem::zeroed;
use std::ptr::null_mut;
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TryRecvError};
use std::thread::{self, JoinHandle};

use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PostThreadMessageW, MSG, WM_HOTKEY, WM_QUIT,
};

use crate::config::HotkeysConfig;

const TOGGLE_ID: i32 = 1;
const RESTORE_ID: i32 = 2;

#[derive(Clone, Debug)]
pub enum HotkeyEvent {
    ToggleForeground,
    RestoreForeground,
    Error(String),
}

pub struct HotkeyManager {
    events: Receiver<HotkeyEvent>,
    thread_id: Option<u32>,
    thread: Option<JoinHandle<()>>,
}

impl HotkeyManager {
    pub fn start(config: &HotkeysConfig) -> Self {
        let (sender, events) = mpsc::channel();
        if !config.enabled {
            return Self {
                events,
                thread_id: None,
                thread: None,
            };
        }

        let toggle = match parse_hotkey(&config.toggle_foreground) {
            Ok(value) => value,
            Err(error) => {
                let _ = sender.send(HotkeyEvent::Error(error));
                return Self {
                    events,
                    thread_id: None,
                    thread: None,
                };
            }
        };
        let restore = match parse_hotkey(&config.restore_foreground) {
            Ok(value) => value,
            Err(error) => {
                let _ = sender.send(HotkeyEvent::Error(error));
                return Self {
                    events,
                    thread_id: None,
                    thread: None,
                };
            }
        };

        let (ready_sender, ready_receiver) = mpsc::sync_channel(1);
        let thread = thread::spawn(move || {
            run_hotkeys(toggle, restore, sender, ready_sender);
        });
        let (thread_id, registration_error) = ready_receiver
            .recv()
            .unwrap_or((0, Some("Hotkey thread failed to start.".into())));

        if registration_error.is_some() {
            let _ = thread.join();
            return Self {
                events,
                thread_id: None,
                thread: None,
            };
        }

        Self {
            events,
            thread_id: Some(thread_id),
            thread: Some(thread),
        }
    }

    pub fn try_recv(&self) -> Result<HotkeyEvent, TryRecvError> {
        self.events.try_recv()
    }

    pub fn stop(&mut self) {
        if let Some(thread_id) = self.thread_id.take() {
            unsafe {
                PostThreadMessageW(thread_id, WM_QUIT, 0, 0);
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_hotkeys(
    toggle: (u32, u32),
    restore: (u32, u32),
    sender: Sender<HotkeyEvent>,
    ready: SyncSender<(u32, Option<String>)>,
) {
    let thread_id = unsafe { GetCurrentThreadId() };
    let mut registered = Vec::new();
    let mut error = None;

    if unsafe { RegisterHotKey(null_mut(), TOGGLE_ID, toggle.0, toggle.1) } == 0 {
        error = Some(format!("Could not register {}.", hotkey_label(toggle)));
    } else {
        registered.push(TOGGLE_ID);
    }

    if error.is_none() {
        if unsafe { RegisterHotKey(null_mut(), RESTORE_ID, restore.0, restore.1) } == 0 {
            error = Some(format!("Could not register {}.", hotkey_label(restore)));
        } else {
            registered.push(RESTORE_ID);
        }
    }

    if let Some(error) = error {
        for id in registered {
            unsafe {
                UnregisterHotKey(null_mut(), id);
            }
        }
        let _ = sender.send(HotkeyEvent::Error(error.clone()));
        let _ = ready.send((thread_id, Some(error)));
        return;
    }

    let _ = ready.send((thread_id, None));

    let mut message: MSG = unsafe { zeroed() };
    loop {
        let result = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
        if result <= 0 {
            break;
        }
        if message.message == WM_HOTKEY {
            match message.wParam as i32 {
                TOGGLE_ID => {
                    let _ = sender.send(HotkeyEvent::ToggleForeground);
                }
                RESTORE_ID => {
                    let _ = sender.send(HotkeyEvent::RestoreForeground);
                }
                _ => {}
            }
        }
    }

    for id in [TOGGLE_ID, RESTORE_ID] {
        unsafe {
            UnregisterHotKey(null_mut(), id);
        }
    }
}

fn hotkey_label(hotkey: (u32, u32)) -> String {
    let mut parts = Vec::new();
    if hotkey.0 & MOD_CONTROL != 0 {
        parts.push("Ctrl");
    }
    if hotkey.0 & MOD_ALT != 0 {
        parts.push("Alt");
    }
    if hotkey.0 & MOD_SHIFT != 0 {
        parts.push("Shift");
    }
    if hotkey.0 & MOD_WIN != 0 {
        parts.push("Win");
    }
    parts.push("key");
    parts.join("+")
}

fn parse_hotkey(text: &str) -> Result<(u32, u32), String> {
    let mut modifiers = 0u32;
    let mut key = None;

    for part in text.split('+') {
        let part = part.trim();
        if part.is_empty() {
            return Err(format!("Invalid hotkey '{text}'."));
        }
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= MOD_CONTROL,
            "alt" => modifiers |= MOD_ALT,
            "shift" => modifiers |= MOD_SHIFT,
            "win" | "super" | "meta" => modifiers |= MOD_WIN,
            _ => {
                if key.is_some() {
                    return Err(format!("Hotkey '{text}' has more than one key."));
                }
                key = Some(parse_key(part)?);
            }
        }
    }

    let key = key.ok_or_else(|| format!("Hotkey '{text}' has no key."))?;
    if modifiers == 0 {
        return Err(format!("Hotkey '{text}' needs Ctrl, Alt, Shift, or Win."));
    }
    Ok((modifiers, key))
}

fn parse_key(text: &str) -> Result<u32, String> {
    let upper = text.to_ascii_uppercase();
    if upper.len() == 1 {
        let byte = upper.as_bytes()[0];
        if byte.is_ascii_alphanumeric() {
            return Ok(byte as u32);
        }
    }

    if let Some(number) = upper.strip_prefix('F') {
        if let Ok(number) = number.parse::<u32>() {
            if (1..=24).contains(&number) {
                return Ok(0x70 + number - 1);
            }
        }
    }

    let code = match upper.as_str() {
        "SPACE" => 0x20,
        "TAB" => 0x09,
        "ENTER" | "RETURN" => 0x0D,
        "ESC" | "ESCAPE" => 0x1B,
        "BACKSPACE" => 0x08,
        "INSERT" | "INS" => 0x2D,
        "DELETE" | "DEL" => 0x2E,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" | "PGUP" => 0x21,
        "PAGEDOWN" | "PGDN" => 0x22,
        "LEFT" => 0x25,
        "UP" => 0x26,
        "RIGHT" => 0x27,
        "DOWN" => 0x28,
        "`" => 0xC0,
        "-" => 0xBD,
        "=" => 0xBB,
        "[" => 0xDB,
        "]" => 0xDD,
        "\\" => 0xDC,
        ";" => 0xBA,
        "'" => 0xDE,
        "," => 0xBC,
        "." => 0xBE,
        "/" => 0xBF,
        _ => return Err(format!("Unknown hotkey key '{text}'.")),
    };
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::{parse_hotkey, MOD_ALT, MOD_CONTROL, MOD_SHIFT};

    #[test]
    fn parses_modifiers_and_letter() {
        assert_eq!(
            parse_hotkey("Ctrl+Alt+B").expect("valid hotkey"),
            (MOD_CONTROL | MOD_ALT, 'B' as u32)
        );
        assert_eq!(
            parse_hotkey("Shift+F10").expect("valid hotkey"),
            (MOD_SHIFT, 0x79)
        );
    }

    #[test]
    fn rejects_incomplete_hotkeys() {
        assert!(parse_hotkey("B").is_err());
        assert!(parse_hotkey("Ctrl+").is_err());
        assert!(parse_hotkey("Ctrl+Alt+B+C").is_err());
        assert!(parse_hotkey("Ctrl+Alt+NotAKey").is_err());
    }
}
