//! Single instance on Windows. Linux does the same over D-Bus, see mpris::program.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ptr::{dangling_mut, null, null_mut};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, WAIT_TIMEOUT},
        System::Threading::{CreateMutexW, WaitForSingleObject},
        UI::WindowsAndMessaging::{
            EnumWindows, GetPropW, IsIconic, SW_RESTORE, SetForegroundWindow, SetPropW, ShowWindowAsync,
        },
    },
    core::{BOOL, PCWSTR, w},
};

// Windows releases it when the process ends, crash or not.
const RUNNING: PCWSTR = if cfg!(test) { w!(r"Local\Feather's tests") } else { w!(r"Local\Feather is running") };
const MARK: PCWSTR = if cfg!(test) { w!("Feather's test window") } else { w!("Feather's window") };

/// False if Feather is already running. Its window is focused in that case.
pub fn claim_single_instance() -> bool {
    // SAFETY: the handle is never closed, the lock has to last until exit
    let lock = unsafe { CreateMutexW(null(), 1, RUNNING) };
    if lock.is_null() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return true;
    }
    // no window yet: it's still starting, or already on its way out
    for _ in 0..50 {
        if show_running() {
            return false;
        }
        if unsafe { WaitForSingleObject(lock, 100) } != WAIT_TIMEOUT {
            return true;
        }
    }
    // probably hung, start anyway
    true
}

/// Tags our window so a second instance can find it.
pub fn mark(window: &impl HasWindowHandle) {
    if let Some(window) = hwnd(window) {
        // SAFETY: it's our own window, and any value but null works
        unsafe { SetPropW(window, MARK, dangling_mut()) };
    }
}

pub fn hwnd(window: &impl HasWindowHandle) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

fn show_running() -> bool {
    unsafe extern "system" fn find(window: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` points to `window` below
        unsafe {
            if GetPropW(window, MARK).is_null() {
                return 1;
            }
            *(found as *mut HWND) = window;
        }
        0
    }
    let mut window: HWND = null_mut();
    // SAFETY: EnumWindows is done with `window` when it returns
    unsafe {
        EnumWindows(Some(find), &raw mut window as LPARAM);
        if window.is_null() {
            return false;
        }
        if IsIconic(window) != 0 {
            ShowWindowAsync(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, thread, time::Duration};

    #[test]
    fn second_instance_waits_for_the_first() {
        let (tell, claimed) = mpsc::channel();
        let (end, ended) = mpsc::channel::<()>();
        // a mutex belongs to its thread, so this stands in for another process
        thread::spawn(move || {
            tell.send(claim_single_instance()).unwrap();
            let _ = ended.recv();
        });
        assert!(claimed.recv().unwrap());
        let next = thread::spawn(claim_single_instance);
        thread::sleep(Duration::from_millis(350));
        assert!(!next.is_finished());
        drop(end);
        assert!(next.join().unwrap());
    }
}
