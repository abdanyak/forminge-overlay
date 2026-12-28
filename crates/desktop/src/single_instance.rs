#[cfg(windows)]
pub struct SingleInstanceGuard {
    _handle: windows_sys::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
impl SingleInstanceGuard {
    pub fn acquire(name: &str, window_title: &str) -> Option<Self> {
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
        };

        let wide_name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = unsafe { CreateMutexW(std::ptr::null(), 1, wide_name.as_ptr()) };
        if handle.is_null() {
            // Do not block startup if mutex API fails unexpectedly.
            return Some(Self { _handle: handle });
        }
        let already = unsafe { GetLastError() == ERROR_ALREADY_EXISTS };
        if already {
            let wide_title: Vec<u16> = window_title
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            unsafe {
                let hwnd = FindWindowW(std::ptr::null(), wide_title.as_ptr());
                if !hwnd.is_null() {
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                }
            }
            return None;
        }
        Some(Self { _handle: handle })
    }
}

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self._handle.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self._handle);
            }
        }
    }
}

#[cfg(not(windows))]
pub struct SingleInstanceGuard {
    _listener: std::net::TcpListener,
}

#[cfg(not(windows))]
impl SingleInstanceGuard {
    pub fn acquire(_name: &str, _window_title: &str) -> Option<Self> {
        // Bind an ephemeral sentinel localhost port as a safe, zero-unsafe single-instance lock.
        match std::net::TcpListener::bind("127.0.0.1:49381") {
            Ok(listener) => Some(Self { _listener: listener }),
            Err(_) => None,
        }
    }
}
