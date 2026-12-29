#[cfg(windows)]
fn win32_hwnd(window: &slint::Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let wh = window.window_handle();
    let handle = wh.window_handle().ok()?;
    let RawWindowHandle::Win32(h) = handle.as_raw() else {
        return None;
    };
    let hwnd = h.hwnd.get() as isize as windows_sys::Win32::Foundation::HWND;
    if hwnd.is_null() {
        None
    } else {
        Some(hwnd)
    }
}

#[cfg(windows)]
pub fn apply_pip_window_style(window: &slint::Window, pinned: bool, opacity: f32, transparent_bg: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos,
        GWL_EXSTYLE, HWND_TOPMOST, LWA_ALPHA, LWA_COLORKEY, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_EX_TRANSPARENT,
    };

    let Some(hwnd) = win32_hwnd(window) else {
        return;
    };

    unsafe {
        let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        ex |= (WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW) as isize;
        if pinned {
            ex |= (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
        } else {
            ex &= !((WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize);
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);

        if transparent_bg && opacity <= 0.02 {
            // RGB(1, 2, 3) => COLORREF 0x00BBGGRR = 0x00030201; panel background becomes 100% transparent
            // while chat bubbles stay crisp and readable.
            let _ = SetLayeredWindowAttributes(hwnd, 0x0003_0201, 255, LWA_COLORKEY | LWA_ALPHA);
        } else {
            let alpha = (opacity.clamp(0.15, 1.0) * 255.0).round() as u8;
            let _ = SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        }

        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

#[cfg(windows)]
pub fn set_pip_window_rect(window: &slint::Window, x: i32, y: i32, w: u32, h: u32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE};

    let Some(hwnd) = win32_hwnd(window) else {
        return;
    };
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w.max(220) as i32,
            h.max(160) as i32,
            SWP_NOACTIVATE,
        );
    }
}

#[cfg(windows)]
pub fn get_pip_window_rect(window: &slint::Window) -> Option<(i32, i32, u32, u32)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

    let hwnd = win32_hwnd(window)?;
    unsafe {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(hwnd, &mut r) != 0 {
            let w = (r.right - r.left).max(220) as u32;
            let h = (r.bottom - r.top).max(160) as u32;
            return Some((r.left, r.top, w, h));
        }
    }
    None
}

#[cfg(not(windows))]
pub fn apply_pip_window_style(_window: &slint::Window, _pinned: bool, _opacity: f32, _transparent_bg: bool) {}

#[cfg(not(windows))]
pub fn set_pip_window_rect(_window: &slint::Window, _x: i32, _y: i32, _w: u32, _h: u32) {}

#[cfg(not(windows))]
pub fn get_pip_window_rect(_window: &slint::Window) -> Option<(i32, i32, u32, u32)> {
    None
}
