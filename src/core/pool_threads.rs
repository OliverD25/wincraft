//! Keeps a few threads of Windows' own thread pool alive.
//!
//! Windows' parts in this process (COM, the graphics driver, UI Automation)
//! do small work on the pool every process has. A pool thread that rests for
//! 67 seconds ends, and the next work starts a new one. That is free in most
//! programs, but NVIDIA's OpenGL driver keeps 72 KB for every thread that
//! ever started once a window was drawn (`deck_engine::workers`). A hidden
//! Fleet grew by 1 to 2 MB an hour from it (measured 2026-12-26). So `KEPT`
//! threads get a moment of work together before they have rested that long.

use std::ffi::c_void;
use std::time::Duration;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Threading::{
    CreateThreadpoolTimer, SetThreadpoolTimer, TrySubmitThreadpoolCallback, PTP_CALLBACK_INSTANCE,
    PTP_TIMER,
};

/// As many as were seen at work at once in a day.
const KEPT: usize = 3;
const EVERY: Duration = Duration::from_secs(45);
/// How much later Windows may do it, together with other timers.
const LATE: Duration = Duration::from_secs(10);
/// Long enough that all of them are at work at the same time.
const TOGETHER: Duration = Duration::from_millis(15);

/// Runs until the process ends.
pub fn keep_ready() {
    let timer =
        unsafe { CreateThreadpoolTimer(Some(on_timer), std::ptr::null_mut(), std::ptr::null()) };
    if timer == 0 {
        log::warn!("Windows gave no timer to keep its pool threads");
        return;
    }
    // Below zero: from now, in steps of 100 ns.
    let first = -(EVERY.as_nanos() as i64 / 100);
    let first = FILETIME {
        dwLowDateTime: first as u32,
        dwHighDateTime: (first >> 32) as u32,
    };
    let [every, late] = [EVERY, LATE].map(|time| time.as_millis() as u32);
    unsafe { SetThreadpoolTimer(timer, &first, every, late) };
}

unsafe extern "system" fn on_timer(_: PTP_CALLBACK_INSTANCE, _: *mut c_void, _: PTP_TIMER) {
    // This thread is one of them.
    for _ in 1..KEPT {
        unsafe {
            TrySubmitThreadpoolCallback(Some(at_work), std::ptr::null_mut(), std::ptr::null())
        };
    }
    std::thread::sleep(TOGETHER);
}

unsafe extern "system" fn at_work(_: PTP_CALLBACK_INSTANCE, _: *mut c_void) {
    #[cfg(test)]
    tests::note();
    std::thread::sleep(TOGETHER);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::sync::Mutex;
    use std::time::Instant;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;

    static SEEN: Mutex<Vec<u32>> = Mutex::new(Vec::new());

    pub(super) fn note() {
        // A panic here, on a thread of Windows, would end the whole test run.
        if let Ok(mut seen) = SEEN.lock() {
            seen.push(unsafe { GetCurrentThreadId() });
        }
    }

    #[test]
    fn the_same_few_threads_work_together_every_time() {
        const TIMES: usize = 20;
        for _ in 0..TIMES {
            unsafe { on_timer(0, std::ptr::null_mut(), 0) };
            std::thread::sleep(TOGETHER * 2);
        }
        // On a busy PC the last ones come late.
        let all = TIMES * (KEPT - 1);
        let until = Instant::now() + Duration::from_secs(10);
        while SEEN.lock().unwrap().len() < all && Instant::now() < until {
            std::thread::sleep(TOGETHER);
        }
        let seen = SEEN.lock().unwrap().clone();
        assert_eq!(seen.len(), all);
        let threads: BTreeSet<u32> = seen.iter().copied().collect();
        // Other tests use the pool too, so it may have a few more.
        assert!(threads.len() < TIMES, "{} threads", threads.len());
    }

    #[test]
    fn no_thread_rests_long_enough_to_end() {
        assert!(EVERY + LATE < Duration::from_secs(67));
    }
}
