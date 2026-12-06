use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateCursor, DestroyCursor, EnumWindows, GetClassNameW, IsWindow, IsWindowVisible,
    SetSystemCursor, ShowWindow, SystemParametersInfoW, OCR_NORMAL, SPIF_SENDCHANGE,
    SPI_SETCURSORS, SW_HIDE, SW_SHOWNOACTIVATE,
};

static TASKBAR_HIDDEN: AtomicBool = AtomicBool::new(false);
static CURSOR_HIDDEN: AtomicBool = AtomicBool::new(false);

pub struct TaskbarHider {
    hidden: bool,
    handles: Vec<HWND>,
}

impl TaskbarHider {
    pub fn new() -> Self {
        Self {
            hidden: false,
            handles: Vec::new(),
        }
    }

    pub fn hide(&mut self) {
        if self.hidden {
            return;
        }
        self.handles = taskbar_windows();
        if self.handles.is_empty() {
            return;
        }
        for hwnd in &self.handles {
            unsafe {
                ShowWindow(*hwnd, SW_HIDE);
            }
        }
        self.hidden = true;
        TASKBAR_HIDDEN.store(true, Ordering::SeqCst);
        let _ = std::fs::write(marker_path(), b"hidden");
    }

    pub fn show(&mut self) {
        if !self.hidden {
            return;
        }
        for hwnd in self.handles.drain(..) {
            if unsafe { IsWindow(hwnd) } != 0 {
                unsafe {
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
            }
        }
        self.hidden = false;
        TASKBAR_HIDDEN.store(false, Ordering::SeqCst);
        let _ = std::fs::remove_file(marker_path());
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }
}

impl Drop for TaskbarHider {
    fn drop(&mut self) {
        self.show();
    }
}

pub struct CursorHider {
    hidden: bool,
}

impl CursorHider {
    pub fn new() -> Self {
        Self { hidden: false }
    }

    pub fn hide(&mut self) {
        if self.hidden {
            return;
        }

        let and_plane = [0xFFu8; 128];
        let xor_plane = [0x00u8; 128];
        let blank = unsafe {
            CreateCursor(
                null_mut(),
                0,
                0,
                32,
                32,
                and_plane.as_ptr().cast(),
                xor_plane.as_ptr().cast(),
            )
        };
        if blank.is_null() {
            return;
        }

        let result = unsafe { SetSystemCursor(blank, OCR_NORMAL) };
        if result == 0 {
            unsafe {
                DestroyCursor(blank);
            }
            return;
        }

        self.hidden = true;
        CURSOR_HIDDEN.store(true, Ordering::SeqCst);
    }

    pub fn show(&mut self) {
        if !self.hidden {
            return;
        }
        unsafe {
            SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), SPIF_SENDCHANGE);
        }
        self.hidden = false;
        CURSOR_HIDDEN.store(false, Ordering::SeqCst);
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }
}

impl Drop for CursorHider {
    fn drop(&mut self) {
        self.show();
    }
}

pub fn recover_stale_state() {
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), SPIF_SENDCHANGE);
    }
    let marker = marker_path();
    if marker.exists() {
        for hwnd in taskbar_windows() {
            unsafe {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
        let _ = std::fs::remove_file(marker);
    }
}

pub fn restore_system() {
    if CURSOR_HIDDEN.swap(false, Ordering::SeqCst) {
        unsafe {
            SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), SPIF_SENDCHANGE);
        }
    }
    if TASKBAR_HIDDEN.swap(false, Ordering::SeqCst) {
        for hwnd in taskbar_windows() {
            unsafe {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }
    let _ = std::fs::remove_file(marker_path());
}

fn marker_path() -> PathBuf {
    std::env::temp_dir().join("borderless-taskbar-hidden.flag")
}

fn taskbar_windows() -> Vec<HWND> {
    let mut handles = Vec::new();
    unsafe {
        EnumWindows(
            Some(enum_taskbars),
            &mut handles as *mut Vec<HWND> as LPARAM,
        );
    }
    handles
}

unsafe extern "system" fn enum_taskbars(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let handles = unsafe { &mut *(lparam as *mut Vec<HWND>) };
    if unsafe { IsWindowVisible(hwnd) } == 0 {
        return 1;
    }
    let mut buffer = [0u16; 128];
    let length = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 0 {
        return 1;
    }
    let class = String::from_utf16_lossy(&buffer[..length as usize]);
    if class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd" {
        handles.push(hwnd);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::{CursorHider, TaskbarHider};
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, IsWindowVisible};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[test]
    #[ignore = "changes the real taskbar visibility"]
    fn taskbar_roundtrip() {
        let name = wide("Shell_TrayWnd");
        let tray = unsafe { FindWindowW(name.as_ptr(), std::ptr::null()) };
        assert!(!tray.is_null(), "taskbar not found");
        assert!(
            unsafe { IsWindowVisible(tray) } != 0,
            "taskbar already hidden"
        );

        let mut hider = TaskbarHider::new();
        hider.hide();
        assert!(
            unsafe { IsWindowVisible(tray) } == 0,
            "taskbar did not hide"
        );
        hider.show();
        assert!(
            unsafe { IsWindowVisible(tray) } != 0,
            "taskbar did not come back"
        );
    }

    #[test]
    #[ignore = "changes the real system cursor"]
    fn cursor_roundtrip() {
        let mut hider = CursorHider::new();
        hider.hide();
        assert!(hider.is_hidden(), "SetSystemCursor failed");
        hider.show();
        assert!(!hider.is_hidden(), "cursor restore failed");
    }
}
