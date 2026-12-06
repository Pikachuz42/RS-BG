use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use eframe::egui;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetWindowLongPtrW, LoadCursorW, LoadIconW, PostMessageW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, SetWindowLongPtrW, TrackPopupMenu, TranslateMessage, GWLP_USERDATA,
    IDC_ARROW, IDI_APPLICATION, LR_DEFAULTCOLOR, MF_SEPARATOR, MF_STRING, MSG, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, WM_APP, WM_CLOSE, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP,
    WNDCLASSW,
};

const TRAY_ID: u32 = 1;
const MENU_SHOW: usize = 1;
const MENU_HIDE: usize = 2;
const MENU_RESTORE_ALL: usize = 3;
const MENU_EXIT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    Show,
    Hide,
    RestoreAll,
    Exit,
}

pub struct TrayIcon {
    hwnd: HWND,
    receiver: Receiver<TrayEvent>,
    join: Option<JoinHandle<()>>,
}

impl TrayIcon {
    pub fn start(ctx: egui::Context) -> Result<Self, String> {
        let (event_sender, event_receiver) = mpsc::channel();
        let (init_sender, init_receiver) = mpsc::channel();
        let join = thread::spawn(move || tray_thread(ctx, event_sender, init_sender));

        match init_receiver.recv() {
            Ok(Ok(hwnd)) => Ok(Self {
                hwnd: hwnd as HWND,
                receiver: event_receiver,
                join: Some(join),
            }),
            Ok(Err(error)) => {
                let _ = join.join();
                Err(error)
            }
            Err(_) => {
                let _ = join.join();
                Err("The tray icon thread stopped unexpectedly.".into())
            }
        }
    }

    pub fn poll(&self) -> Option<TrayEvent> {
        self.receiver.try_recv().ok()
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        if let Some(join) = self.join.take() {
            unsafe {
                PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            }
            let _ = join.join();
        }
    }
}

struct TrayContext {
    sender: Sender<TrayEvent>,
    ctx: egui::Context,
    nid: NOTIFYICONDATAW,
}

fn tray_thread(ctx: egui::Context, sender: Sender<TrayEvent>, init: Sender<Result<isize, String>>) {
    unsafe {
        let class_name = wide("BorderlessTrayWindow");
        let title = wide("RustBorderless");
        let module = GetModuleHandleW(null());
        const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.ico");
        let app_icon = CreateIconFromResourceEx(
            ICON_BYTES.as_ptr(),
            ICON_BYTES.len() as u32,
            1,
            0x0003_0000,
            32,
            32,
            LR_DEFAULTCOLOR,
        );
        let custom_icon = !app_icon.is_null();
        let icon = if custom_icon {
            app_icon
        } else {
            LoadIconW(null_mut(), IDI_APPLICATION)
        };
        let cursor = LoadCursorW(null_mut(), IDC_ARROW);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(tray_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: module,
            hIcon: icon,
            hCursor: cursor,
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            let _ = init.send(Err("Could not register the tray window class.".into()));
            return;
        }

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        if hwnd.is_null() {
            if custom_icon {
                DestroyIcon(icon);
            }
            let _ = init.send(Err("Could not create the tray window.".into()));
            return;
        }

        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_ID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_APP + 1;
        nid.hIcon = icon;
        let tip = wide("RustBorderless - window control");
        for (target, source) in nid.szTip.iter_mut().zip(tip.iter()) {
            *target = *source;
        }

        if Shell_NotifyIconW(NIM_ADD, &nid) == 0 {
            if custom_icon {
                DestroyIcon(icon);
            }
            DestroyWindow(hwnd);
            let _ = init.send(Err("Could not add the tray icon.".into()));
            return;
        }

        let context = Box::new(TrayContext { sender, ctx, nid });
        let context_ptr = Box::into_raw(context);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, context_ptr as isize);
        let _ = init.send(Ok(hwnd as isize));

        let mut message: MSG = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }

        let context = Box::from_raw(context_ptr);
        Shell_NotifyIconW(NIM_DELETE, &context.nid);
        drop(context);
        if custom_icon {
            DestroyIcon(icon);
        }
    }
}

unsafe extern "system" fn tray_wndproc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let context_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut TrayContext;
    if context_ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    }
    let context = unsafe { &mut *context_ptr };

    match message {
        value if value == WM_APP + 1 => {
            let mouse_message = (lparam as usize & 0xffff) as u32;
            if let Some(event) = left_click_event(mouse_message) {
                let _ = context.sender.send(event);
                context.ctx.request_repaint();
            } else if mouse_message == WM_RBUTTONUP {
                unsafe {
                    show_menu(hwnd, context);
                }
            }
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &context.nid);
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

unsafe fn show_menu(hwnd: HWND, context: &TrayContext) {
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return;
    }
    let show = wide("Show RustBorderless");
    let hide = wide("Hide to tray");
    let restore_all = wide("Restore all windows");
    let exit = wide("Exit");
    unsafe {
        AppendMenuW(menu, MF_STRING, MENU_SHOW, show.as_ptr());
        AppendMenuW(menu, MF_STRING, MENU_HIDE, hide.as_ptr());
        AppendMenuW(menu, MF_STRING, MENU_RESTORE_ALL, restore_all.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, MENU_EXIT, exit.as_ptr());
        let mut point: POINT = zeroed();
        GetCursorPos(&mut point);
        SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            point.x,
            point.y,
            0,
            hwnd,
            null(),
        ) as usize;
        DestroyMenu(menu);
        PostMessageW(hwnd, 0, 0, 0);
        match command {
            MENU_SHOW => {
                let _ = context.sender.send(TrayEvent::Show);
            }
            MENU_HIDE => {
                let _ = context.sender.send(TrayEvent::Hide);
            }
            MENU_RESTORE_ALL => {
                let _ = context.sender.send(TrayEvent::RestoreAll);
            }
            MENU_EXIT => {
                let _ = context.sender.send(TrayEvent::Exit);
            }
            _ => {}
        }
        context.ctx.request_repaint();
    }
}

fn left_click_event(message: u32) -> Option<TrayEvent> {
    matches!(message, WM_LBUTTONUP | WM_LBUTTONDBLCLK).then_some(TrayEvent::Show)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{left_click_event, TrayEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP,
    };

    #[test]
    fn maps_left_clicks_to_show() {
        assert_eq!(left_click_event(WM_LBUTTONUP), Some(TrayEvent::Show));
        assert_eq!(left_click_event(WM_LBUTTONDBLCLK), Some(TrayEvent::Show));
        assert_eq!(left_click_event(WM_RBUTTONUP), None);
    }
}
