//! Fleet across monitors. On Win+Shift+Left or Right Fleet goes
//! to the next monitor: by its own keys hook (`monitor_keys`), since
//! Windows leaves a tray window where it is, or after Windows moved it.
//! It goes to the place it had last on that monitor, or, the first time there, as
//! far from the same edges as on the monitor it came from. Its size stays;
//! it only shrinks when the monitor is too small for it.
//!
//! A move by the mouse is never answered: the place where a drag ends is
//! simply kept as the place on that monitor.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_DOWN, VK_LEFT, VK_LWIN, VK_RIGHT, VK_RWIN, VK_UP,
};
use windows_sys::Win32::UI::Shell::{
    DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongPtrW, IsIconic, IsWindowVisible, SetWindowPos, GWL_EXSTYLE,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WINDOWPOS, WM_ENTERSIZEMOVE,
    WM_EXITSIZEMOVE, WM_NCDESTROY, WM_WINDOWPOSCHANGING, WS_EX_TOOLWINDOW,
};

use crate::core::monitors::{self, Rect, Screen};
use crate::core::{config, instance, key_state, renamed, window_place};
use crate::ui::reveal::cover;

use super::full_screen;
use super::maximize;
use super::monitor_keys;
use super::place::{self, Place};
use super::window::{keep_place, viewport_id, DeckUi};

/// The top-left corner Fleet had last on one monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
}

/// The last spot on each monitor, by `key`.
pub type Spots = BTreeMap<String, Spot>;

const SUBCLASS_ID: usize = 0x5743_444D;
/// A move by the keys older than this is not answered any more: the
/// window was hidden, or the frame never came.
const FRESH: Duration = Duration::from_secs(3);

/// True between the start and the end of a drag or a resize by the mouse.
static DRAGGING: AtomicBool = AtomicBool::new(false);
/// True while Fleet moves itself, so the watcher leaves that move be.
static SELF_MOVE: AtomicBool = AtomicBool::new(false);
/// Where the window was when Windows started to move it by the keys.
static KEY_MOVE: Mutex<Option<(Rect, Instant)>> = Mutex::new(None);
/// Asks Fleet's window for a frame, so it answers the move at once.
type Wake = Arc<dyn Fn() + Send + Sync>;
static WAKE: Mutex<Option<Wake>> = Mutex::new(None);

pub fn path() -> PathBuf {
    renamed::file("monitors")
}

/// A monitor's name in the file: its rectangle on the screen. The same
/// monitor in the same layout has the same rectangle after a restart; a
/// monitor that moved or went away is simply not found.
pub fn key(monitor: Rect) -> String {
    format!(
        "{},{},{},{}",
        monitor[0], monitor[1], monitor[2], monitor[3]
    )
}

pub fn load(path: &Path) -> Spots {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(path: &Path, spots: &Spots) {
    let Ok(text) = serde_json::to_string(spots) else {
        return;
    };
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("Fleet: could not save its place on each monitor: {err}");
    }
}

/// Keeps `spot` as the last one on `monitor`; writes only on a change.
pub fn remember_on(path: &Path, monitor: Rect, spot: Spot) {
    let mut spots = load(path);
    if spots.insert(key(monitor), spot) != Some(spot) {
        save(path, &spots);
    }
}

/// Keeps the full window's `place` as the last one on the monitor it is on.
pub fn remember(place: Place) {
    let rect = [
        place.x,
        place.y,
        place.x + place.width,
        place.y + place.height,
    ];
    let screens = monitors::screens();
    if let Some(at) = monitors::screen_at(rect, &screens) {
        let spot = Spot {
            x: place.x,
            y: place.y,
        };
        remember_on(&path(), screens[at].rect, spot);
    }
}

/// Where the window goes on the monitor with the work area `to_work`.
/// `from` is where it was on the monitor with `from_work`, `size` the
/// size it has now and `remembered` its last spot on the new monitor.
/// Without a spot it keeps its distance to the nearer edge on each side.
/// The size stays, shrunk only to fit; the window always ends inside.
pub fn choose(
    from_work: Rect,
    from: Rect,
    to_work: Rect,
    remembered: Option<Spot>,
    size: (i32, i32),
) -> Rect {
    let width = size.0.min(to_work[2] - to_work[0]).max(1);
    let height = size.1.min(to_work[3] - to_work[1]).max(1);
    let at = match remembered {
        Some(spot) => (spot.x, spot.y),
        None => (
            same_gap(
                from_work[0],
                from_work[2],
                from[0],
                from[2],
                to_work[0],
                to_work[2],
                width,
            ),
            same_gap(
                from_work[1],
                from_work[3],
                from[1],
                from[3],
                to_work[1],
                to_work[3],
                height,
            ),
        ),
    };
    let work = (to_work[0], to_work[1], to_work[2], to_work[3]);
    let (x, y) = window_place::kept_inside(work, (width, height), at);
    [x, y, x + width, y + height]
}

/// One side of `choose`'s edge rule: the start of a `length` window on
/// `to_start..to_end` with the same gap to the nearer edge as `start..end`
/// had on `from_start..from_end`. Even gaps count from the start.
fn same_gap(
    from_start: i32,
    from_end: i32,
    start: i32,
    end: i32,
    to_start: i32,
    to_end: i32,
    length: i32,
) -> i32 {
    let before = start - from_start;
    let after = from_end - end;
    if before <= after {
        to_start + before
    } else {
        to_end - after - length
    }
}

/// The monitor `step` places from `from` in the left-to-right order, round
/// at the ends, as Windows goes with Win+Shift+Left and Right.
pub fn step_screen(from: usize, step: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (from as isize + step).rem_euclid(count as isize) as usize
}

/// Starts listening to Fleet's window for moves Windows makes by the
/// keys. Call it on the thread that owns the window; a second call for the
/// same window does nothing.
pub fn watch(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let handle = hwnd as HWND;
    let mut data = 0usize;
    if unsafe { GetWindowSubclass(handle, Some(proc), SUBCLASS_ID, &mut data) } != 0 {
        return;
    }
    if unsafe { SetWindowSubclass(handle, Some(proc), SUBCLASS_ID, 0) } == 0 {
        log::warn!("Fleet: could not follow moves to another monitor");
    }
}

/// Win with an arrow held: Windows moves or snaps the window in front by
/// the keys. Fleet's own moves happen with no arrow held.
fn arrow_keys_held() -> bool {
    let win = key_state::key_down(VK_LWIN) || key_state::key_down(VK_RWIN);
    win && [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN]
        .into_iter()
        .any(key_state::key_down)
}

fn note_key_move(hwnd: HWND) {
    let Some(rect) = window_place::rect(hwnd) else {
        return;
    };
    if let Ok(mut slot) = KEY_MOVE.lock() {
        // The first message of a move has the place it started from.
        if slot.is_none_or(|(_, at)| at.elapsed() >= FRESH) {
            *slot = Some((rect, Instant::now()));
        }
    }
    wake();
}

unsafe extern "system" fn proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match message {
        WM_ENTERSIZEMOVE => DRAGGING.store(true, Ordering::Relaxed),
        WM_EXITSIZEMOVE => DRAGGING.store(false, Ordering::Relaxed),
        WM_WINDOWPOSCHANGING if lparam != 0 => {
            let flags = unsafe { (*(lparam as *const WINDOWPOS)).flags };
            let ours = SELF_MOVE.load(Ordering::Relaxed);
            if flags & SWP_NOMOVE == 0
                && !ours
                && !DRAGGING.load(Ordering::Relaxed)
                && arrow_keys_held()
            {
                note_key_move(hwnd);
            }
        }
        WM_NCDESTROY => {
            unsafe { RemoveWindowSubclass(hwnd, Some(proc), SUBCLASS_ID) };
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// Asks Fleet's window for a frame now, from any thread.
pub fn wake() {
    let wake = WAKE.lock().ok().and_then(|wake| wake.clone());
    if let Some(wake) = wake {
        wake();
    }
}

fn rect_text(rect: Rect) -> String {
    format!("{},{} to {},{}", rect[0], rect[1], rect[2], rect[3])
}

/// One frame of Fleet's window: keeps the monitor keys hook in only
/// while Fleet has the keyboard, moves where the hook asked, and
/// answers a move to another monitor that Windows made by the keys.
pub(super) fn frame(ctx: &egui::Context, state: &mut DeckUi) {
    if state.window == 0 {
        return;
    }
    if let Ok(mut wake) = WAKE.lock() {
        if wake.is_none() {
            let repaint = ctx.clone();
            *wake = Some(Arc::new(move || repaint.request_repaint_of(viewport_id())));
        }
    }
    let hwnd = state.window as HWND;
    let shown = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
    let has_keyboard = unsafe { GetForegroundWindow() } == hwnd;
    let test_copy = instance::is_test();
    if test_copy && has_keyboard {
        monitor_keys::say_test_copy();
    }
    let want = monitor_keys::wanted(has_keyboard, shown, test_copy);
    let why = if want {
        "Fleet has the keyboard"
    } else if !shown {
        "Fleet is hidden"
    } else {
        "Fleet lost the keyboard"
    };
    monitor_keys::keep(state.window, want, why);
    if let Some(line) = monitor_keys::take_seen() {
        log::info!("{line}");
    }
    let mini = state.mini_on == Some(true);
    let tray_window = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW;
    monitor_keys::take_sizes(tray_window != 0 && !mini);
    if let Some(maximized) = monitor_keys::take_size() {
        full_screen::leave(state);
        maximize::set(state, maximized);
        ctx.request_repaint();
    }
    let step = monitor_keys::take_step();
    let moved = KEY_MOVE.lock().ok().and_then(|mut slot| slot.take());
    let maximized = maximize::is(state.window);
    let steady = shown && !maximized && state.full.is_none();
    if let Some(step) = step {
        let side = if step < 0 { "left" } else { "right" };
        if !shown {
            log::info!("Fleet: no move to the {side}: the window is hidden");
            return;
        }
        let screens = monitors::screens();
        let (Some(from), Some(before)) = (
            monitors::screen_of(hwnd, &screens),
            window_place::rect(hwnd),
        ) else {
            log::info!("Fleet: no move to the {side}: its monitor was not found");
            return;
        };
        let to = step_screen(from, step, screens.len());
        if to == from {
            log::info!("Fleet: no move to the {side}: only one monitor");
            return;
        }
        log::info!("Fleet: the keys move it to the monitor on the {side}");
        if state.full.is_some() {
            // It covers that monitor; the old size follows on the way back.
            full_screen::over(state.window, screens[to].rect);
            return;
        }
        if !maximized {
            go_to(state, &screens, from, to, before);
            return;
        }
        // Its own size moves, and is maximized again there; covered, so
        // that the small window does not flash.
        cover(state.window);
        maximize::set(state, false);
        if let Some(own) = window_place::rect(hwnd) {
            go_to(state, &screens, from, to, own);
        }
        maximize::set(state, true);
        super::reveal::covered_again(state);
        ctx.request_repaint();
        return;
    }
    let Some((before, _)) = moved.filter(|(_, at)| at.elapsed() < FRESH) else {
        return;
    };
    if !steady {
        log::info!("Fleet: Windows moved it by the keys; not followed: hidden or maximised");
        return;
    }
    let screens = monitors::screens();
    let (Some(from), Some(to)) = (
        monitors::screen_at(before, &screens),
        monitors::screen_of(hwnd, &screens),
    ) else {
        return;
    };
    if from == to {
        return;
    }
    log::info!("Fleet: Windows moved it by the keys to another monitor; it follows");
    go_to(state, &screens, from, to, before);
}

/// Puts the window on monitor `to` by `choose`. It was at `before` on
/// monitor `from`.
fn go_to(state: &mut DeckUi, screens: &[Screen], from: usize, to: usize, before: Rect) {
    // The watcher must not take this move for one Windows made.
    SELF_MOVE.store(true, Ordering::Relaxed);
    let chosen = place_on(state, screens, from, to, before);
    SELF_MOVE.store(false, Ordering::Relaxed);
    let (source, target) = (screens[from], screens[to]);
    match chosen {
        Some((rect, remembered)) => log::info!(
            "Fleet: monitor {} to monitor {}; placed at {} ({})",
            rect_text(source.rect),
            rect_text(target.rect),
            rect_text(rect),
            if remembered {
                "its last place there"
            } else {
                "the same edge distances"
            }
        ),
        None => log::info!("Fleet: no move: its window rectangle could not be read"),
    }
}

/// `go_to`'s work. Returns the place it chose and whether it was the
/// remembered one.
fn place_on(
    state: &mut DeckUi,
    screens: &[Screen],
    from: usize,
    to: usize,
    before: Rect,
) -> Option<(Rect, bool)> {
    let hwnd = state.window as HWND;
    let (source, target) = (screens[from], screens[to]);
    let mini = state.mini_on == Some(true);
    if !mini {
        let spot = Spot {
            x: before[0],
            y: before[1],
        };
        remember_on(&path(), source.rect, spot);
    }
    if monitors::screen_of(hwnd, screens) != Some(to) {
        // Moved there first, so Windows gives it that monitor's scale and
        // the size below is the one it has there.
        window_place::place_at(hwnd, (target.work[0], target.work[1]));
    }
    let [left, top, right, bottom] = window_place::rect(hwnd)?;
    let remembered = load(&path()).get(&key(target.rect)).copied();
    let rect = choose(
        source.work,
        before,
        target.work,
        remembered,
        (right - left, bottom - top),
    );
    // Mini mode's column keeps the size egui gives it.
    let size_flag = if mini { SWP_NOSIZE } else { 0 };
    unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            rect[0],
            rect[1],
            rect[2] - rect[0],
            rect[3] - rect[1],
            SWP_NOZORDER | SWP_NOACTIVATE | size_flag,
        )
    };
    if mini {
        // The full window comes back on this monitor when mini mode ends.
        if let Some(kept) = state.kept {
            let moved = Place {
                x: rect[0],
                y: rect[1],
                ..kept
            };
            state.kept = Some(moved);
            place::save(&place::path(), moved);
        }
    } else {
        keep_place(state);
    }
    Some((rect, remembered.is_some()))
}

#[cfg(test)]
mod tests;
