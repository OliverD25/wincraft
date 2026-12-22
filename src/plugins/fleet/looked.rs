//! When the user turns to Fleet's window: it appears, or gets the keyboard.
//! The host then looks for a newer version, as it does when the palette
//! opens. The Fleet app has no palette, and its update button is here.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic, IsWindowVisible};

use super::window::DeckUi;
use crate::core::ui_bridge::{HostChannel, HostRequest};

/// How the window was at its last frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    pub shown: bool,
    pub keyboard: bool,
}

/// Whether the user turned to the window between two frames.
pub fn turned_to(before: Looked, now: Looked) -> bool {
    now.shown && (!before.shown || (now.keyboard && !before.keyboard))
}

/// One frame of the window, also of the mini one: tells the host once each
/// time the user turns to it. The host decides whether a check is due.
pub(super) fn frame(state: &mut DeckUi, to_host: &HostChannel) {
    let hwnd = state.window as HWND;
    let shown = state.window != 0 && unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
    let now = Looked {
        shown,
        keyboard: shown && unsafe { GetForegroundWindow() } == hwnd,
    };
    note(state, now, to_host);
}

pub(super) fn note(state: &mut DeckUi, now: Looked, to_host: &HostChannel) {
    let before = std::mem::replace(&mut state.looked, now);
    if turned_to(before, now) {
        to_host.send(HostRequest::UpdateWindowSeen);
    }
}
