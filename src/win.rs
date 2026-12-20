use std::mem::{size_of, zeroed};
use std::path::Path;

use crate::geometry::{centered, Rect};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, BOOL, ERROR_ALREADY_EXISTS, HWND, LPARAM, RECT,
};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
    MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, BringWindowToTop, DrawMenuBar, EnumWindows, FindWindowW,
    GetClassNameW, GetForegroundWindow, GetMenu, GetMenuItemCount, GetWindow, GetWindowLongPtrW,
    GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindow, IsWindowVisible, MessageBoxW, RemoveMenu, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, ASFW_ANY, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, HWND_NOTOPMOST,
    HWND_TOPMOST, MB_ICONINFORMATION, MB_OK, MF_BYPOSITION, MF_REMOVE, MONITORINFOF_PRIMARY,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_SHOWWINDOW,
    SW_HIDE, SW_RESTORE, SW_SHOW, WS_CAPTION, WS_EX_APPWINDOW, WS_EX_CLIENTEDGE, WS_EX_COMPOSITED,
    WS_EX_DLGMODALFRAME, WS_EX_LAYERED, WS_EX_STATICEDGE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_WINDOWEDGE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_THICKFRAME,
};

const TARGET_STYLES: u32 =
    WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

const EXTRA_STYLES: u32 = WS_EX_DLGMODALFRAME
    | WS_EX_COMPOSITED
    | WS_EX_WINDOWEDGE
    | WS_EX_CLIENTEDGE
    | WS_EX_LAYERED
    | WS_EX_STATICEDGE
    | WS_EX_TOOLWINDOW
    | WS_EX_APPWINDOW;

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub hwnd: HWND,
    pub title: String,
    pub process: String,
    pub exe_path: Option<String>,
    pub pid: u32,
    pub rect: Rect,
    pub monitor: Rect,
    pub topmost: bool,
    pub borderless: bool,
    /// Minimized windows have an off-screen rect and must not be re-applied
    /// until they are restored.
    pub minimized: bool,
}

#[derive(Clone, Debug)]
pub struct MonitorInfo {
    pub index: usize,
    pub device: String,
    pub rect: Rect,
    pub work: Rect,
    pub primary: bool,
}

impl WindowInfo {
    pub fn key(&self) -> isize {
        self.hwnd as isize
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyOptions {
    pub target: Option<Rect>,
    pub width: u32,
    pub height: u32,
    pub topmost: bool,
    pub remove_menu: bool,
    pub strip_extra_styles: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowSnapshot {
    pub style: isize,
    pub ex_style: isize,
    pub rect: Rect,
    pub topmost: bool,
}

struct EnumContext {
    own_pid: u32,
    items: Vec<WindowInfo>,
}

pub fn enable_dpi_awareness() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn own_main_window() -> Option<HWND> {
    struct Context {
        pid: u32,
        found: Option<HWND>,
    }
    unsafe extern "system" fn find(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let context = unsafe { &mut *(lparam as *mut Context) };
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid != context.pid {
            return 1;
        }
        if window_class(hwnd) == "BorderlessTrayWindow" {
            return 1;
        }
        if window_title(hwnd) == "RustBorderless" {
            context.found = Some(hwnd);
            return 0;
        }
        1
    }

    let mut context = Context {
        pid: std::process::id(),
        found: None,
    };
    unsafe {
        EnumWindows(Some(find), &mut context as *mut Context as LPARAM);
    }
    context.found
}

pub fn hide_main_window() {
    if let Some(hwnd) = own_main_window() {
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

pub fn show_main_window() {
    if let Some(hwnd) = own_main_window() {
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn monitors() -> Vec<MonitorInfo> {
    let mut context = MonitorContext { items: Vec::new() };
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(enum_monitor),
            &mut context as *mut MonitorContext as LPARAM,
        );
    }
    context
        .items
        .sort_by_key(|monitor| (!monitor.primary, monitor.index));
    for (index, monitor) in context.items.iter_mut().enumerate() {
        monitor.index = index;
    }
    context.items
}

struct MonitorContext {
    items: Vec<MonitorInfo>,
}

unsafe extern "system" fn enum_monitor(
    monitor: HMONITOR,
    _hdc: HDC,
    _clip: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let context = unsafe { &mut *(lparam as *mut MonitorContext) };
    let mut info: MONITORINFOEXW = unsafe { zeroed() };
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if unsafe {
        GetMonitorInfoW(
            monitor,
            &mut info as *mut MONITORINFOEXW as *mut MONITORINFO,
        )
    } == 0
    {
        return 1;
    }
    let end = info
        .szDevice
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(info.szDevice.len());
    let device = String::from_utf16_lossy(&info.szDevice[..end]);
    let source = info.monitorInfo;
    context.items.push(MonitorInfo {
        index: context.items.len(),
        device,
        rect: Rect::new(
            source.rcMonitor.left,
            source.rcMonitor.top,
            source.rcMonitor.right - source.rcMonitor.left,
            source.rcMonitor.bottom - source.rcMonitor.top,
        ),
        work: Rect::new(
            source.rcWork.left,
            source.rcWork.top,
            source.rcWork.right - source.rcWork.left,
            source.rcWork.bottom - source.rcWork.top,
        ),
        primary: source.dwFlags & MONITORINFOF_PRIMARY != 0,
    });
    1
}

pub fn claim_single_instance() -> bool {
    let name = wide("Local\\BorderlessRustSingleInstance");
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    let error = unsafe { GetLastError() };
    if handle.is_null() {
        return true;
    }

    if error == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        let class = wide("Window Class");
        let title = wide("RustBorderless");
        let hwnd = unsafe { FindWindowW(class.as_ptr(), title.as_ptr()) };
        if !hwnd.is_null() {
            unsafe {
                AllowSetForegroundWindow(ASFW_ANY);
                BringWindowToTop(hwnd);
                ShowWindow(hwnd, SW_SHOW);
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        } else {
            show_message("RustBorderless is already running.");
        }
        false
    } else {
        true
    }
}

fn show_message(text: &str) {
    let text = wide(text);
    let title = wide("RustBorderless");
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn enumerate_windows() -> Vec<WindowInfo> {
    let mut context = EnumContext {
        own_pid: std::process::id(),
        items: Vec::new(),
    };

    unsafe {
        EnumWindows(
            Some(enum_window),
            &mut context as *mut EnumContext as LPARAM,
        );
    }

    context.items.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then_with(|| left.process.cmp(&right.process))
    });
    context.items
}

unsafe extern "system" fn enum_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let context = unsafe { &mut *(lparam as *mut EnumContext) };

    if unsafe { IsWindowVisible(hwnd) } == 0 {
        return 1;
    }
    if !unsafe { GetWindow(hwnd, GW_OWNER) }.is_null() {
        return 1;
    }

    let title = window_title(hwnd);
    if title.trim().is_empty() || title == "Program Manager" {
        return 1;
    }

    let class = window_class(hwnd);
    if matches!(
        class.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    ) {
        return 1;
    }

    let (pid, process, exe_path) = window_process(hwnd);
    if pid == context.own_pid {
        return 1;
    }

    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    let rect = match window_rect(hwnd) {
        Some(rect) => rect,
        None => return 1,
    };
    let monitor = monitor_rect(hwnd).unwrap_or(rect);

    context.items.push(WindowInfo {
        hwnd,
        title,
        process,
        exe_path,
        pid,
        rect,
        monitor,
        topmost: ex_style & WS_EX_TOPMOST != 0,
        borderless: style & (WS_CAPTION | WS_THICKFRAME) == 0,
        minimized: unsafe { IsIconic(hwnd) } != 0,
    });

    1
}

pub fn snapshot(hwnd: HWND) -> Option<WindowSnapshot> {
    if unsafe { IsWindow(hwnd) } == 0 {
        return None;
    }
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
    let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let rect = window_rect(hwnd)?;
    Some(WindowSnapshot {
        style,
        ex_style,
        rect,
        topmost: (ex_style as u32) & WS_EX_TOPMOST != 0,
    })
}

pub fn apply(
    hwnd: HWND,
    options: &ApplyOptions,
    existing: Option<WindowSnapshot>,
) -> Result<(WindowSnapshot, String), String> {
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("The window is no longer available.".into());
    }

    let current_style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
    let current_ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let original_rect =
        window_rect(hwnd).ok_or_else(|| "Could not read the window rectangle.".to_string())?;
    let snapshot = existing.unwrap_or(WindowSnapshot {
        style: current_style,
        ex_style: current_ex_style,
        rect: original_rect,
        topmost: (current_ex_style as u32) & WS_EX_TOPMOST != 0,
    });

    let mut style = current_style as u32;
    style &= !TARGET_STYLES;
    let mut ex_style = current_ex_style as u32;
    if options.strip_extra_styles {
        ex_style &= !EXTRA_STYLES;
    }

    if options.remove_menu {
        remove_menu(hwnd);
    }

    unsafe {
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style as isize);
    }

    let style_after = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    let ex_style_after = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    if style_after & TARGET_STYLES != 0
        || (options.strip_extra_styles && ex_style_after & EXTRA_STYLES != 0)
    {
        return Err(
            "Windows refused the style change. Run RustBorderless at the same integrity level as the game."
                .into(),
        );
    }

    if unsafe { IsIconic(hwnd) } != 0 {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
        }
    }

    let (x, y, width, height) = if let Some(target) = options.target {
        (target.x, target.y, target.w, target.h)
    } else {
        let monitor = monitor_rect(hwnd)
            .ok_or_else(|| "Could not read the monitor rectangle.".to_string())?;
        let (width, height) = if options.width > 0 && options.height > 0 {
            (options.width as i32, options.height as i32)
        } else {
            (monitor.w, monitor.h)
        };
        let (x, y) = centered((monitor.x, monitor.y, monitor.w, monitor.h), width, height);
        (x, y, width, height)
    };

    let insert_after = if options.topmost {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    let result = unsafe {
        SetWindowPos(
            hwnd,
            insert_after,
            x,
            y,
            width,
            height,
            SWP_FRAMECHANGED | SWP_NOOWNERZORDER | SWP_SHOWWINDOW | SWP_NOACTIVATE,
        )
    };
    if result == 0 {
        let error = std::io::Error::last_os_error();
        return Err(format!("Windows refused the move/resize request: {error}"));
    }

    Ok((snapshot, format!("{width}x{height} at {x},{y}")))
}

pub fn restore(hwnd: HWND, snapshot: WindowSnapshot) -> Result<(), String> {
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("The window is no longer available.".into());
    }

    unsafe {
        SetWindowLongPtrW(hwnd, GWL_STYLE, snapshot.style);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, snapshot.ex_style);
    }

    if unsafe { IsIconic(hwnd) } != 0 {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
        }
    }

    let insert_after = if snapshot.topmost {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    let result = unsafe {
        SetWindowPos(
            hwnd,
            insert_after,
            snapshot.rect.x,
            snapshot.rect.y,
            snapshot.rect.w,
            snapshot.rect.h,
            SWP_FRAMECHANGED | SWP_NOOWNERZORDER | SWP_SHOWWINDOW | SWP_NOACTIVATE,
        )
    };
    if result == 0 {
        Err("Windows refused the restore request.".into())
    } else {
        Ok(())
    }
}

pub fn set_topmost(hwnd: HWND, topmost: bool) -> Result<(), String> {
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("The window is no longer available.".into());
    }
    let insert_after = if topmost {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    let result = unsafe {
        SetWindowPos(
            hwnd,
            insert_after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
    };
    if result == 0 {
        Err("Windows refused the topmost request.".into())
    } else {
        Ok(())
    }
}

pub fn foreground_window() -> Option<HWND> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        None
    } else {
        Some(hwnd)
    }
}

pub fn foreground_pid() -> Option<u32> {
    let hwnd = foreground_window()?;
    let pid = window_pid(hwnd);
    (pid != 0).then_some(pid)
}

pub fn window_pid(hwnd: HWND) -> u32 {
    window_process(hwnd).0
}

pub fn is_own_window(hwnd: HWND) -> bool {
    window_pid(hwnd) == std::process::id()
}

fn remove_menu(hwnd: HWND) {
    unsafe {
        let menu = GetMenu(hwnd);
        if menu.is_null() {
            return;
        }
        let count = GetMenuItemCount(menu).max(0);
        for _ in 0..count {
            RemoveMenu(menu, 0, MF_BYPOSITION | MF_REMOVE);
        }
        DrawMenuBar(hwnd);
    }
}

fn window_title(hwnd: HWND) -> String {
    let length = unsafe { GetWindowTextLengthW(hwnd) };
    if length <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; length as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if copied <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buffer[..copied as usize])
    }
}

fn window_class(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buffer[..length as usize])
    }
}

fn window_process(hwnd: HWND) -> (u32, String, Option<String>) {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    let path = process_path(pid);
    let name = path
        .as_deref()
        .and_then(|path| Path::new(path).file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("pid {pid}"));
    (pid, name, path)
}

fn process_path(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let mut buffer = vec![0u16; 1024];
    let mut size = buffer.len() as u32;
    let result = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size) };
    unsafe {
        CloseHandle(handle);
    }
    if result == 0 || size == 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&buffer[..size as usize]))
}

fn window_rect(hwnd: HWND) -> Option<Rect> {
    let mut rect = unsafe { zeroed() };
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some(Rect::new(
        rect.left,
        rect.top,
        rect.right - rect.left,
        rect.bottom - rect.top,
    ))
}

fn monitor_rect(hwnd: HWND) -> Option<Rect> {
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return None;
    }
    let mut info: MONITORINFO = unsafe { zeroed() };
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    Some(Rect::new(
        info.rcMonitor.left,
        info.rcMonitor.top,
        info.rcMonitor.right - info.rcMonitor.left,
        info.rcMonitor.bottom - info.rcMonitor.top,
    ))
}
