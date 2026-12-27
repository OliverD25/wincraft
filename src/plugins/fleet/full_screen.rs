//! F11: Fleet's window over the whole monitor it is on, the taskbar too,
//! and F11 back. It is a plain size over the monitor and not egui's
//! Fullscreen: winit writes the whole window style for that, which drops the
//! tray style (`tray_home::keep_style`). The kept place (`place`) is not
//! written while it lasts, so a restart starts in the old size.
//!
//! Windows lowers the taskbar only for a full window that has a taskbar
//! button, and Fleet's has none. So it is put on top while it is full, and
//! goes behind an app that comes to the front on the same monitor. Each
//! change of the size is one step: hiding the window for it, or a smaller
//! size on the way, let the app behind show for a moment.

use egui::{Key, Ui};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IsIconic, SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SET_WINDOW_POS_FLAGS, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
};

use crate::core::monitors::{self, Rect};
use crate::core::window_place;

use super::maximize;
use super::place::{self, Place};
use super::window::{keep_place, DeckUi};

mod level;
mod shell;

/// What the window had before it covered its monitor.
#[derive(Clone, Copy, Debug)]
pub(super) struct Full {
    back: Place,
    maximized: bool,
    /// It is on top only because it is full, not by the pin.
    raised: bool,
}

/// F11 with no other key; a key held down counts once.
fn asked(events: &[egui::Event]) -> bool {
    events.iter().any(|event| {
        matches!(event, egui::Event::Key { key: Key::F11, pressed: true, repeat: false, modifiers, .. }
            if modifiers.is_none())
    })
}

/// F11 of this frame. It types nothing, so a text field does not keep it.
/// Mini mode's column stays a column.
pub(super) fn keys(ui: &Ui, state: &mut DeckUi, mini: bool) {
    if !mini && ui.input(|i| asked(&i.events)) {
        match state.full {
            Some(_) => leave(state),
            None => enter(state),
        }
        ui.ctx().request_repaint();
    }
}

fn enter(state: &mut DeckUi) {
    if state.window == 0 || state.mini_on == Some(true) {
        return;
    }
    // The size it gets back, before it is gone.
    keep_place(state);
    let maximized = maximize::is(state.window);
    let now = if maximized {
        state.kept
    } else {
        place::read(state.window)
    };
    let screens = monitors::screens();
    let at = monitors::screen_of(state.window as HWND, &screens);
    let (Some(back), Some(at)) = (now, at) else {
        return;
    };
    let raised = !level::is_on_top(state.window);
    state.full = Some(Full {
        back: Place {
            maximized: false,
            ..back
        },
        maximized,
        raised,
    });
    if maximized {
        maximize::forget(state.window);
    }
    let level = if raised { Some(HWND_TOPMOST) } else { None };
    put(state.window, screens[at].rect, level, SWP_FRAMECHANGED);
    bare(state.window);
    shell::mark(state.window, true);
    log::info!("Fleet: full screen");
}

/// Back to the size, the place and the maximized state from before, on the
/// monitor it is on now. Does nothing when it does not cover one.
pub(super) fn leave(state: &mut DeckUi) {
    let Some(full) = state.full.take() else {
        return;
    };
    if state.window == 0 {
        return;
    }
    let back = here(full.back, state.window);
    shell::mark(state.window, false);
    // The border and the round corners are set again (`reveal`).
    state.border = None;
    let rect = place::rect_now(state.window, back);
    if full.maximized {
        if full.raised {
            level::lower(state.window);
        }
        maximize::from_full(state.window, rect);
        // The kept place never changed: it still says "maximized".
    } else {
        let level = if full.raised {
            Some(HWND_NOTOPMOST)
        } else {
            None
        };
        put(state.window, rect, level, 0);
        // Inside the work area, when the monitors changed meanwhile.
        place::apply(state.window, back);
    }
    keep_place(state);
    log::info!("Fleet: full screen ended");
}

/// `back` moved to the monitor the window is on now, as a maximized window's
/// kept place moves.
fn here(back: Place, window: isize) -> Place {
    maximize::kept(Some(back), window).map_or(back, |moved| Place {
        maximized: false,
        ..moved
    })
}

/// One frame while full screen; `pinned` is "Stay on top". Windows may have moved the window to
/// another monitor (Win+Shift+arrow, a monitor gone) or maximized it; it
/// covers the monitor it is on then.
pub(super) fn frame(state: &mut DeckUi, pinned: bool) {
    let window = state.window as HWND;
    if state.full.is_none() || state.window == 0 || unsafe { IsIconic(window) } != 0 {
        return;
    }
    maximize::restore(state.window);
    level::keep(state, pinned);
    let screens = monitors::screens();
    let Some(screen) = monitors::screen_of(window, &screens).map(|at| screens[at].rect) else {
        return;
    };
    if window_place::rect(window).is_some_and(|now| now != screen) {
        over(state.window, screen);
    }
}

/// Puts the window over `monitor`, whole.
pub(super) fn over(window: isize, monitor: Rect) {
    put(window, monitor, None, 0);
}

/// The size, the place and the level in one step.
fn put(window: isize, rect: Rect, level: Option<HWND>, more: SET_WINDOW_POS_FLAGS) {
    let [left, top, right, bottom] = rect;
    let keep = if level.is_none() { SWP_NOZORDER } else { 0 };
    unsafe {
        SetWindowPos(
            window as HWND,
            level.unwrap_or(std::ptr::null_mut()),
            left,
            top,
            right - left,
            bottom - top,
            SWP_NOACTIVATE | keep | more,
        )
    };
}

/// No border line and square corners: there is nothing round the window.
fn bare(window: isize) {
    for (attribute, value) in [
        (DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND as u32),
        (DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE),
    ] {
        unsafe {
            DwmSetWindowAttribute(
                window as HWND,
                attribute as u32,
                (&value as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            )
        };
    }
}

/// The state as after F11, for tests with no window.
#[cfg(test)]
pub(super) fn pretend(state: &mut DeckUi) {
    let back = Place {
        x: 0,
        y: 0,
        width: 900,
        height: 700,
        dpi: 96,
        maximized: false,
    };
    state.full = Some(Full {
        back,
        maximized: false,
        raised: false,
    });
}

#[cfg(test)]
mod tests;
