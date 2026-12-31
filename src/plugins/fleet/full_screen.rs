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
//!
//! It is one pixel larger than the monitor (`cover`). The graphics driver
//! takes an OpenGL window of exactly the monitor's size for a full-screen
//! game and switches the monitor to it: the screen was dark for up to 1.3 s
//! at each F11 in 0.22.1.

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

use crate::core::monitors::{self, Rect, Screen};
use crate::core::notice::quiet;
use crate::core::window_place;

use super::maximize;
use super::place::{self, Place};
use super::window::{keep_place, DeckUi};

mod level;
pub(super) mod shell;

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
    put(state.window, cover(at, &screens), level, SWP_FRAMECHANGED);
    bare(state.window);
    shell::mark(state.window, true);
    quiet::own_full(state.window);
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
    back_to(state.window, full);
    // The border and the round corners are set again (`reveal`).
    state.border = None;
    // Maximized, the kept place never changed: it still says so.
    keep_place(state);
    log::info!("Fleet: full screen ended");
}

/// Gives the window its size, place and level from before `full`.
fn back_to(window: isize, full: Full) {
    let back = here(full.back, window);
    shell::mark(window, false);
    quiet::own_full(0);
    let rect = place::rect_now(window, back);
    let level = if full.raised {
        Some(HWND_NOTOPMOST)
    } else {
        None
    };
    if full.maximized {
        // First the mark, then the size: the other way round the small size
        // is on screen first, with the apps behind all round it.
        maximize::remember(window);
        let whole = maximize::size(window).unwrap_or(rect);
        put(window, whole, level, SWP_FRAMECHANGED);
        maximize::keep_own(window, rect);
    } else {
        put(window, rect, level, 0);
        // Inside the work area, when the monitors changed meanwhile.
        place::apply(window, back);
    }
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
    let Some(at) = monitors::screen_of(window, &screens) else {
        return;
    };
    if window_place::rect(window).is_some_and(|now| now != cover(at, &screens)) {
        over(state.window, at, &screens);
    }
}

/// Puts the window over the whole monitor `at`.
pub(super) fn over(window: isize, at: usize, screens: &[Screen]) {
    put(window, cover(at, screens), None, 0);
}

fn cover(at: usize, screens: &[Screen]) -> Rect {
    let all: Vec<Rect> = screens.iter().map(|screen| screen.rect).collect();
    beyond(at, &all)
}

/// The monitor and one pixel more, at an edge where no other monitor would
/// show it. With monitors at every edge it is one pixel less at the bottom.
fn beyond(at: usize, monitors: &[Rect]) -> Rect {
    let [left, top, right, bottom] = monitors[at];
    let larger = [
        [left, top, right, bottom + 1],
        [left, top, right + 1, bottom],
        [left - 1, top, right, bottom],
        [left, top - 1, right, bottom],
    ];
    let is_free = |rect: &Rect| {
        let mut others = monitors.iter().enumerate().filter(|(i, _)| *i != at);
        !others.any(|(_, other)| {
            rect[0] < other[2] && other[0] < rect[2] && rect[1] < other[3] && other[1] < rect[3]
        })
    };
    let free = larger.into_iter().find(is_free);
    free.unwrap_or([left, top, right, bottom - 1])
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
