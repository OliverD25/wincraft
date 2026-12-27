//! Fleet's window over the whole work area of its monitor. Windows keeps
//! the size and place from before, and gives them back; the kept place
//! (`place`) holds the same size with the mark "maximized", so it comes
//! back this way after a restart. Mini mode is never maximized.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IsZoomed, ShowWindow, SHOW_WINDOW_CMD, SW_MAXIMIZE, SW_RESTORE, SW_SHOW, SW_SHOWMAXIMIZED,
};

use crate::core::monitors::{self, Rect, Screen};

use super::full_screen::Full;
use super::place::Place;
use super::window::{keep_place, DeckUi};

pub(super) fn is(window: isize) -> bool {
    window != 0 && unsafe { IsZoomed(window as HWND) } != 0
}

/// Maximizes the window, or gives it its old size back. `ShowWindow` and
/// not egui's command: winit writes the whole window style for that, which
/// drops the tray style (`tray_home::keep_style`).
pub(super) fn set(state: &mut DeckUi, on: bool) {
    if state.window == 0 || is(state.window) == on {
        return;
    }
    if on {
        // The size it gets back later, before it is gone.
        keep_place(state);
    }
    let how = if on { SW_MAXIMIZE } else { SW_RESTORE };
    unsafe { ShowWindow(state.window as HWND, how) };
    keep_place(state);
    log::info!(
        "Fleet: {}",
        if on {
            "maximized"
        } else {
            "back to its own size"
        }
    );
}

/// Out of the maximized state with nothing noted: mini mode comes, and the
/// kept place still says how the full window was.
pub(super) fn restore(window: isize) {
    if is(window) {
        unsafe { ShowWindow(window as HWND, SW_RESTORE) };
    }
}

/// How the window comes on screen: as it was left.
pub(super) fn show_how(mini: bool, kept: Option<Place>, full: Option<Full>) -> SHOW_WINDOW_CMD {
    // A window over the whole monitor keeps that size while hidden.
    if !mini && full.is_none() && kept.is_some_and(|kept| kept.maximized) {
        SW_SHOWMAXIMIZED
    } else {
        SW_SHOW
    }
}

/// The place to keep while the window is maximized: the one from before,
/// on the monitor the window is on now.
pub(super) fn kept(before: Option<Place>, window: isize) -> Option<Place> {
    let screens = monitors::screens();
    let before = before?;
    let rect = [
        before.x,
        before.y,
        before.x + before.width,
        before.y + before.height,
    ];
    let from = monitors::screen_at(rect, &screens).map(|at| work(&screens, at));
    let to = monitors::screen_of(window as HWND, &screens).map(|at| work(&screens, at));
    Some(moved(before, from.zip(to)))
}

fn work(screens: &[Screen], at: usize) -> Rect {
    screens[at].work
}

/// `before` with the mark, as far from the corner of the new work area as
/// it was from the old one. `place::apply` keeps it inside.
fn moved(before: Place, works: Option<(Rect, Rect)>) -> Place {
    let (from, to) = works.unwrap_or_default();
    Place {
        x: before.x - from[0] + to[0],
        y: before.y - from[1] + to[1],
        maximized: true,
        ..before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEFORE: Place = Place {
        x: 100,
        y: 60,
        width: 360,
        height: 480,
        dpi: 96,
        maximized: false,
    };
    const LEFT: Rect = [0, 0, 1920, 1032];
    const RIGHT: Rect = [1920, 200, 4480, 1600];

    #[test]
    fn the_size_from_before_is_kept_and_not_the_monitors() {
        let kept = moved(BEFORE, Some((LEFT, LEFT)));
        assert_eq!(
            kept,
            Place {
                maximized: true,
                ..BEFORE
            }
        );
        assert_eq!(moved(BEFORE, None), kept, "no monitor was found");
    }

    #[test]
    fn maximized_on_another_monitor_it_comes_back_there() {
        let kept = moved(BEFORE, Some((LEFT, RIGHT)));
        assert_eq!((kept.x, kept.y), (2020, 260));
        assert_eq!((kept.width, kept.height), (360, 480));
    }

    #[test]
    fn it_comes_on_screen_as_it_was_left_and_mini_mode_never_maximized() {
        let big = Some(Place {
            maximized: true,
            ..BEFORE
        });
        assert_eq!(show_how(false, big, None), SW_SHOWMAXIMIZED);
        assert_eq!(show_how(true, big, None), SW_SHOW);
        assert_eq!(show_how(false, Some(BEFORE), None), SW_SHOW);
        assert_eq!(show_how(false, None, None), SW_SHOW);
    }

    #[test]
    fn with_no_window_nothing_is_maximized() {
        let mut state = DeckUi::default();
        set(&mut state, true);
        assert!(!is(0) && state.kept.is_none());
        assert_eq!(kept(None, 0), None);
    }
}
