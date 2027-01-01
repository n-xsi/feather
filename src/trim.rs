//! Gives memory back to Windows while minimized, like Firefox does. Soloist is its own process and
//! plays on. The pages come back when the window is drawn again.

use crate::instance::hwnd;
use std::time::Duration;
use windows_sys::Win32::{
    Foundation::HWND,
    System::{ProcessStatus::K32EmptyWorkingSet, Threading::GetCurrentProcess},
    UI::WindowsAndMessaging::IsIconic,
};

const AFTER: Duration = Duration::from_secs(5);

pub fn watch(window: &impl raw_window_handle::HasWindowHandle) {
    let Some(hwnd) = hwnd(window).map(|h| h as isize) else { return };
    let _ = std::thread::Builder::new().name("feather-trim".into()).spawn(move || {
        let mut minimized_for = Duration::ZERO;
        let mut released = false;
        let step = Duration::from_secs(1);
        loop {
            std::thread::sleep(step);
            // SAFETY: only reads window state, false for a closed window
            if unsafe { IsIconic(hwnd as HWND) } != 0 {
                minimized_for += step;
                if minimized_for >= AFTER && !released {
                    released = true;
                    // SAFETY: a pseudo handle, nothing to close
                    unsafe { K32EmptyWorkingSet(GetCurrentProcess()) };
                    log::debug!("released memory while minimized");
                }
            } else {
                minimized_for = Duration::ZERO;
                released = false;
            }
        }
    });
}
