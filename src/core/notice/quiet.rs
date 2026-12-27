//! Whether Windows asks apps to keep quiet now, so a plugin holds back a
//! notice it would show by itself.
//!
//! Windows 11 has no public call for its Do not disturb switch. What is
//! read, and why:
//! - `SHQueryUserNotificationState`: busy (an app runs full screen), a game
//!   in full screen, presentation mode, or quiet time. Windows holds back
//!   its own notifications then too. "Not present" (the screen is locked)
//!   is not quiet: a card shown then is still there after sign-in. A window
//!   of our own that is full screen (`own_full`) is no reason to be quiet.
//! - The "Notifications" switch in Settings → System → Notifications
//!   (`NOC_GLOBAL_SETTING_TOASTS_ENABLED` = 0 means off).
//! - The undocumented quiet-hours state (`WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED`)
//!   is not used: on Windows 11 build 26200 the call answers "not found".

use std::sync::atomic::{AtomicIsize, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_ACCEPTS_NOTIFICATIONS, QUNS_BUSY, QUNS_PRESENTATION_MODE,
    QUNS_QUIET_TIME, QUNS_RUNNING_D3D_FULL_SCREEN,
};

use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOPMOST,
};

use crate::core::{monitors, wide};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const TOASTS: &str = "NOC_GLOBAL_SETTING_TOASTS_ENABLED";

/// Our window that is full screen, 0 for none.
static OWN_FULL: AtomicIsize = AtomicIsize::new(0);

/// Tells that our own window is full screen now; 0 when it no longer is.
pub fn own_full(window: isize) {
    OWN_FULL.store(window, Ordering::Relaxed);
}

/// Whether the full-screen window Windows speaks of is our own. It looks at
/// the main monitor only, and ours is on top there until another app comes
/// over it.
fn is_own() -> bool {
    let window = OWN_FULL.load(Ordering::Relaxed) as HWND;
    if window.is_null() || unsafe { IsWindowVisible(window) == 0 || IsIconic(window) != 0 } {
        return false;
    }
    let style = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32;
    let screens = monitors::screens();
    style & WS_EX_TOPMOST != 0
        && monitors::screen_of(window, &screens).is_some_and(|at| screens[at].primary)
}

/// The answer without our own full-screen window.
fn of_others(state: i32, own: impl Fn() -> bool) -> i32 {
    if matches!(state, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN) && own() {
        QUNS_ACCEPTS_NOTIFICATIONS
    } else {
        state
    }
}

/// Whether this answer of `SHQueryUserNotificationState`, with the
/// Notifications switch, means quiet.
pub fn quiet_from(state: Option<i32>, toasts_off: bool) -> bool {
    toasts_off
        || state.is_some_and(|state| {
            matches!(
                state,
                QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE | QUNS_QUIET_TIME
            )
        })
}

/// Whether Windows asks for quiet now.
pub fn now() -> bool {
    if crate::core::away::hold_any_time() {
        return false;
    }
    let mut state = 0;
    let read = unsafe { SHQueryUserNotificationState(&mut state) } >= 0;
    quiet_from(read.then(|| of_others(state, is_own)), toasts_off())
}

fn toasts_off() -> bool {
    let (key, name) = (wide(KEY), wide(TOASTS));
    let mut value: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        )
    };
    status == 0 && value == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::Shell::{QUNS_APP, QUNS_NOT_PRESENT};

    #[test]
    fn our_own_full_screen_window_is_no_reason_to_be_quiet() {
        for state in [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN] {
            assert!(!quiet_from(Some(of_others(state, || true)), false));
            assert!(quiet_from(Some(of_others(state, || false)), false));
        }
        for state in [QUNS_PRESENTATION_MODE, QUNS_QUIET_TIME] {
            assert!(quiet_from(Some(of_others(state, || true)), false));
        }
        assert!(!is_own(), "no window is told");
    }

    #[test]
    fn full_screen_presentation_quiet_time_and_notifications_off_are_quiet() {
        for state in [
            QUNS_BUSY,
            QUNS_RUNNING_D3D_FULL_SCREEN,
            QUNS_PRESENTATION_MODE,
            QUNS_QUIET_TIME,
        ] {
            assert!(quiet_from(Some(state), false), "{state}");
        }
        for state in [QUNS_ACCEPTS_NOTIFICATIONS, QUNS_APP, QUNS_NOT_PRESENT] {
            assert!(!quiet_from(Some(state), false), "{state}");
        }
        assert!(!quiet_from(None, false), "an unread state is not quiet");
        assert!(quiet_from(Some(QUNS_ACCEPTS_NOTIFICATIONS), true));
        // The real call answers without a fault on this PC.
        let _ = now();
    }
}
