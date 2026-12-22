//! Whether Windows asks apps to keep quiet now, so a plugin holds back a
//! notice it would show by itself.
//!
//! Windows 11 has no public call for its Do not disturb switch. What is
//! read, and why:
//! - `SHQueryUserNotificationState`: busy (an app runs full screen), a game
//!   in full screen, presentation mode, or quiet time. Windows holds back
//!   its own notifications then too. "Not present" (the screen is locked)
//!   is not quiet: a card shown then is still there after sign-in.
//! - The "Notifications" switch in Settings → System → Notifications
//!   (`NOC_GLOBAL_SETTING_TOASTS_ENABLED` = 0 means off).
//! - The undocumented quiet-hours state (`WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED`)
//!   is not used: on Windows 11 build 26200 the call answers "not found".

use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_QUIET_TIME,
    QUNS_RUNNING_D3D_FULL_SCREEN,
};

use crate::core::wide;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const TOASTS: &str = "NOC_GLOBAL_SETTING_TOASTS_ENABLED";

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
    quiet_from(read.then_some(state), toasts_off())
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
    use windows_sys::Win32::UI::Shell::{QUNS_ACCEPTS_NOTIFICATIONS, QUNS_APP, QUNS_NOT_PRESENT};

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
