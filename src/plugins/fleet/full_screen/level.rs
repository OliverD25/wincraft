//! Which windows Fleet lies above while it is full screen: the taskbar and
//! all apps, until another app comes to the front on the same monitor.

use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongPtrW, GetWindowThreadProcessId, GWL_EXSTYLE, WS_EX_TOPMOST,
};

use crate::core::windows_list::class_name;

use super::*;

/// Parts of Windows itself: they come over a full window by themselves and
/// go again, so Fleet keeps its level under them.
const WINDOWS_OWN: [&str; 7] = [
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Progman",
    "WorkerW",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "ForegroundStaging",
];

/// What the level is to be, from what was done and what is in front.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    Raise,
    /// Behind the app in front.
    Behind,
    /// The pin holds it on top now, not the full screen.
    Pinned,
    Nothing,
}

pub(super) fn step(raised: bool, pinned: bool, other_app_here: bool) -> Step {
    match (raised, pinned, other_app_here) {
        (true, true, _) => Step::Pinned,
        (true, false, true) => Step::Behind,
        (false, false, false) => Step::Raise,
        _ => Step::Nothing,
    }
}

pub(super) fn keep(state: &mut DeckUi, pinned: bool) {
    let window = state.window;
    let Some(full) = state.full.as_mut() else {
        return;
    };
    let front = other_app_here(window);
    match step(full.raised, pinned, front.is_some()) {
        Step::Raise => {
            move_to(window, HWND_TOPMOST);
            full.raised = true;
        }
        Step::Behind => {
            lower(window);
            if let Some(front) = front.filter(|front| !is_on_top(*front)) {
                move_to(window, front as HWND);
            }
            full.raised = false;
        }
        Step::Pinned => full.raised = false,
        Step::Nothing => {}
    }
}

/// The window of another app that has the keyboard on Fleet's monitor.
fn other_app_here(window: isize) -> Option<isize> {
    let front = unsafe { GetForegroundWindow() };
    if front.is_null() || front as isize == window {
        return None;
    }
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(front, &mut process) };
    if process == std::process::id() || WINDOWS_OWN.contains(&class_name(front).as_str()) {
        return None;
    }
    let screens = monitors::screens();
    let same =
        monitors::screen_of(front, &screens) == monitors::screen_of(window as HWND, &screens);
    same.then_some(front as isize)
}

pub(super) fn is_on_top(window: isize) -> bool {
    let style = unsafe { GetWindowLongPtrW(window as HWND, GWL_EXSTYLE) };
    style as u32 & WS_EX_TOPMOST != 0
}

pub(super) fn lower(window: isize) {
    move_to(window, HWND_NOTOPMOST);
}

fn move_to(window: isize, after: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    unsafe { SetWindowPos(window as HWND, after, 0, 0, 0, 0, flags) };
}
