//! Win+Shift+Left and Right for ClaudeDeck itself. Windows leaves a tray
//! window (a tool window) where it is on these keys, and it keeps them
//! from the window too, so ClaudeDeck never sees them. While ClaudeDeck
//! has the keyboard, and only then, a low-level keyboard hook takes these
//! two combinations, sends the mask key so the Start menu does not open
//! when Win goes up, and tells ClaudeDeck's window to move. A tray window
//! gets no Win+Up and Win+Down either, so the hook takes those too, only
//! then: maximize, and back. Every other key goes on untouched.
//!
//! The hook runs on its own thread (`core::ll_hook`) and only decides and
//! posts; the move happens in the window's next frame. It is out whenever
//! ClaudeDeck is not in front (Principle 5). A read-only test instance
//! never puts it in: it only logs that it would have.

use std::sync::atomic::{AtomicBool, AtomicI8, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_SHIFT, MOD_WIN, VK_DOWN, VK_LEFT, VK_RIGHT, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, KBDLLHOOKSTRUCT, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::core::ll_hook::HookThread;
use crate::core::{instance, key_state, mask_key};

/// What the hook does with one key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Pass,
    /// Keep the key from Windows and move to the monitor on the left.
    Left,
    Right,
    /// Keep the key from Windows and do nothing: the repeat or the release
    /// of an arrow the hook took.
    Keep,
}

/// The hook's rule. `modifiers` are the `MOD_*` bits held now, `ours`
/// whether ClaudeDeck's window is in front, `taken` the arrow the hook took
/// last and has not seen go up (0 for none).
pub fn decide(vk: u32, down: bool, modifiers: u32, ours: bool, taken: u32) -> Decision {
    if vk == taken && taken != 0 {
        return Decision::Keep;
    }
    let arrow = vk == u32::from(VK_LEFT) || vk == u32::from(VK_RIGHT);
    if !down || !arrow || !ours || modifiers != MOD_WIN | MOD_SHIFT {
        return Decision::Pass;
    }
    if vk == u32::from(VK_LEFT) {
        Decision::Left
    } else {
        Decision::Right
    }
}

/// Whether the hook should be in: ClaudeDeck's window is shown and has the
/// keyboard, and this is not a read-only test copy.
pub fn wanted(has_keyboard: bool, shown: bool, test_copy: bool) -> bool {
    has_keyboard && shown && !test_copy
}

/// ClaudeDeck's window, for the hook's "is it in front".
static OWN: AtomicIsize = AtomicIsize::new(0);
/// The arrow the hook took and has not seen go up.
static TAKEN: AtomicU32 = AtomicU32::new(0);
/// ClaudeDeck's window is a tray window with its full list, so Windows
/// leaves Win+Up and Win+Down to it.
static SIZES: AtomicBool = AtomicBool::new(false);
/// The size the hook asked for: 1 maximized, -1 the old size, 0 none.
static PENDING_SIZE: AtomicI8 = AtomicI8::new(0);
/// The move the hook asked for: -1 left, 1 right, 0 none.
static PENDING: AtomicI8 = AtomicI8::new(0);
/// What the hook saw, for the window's log line: keys, window in front,
/// whether it was ClaudeDeck's.
static SEEN: Mutex<Option<(&'static str, isize, bool)>> = Mutex::new(None);
static WORKER: Mutex<Option<HookThread>> = Mutex::new(None);
/// The test copy said once that it skips the hook.
static SAID: AtomicU32 = AtomicU32::new(0);

fn lock<T>(cell: &'static Mutex<T>) -> MutexGuard<'static, T> {
    cell.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Puts the hook in or takes it out, as `wanted` says for `hwnd`. `why`
/// names the reason for the log line.
pub fn keep(hwnd: isize, want: bool, why: &str) {
    OWN.store(hwnd, Ordering::Relaxed);
    let mut worker = lock(&WORKER);
    if want && worker.is_none() {
        *worker = HookThread::start(
            "Fleet monitor keys",
            vec![(WH_KEYBOARD_LL, Some(hook_proc))],
        );
        match worker.is_some() {
            true => log::info!("Fleet: monitor keys hook started ({why})"),
            false => log::warn!("Fleet: Windows refused the monitor keys hook ({why})"),
        }
    } else if !want {
        if let Some(thread) = worker.take() {
            thread.stop();
            TAKEN.store(0, Ordering::Relaxed);
            log::info!("Fleet: monitor keys hook stopped ({why})");
        }
    }
}

/// The test copy's line, once: it never puts the hook in.
pub fn say_test_copy() {
    if instance::is_test() && SAID.swap(1, Ordering::Relaxed) == 0 {
        log::info!("read-only test instance: the monitor keys hook is skipped");
    }
}

/// Takes the hook out, whatever ClaudeDeck's window does now.
pub fn off(why: &str) {
    keep(0, false, why);
}

/// The move the hook asked for since the last look: -1 left, 1 right.
pub fn take_step() -> Option<isize> {
    match PENDING.swap(0, Ordering::Relaxed) {
        0 => None,
        step => Some(isize::from(step)),
    }
}

/// Says whether Win+Up and Win+Down are ClaudeDeck's to do.
pub fn take_sizes(ours: bool) {
    SIZES.store(ours, Ordering::Relaxed);
}

/// The size the hook asked for since the last look: true is maximized.
pub fn take_size() -> Option<bool> {
    match PENDING_SIZE.swap(0, Ordering::Relaxed) {
        0 => None,
        size => Some(size > 0),
    }
}

/// Win+Up maximizes and Win+Down gives the old size back; None passes the
/// key on, as Win+Down on a window that is not maximized.
pub fn size_asked(vk: u32, down: bool, modifiers: u32, maximized: bool) -> Option<bool> {
    if !down || modifiers != MOD_WIN {
        return None;
    }
    if vk == u32::from(VK_UP) {
        Some(true)
    } else {
        (vk == u32::from(VK_DOWN) && maximized).then_some(false)
    }
}

/// What the hook saw since the last look, as a log line.
pub fn take_seen() -> Option<String> {
    let (keys, front, ours) = SEEN.try_lock().ok()?.take()?;
    Some(format!(
        "Fleet: monitor keys {keys}; window in front {front:#x} ({})",
        if ours {
            "Fleet's"
        } else {
            "not Fleet's, passed on"
        }
    ))
}

fn note(keys: &'static str, front: isize, ours: bool) {
    // Never waits: the hook must answer at once.
    if let Ok(mut seen) = SEEN.try_lock() {
        *seen = Some((keys, front, ours));
    }
    super::monitors::wake();
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    if code < 0 || lparam == 0 {
        return pass();
    }
    let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
    let event = wparam as u32;
    let down = event == WM_KEYDOWN || event == WM_SYSKEYDOWN;
    let up = event == WM_KEYUP || event == WM_SYSKEYUP;
    let vk = info.vkCode;
    if (!down && !up) || mask_key::is_ours(info.dwExtraInfo) || vk == mask_key::VK {
        return pass();
    }
    let front = unsafe { GetForegroundWindow() } as isize;
    let ours = front != 0 && front == OWN.load(Ordering::Relaxed);
    let modifiers = key_state::modifiers_now();
    let taken = TAKEN.load(Ordering::Relaxed);
    let decision = decide(vk, down, modifiers, ours, taken);
    if up && vk == taken {
        TAKEN.store(0, Ordering::Relaxed);
    }
    let size = (decision == Decision::Pass && ours && SIZES.load(Ordering::Relaxed))
        .then(|| size_asked(vk, down, modifiers, super::maximize::is(front)))
        .flatten();
    if let Some(maximize) = size {
        TAKEN.store(vk, Ordering::Relaxed);
        PENDING_SIZE.store(if maximize { 1 } else { -1 }, Ordering::Relaxed);
        mask_key::send("Fleet");
        note(if maximize { "Win+Up" } else { "Win+Down" }, front, true);
        return 1;
    }
    match decision {
        Decision::Pass => {
            let combo = down
                && modifiers == MOD_WIN | MOD_SHIFT
                && (vk == u32::from(VK_LEFT) || vk == u32::from(VK_RIGHT));
            if combo {
                note("Win+Shift+arrow", front, false);
            }
            pass()
        }
        Decision::Keep => 1,
        Decision::Left | Decision::Right => {
            TAKEN.store(vk, Ordering::Relaxed);
            let (step, keys) = if decision == Decision::Left {
                (-1, "Win+Shift+Left")
            } else {
                (1, "Win+Shift+Right")
            };
            PENDING.store(step, Ordering::Relaxed);
            // Win goes up later with nothing Windows saw in between, which
            // opens the Start menu; the mask key is that something.
            mask_key::send("Fleet");
            note(keys, front, true);
            1
        }
    }
}

#[cfg(test)]
mod tests;
