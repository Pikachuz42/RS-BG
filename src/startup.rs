use std::mem::size_of;
use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "Borderless";

pub fn is_enabled() -> bool {
    let key_name = wide(RUN_KEY);
    let value_name = wide(VALUE_NAME);
    unsafe {
        let mut key: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key_name.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return false;
        }
        let mut size = 0u32;
        let result = RegQueryValueExW(
            key,
            value_name.as_ptr(),
            null(),
            null_mut(),
            null_mut(),
            &mut size,
        );
        RegCloseKey(key);
        result == 0
    }
}

pub fn set_enabled(enabled: bool, minimized: bool) -> Result<(), String> {
    let key_name = wide(RUN_KEY);
    let value_name = wide(VALUE_NAME);

    if enabled {
        let command = command_line(minimized);
        let command = wide(&command);
        unsafe {
            let mut key: HKEY = null_mut();
            let result = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                key_name.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                null(),
                &mut key,
                null_mut(),
            );
            if result != 0 {
                return Err(format!(
                    "Could not open the Windows startup key ({result})."
                ));
            }
            let result = RegSetValueExW(
                key,
                value_name.as_ptr(),
                0,
                REG_SZ,
                command.as_ptr().cast::<u8>(),
                (command.len() * size_of::<u16>()) as u32,
            );
            RegCloseKey(key);
            if result != 0 {
                return Err(format!(
                    "Could not write the Windows startup entry ({result})."
                ));
            }
        }
        Ok(())
    } else {
        unsafe {
            let mut key: HKEY = null_mut();
            let result = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                key_name.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut key,
            );
            if result != 0 {
                return Ok(());
            }
            let result = RegDeleteValueW(key, value_name.as_ptr());
            RegCloseKey(key);
            if result != 0 && result != 2 {
                return Err(format!(
                    "Could not remove the Windows startup entry ({result})."
                ));
            }
        }
        Ok(())
    }
}

pub fn command_line(minimized: bool) -> String {
    let exe = std::env::current_exe().unwrap_or_default();
    let mut command = format!("\"{}\"", exe.display());
    if minimized {
        command.push_str(" --minimized");
    }
    command
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
