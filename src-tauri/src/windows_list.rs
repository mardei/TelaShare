use serde::{Deserialize, Serialize};
use std::ffi::c_void;

#[derive(Serialize, Deserialize, Clone)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
}

#[cfg(target_os = "windows")]
pub fn get_open_windows() -> Vec<WindowInfo> {
    use windows::core::BOOL;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
        IsWindowVisible,
    };

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }

        let length = GetWindowTextLengthW(hwnd);
        if length <= 0 {
            return BOOL(1);
        }

        let mut buffer = vec![0u16; (length + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buffer);
        if copied <= 0 {
            return BOOL(1);
        }

        let title = String::from_utf16_lossy(&buffer[..copied as usize]);
        if title.trim().is_empty() || title == "Program Manager" {
            return BOOL(1);
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));

        let list = &mut *(lparam.0 as *mut Vec<WindowInfo>);
        list.push(WindowInfo {
            hwnd: hwnd.0 as isize,
            pid,
            title,
        });

        BOOL(1)
    }

    let mut windows = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut windows as *mut _ as isize));
    }
    windows
}

#[cfg(not(target_os = "windows"))]
pub fn get_open_windows() -> Vec<WindowInfo> {
    Vec::new()
}

/// Retorna `true` SOMENTE se o mouse estiver fisicamente sobre a janela transmitida
/// e nenhuma outra janela estiver cobrindo aquela coordenada (Z-Order).
#[cfg(target_os = "windows")]
pub fn is_cursor_visible_on_target_window(target_hwnd: isize) -> bool {
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GetCursorPos, WindowFromPoint, GA_ROOT};

    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return false;
        }

        let hwnd_under_mouse = WindowFromPoint(pt);
        if hwnd_under_mouse.0.is_null() {
            return false;
        }

        let root_hwnd = GetAncestor(hwnd_under_mouse, GA_ROOT);
        let visible_hwnd = if root_hwnd.0.is_null() {
            hwnd_under_mouse
        } else {
            root_hwnd
        };

        (visible_hwnd.0 as isize) == target_hwnd
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_cursor_visible_on_target_window(_target_hwnd: isize) -> bool {
    false
}