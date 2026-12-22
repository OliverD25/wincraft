//! Whether the user is away from the PC. ClaudeDeck does not hold a
//! question while they are, and lets a held one go to the Claude app at
//! once, so the question reaches their phone (Principle 1, Never surprise
//! the user: a held question looked like a chat stuck for up to an hour).

use windows_sys::Win32::System::RemoteDesktop::{
    WTSFreeMemory, WTSQuerySessionInformationW, WTSSessionInfoEx, WTSINFOEXW, WTS_CURRENT_SESSION,
    WTS_SESSIONSTATE_LOCK,
};

use crate::core::instance;

/// No key or mouse input for this long counts as away.
pub const AWAY_IDLE_MS: u64 = 120_000;

/// Away: the session is locked, or the last input is `AWAY_IDLE_MS` or
/// more ago.
pub fn is_away(locked: bool, idle_ms: u64) -> bool {
    locked || idle_ms >= AWAY_IDLE_MS
}

/// Held questions in a test instance, whatever the user does now: they count
/// as here, not in a chat, and Windows as not asking for quiet. For
/// `tools/two-apps-test.ps1`, which must give the same result on every run.
const ANY_TIME_FLAG: &str = "--hold-any-time";

/// Whether this is a test instance started to hold questions at any time.
pub fn hold_any_time() -> bool {
    instance::is_test() && std::env::args().any(|arg| arg == ANY_TIME_FLAG)
}

/// Whether the user is away from the PC now.
pub fn user_away() -> bool {
    !hold_any_time() && is_away(session_locked(), crate::core::clock::input_idle_ms())
}

/// Whether this Windows session is locked. False when Windows cannot
/// tell, so a failed call never stops a hold.
pub fn session_locked() -> bool {
    let mut buffer: windows_sys::core::PWSTR = std::ptr::null_mut();
    let mut size = 0u32;
    let ok = unsafe {
        WTSQuerySessionInformationW(
            std::ptr::null_mut(),
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut buffer,
            &mut size,
        )
    };
    if ok == 0 || buffer.is_null() {
        return false;
    }
    let locked = if size as usize >= std::mem::size_of::<WTSINFOEXW>() {
        let info = unsafe { &*(buffer as *const WTSINFOEXW) };
        info.Level == 1
            && unsafe { info.Data.WTSInfoExLevel1.SessionFlags } == WTS_SESSIONSTATE_LOCK as i32
    } else {
        false
    };
    unsafe { WTSFreeMemory(buffer.cast()) };
    locked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn away_when_locked_or_idle_for_two_minutes() {
        assert!(is_away(true, 0), "locked");
        assert!(is_away(false, 120_000), "exactly two minutes");
        assert!(is_away(false, 600_000));
        assert!(!is_away(false, 119_999), "just under two minutes");
        assert!(!is_away(false, 0));
    }
}
