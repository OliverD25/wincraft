//! No window of a test copy takes the keyboard by itself. It runs beside the
//! user's own work, and a palette that opened in the middle of a sentence got
//! the rest of it (Principle 1). A click into a window still gives it the
//! keyboard, so a person can try the copy by hand.

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, SetWindowsHookExW, CBTACTIVATESTRUCT, HCBT_ACTIVATE, WH_CBT,
};

use crate::core::app::Name;
use crate::core::instance;

/// Set for a test copy that is about the keyboard itself.
static ENV: Name = Name::new(|app| app.env("KEYBOARD"));

/// Whether the windows of this process leave the keyboard where it is.
pub fn on() -> bool {
    cfg!(test) || (instance::is_test() && std::env::var_os(&*ENV).is_none())
}

/// From now on Windows brings no window of this thread to the front, unless
/// it was clicked. `on` alone is not enough: showing a window can do it too.
pub fn hold_thread() {
    if !on() {
        return;
    }
    let thread = unsafe { GetCurrentThreadId() };
    let hook = unsafe { SetWindowsHookExW(WH_CBT, Some(refuse), std::ptr::null_mut(), thread) };
    if hook.is_null() {
        log::warn!("the windows of this test copy can take the keyboard");
    }
}

unsafe extern "system" fn refuse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_ACTIVATE as i32 {
        let why = unsafe { (lparam as *const CBTACTIVATESTRUCT).as_ref() };
        if !why.is_some_and(|why| why.fMouse != 0) {
            return 1;
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_copys_window_comes_forward_only_by_a_click() {
        let asked = |mouse| {
            let why = CBTACTIVATESTRUCT {
                fMouse: mouse,
                hWndActive: std::ptr::null_mut(),
            };
            let why = &why as *const CBTACTIVATESTRUCT as LPARAM;
            unsafe { refuse(HCBT_ACTIVATE as i32, 0, why) }
        };
        assert_eq!(asked(0), 1, "by itself");
        assert_eq!(asked(1), 0, "clicked");
    }
}
