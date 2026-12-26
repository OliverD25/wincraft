//! Puts a plugin window on the screen: in the middle of the monitor under
//! the mouse (or of the main one, `open_on_main`), or back where the user left it. Positions are physical pixels,
//! so winit corrects the size itself when the monitor has another scale; the
//! window is then placed once more with its new size.

use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowRect, SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
};

/// Left, top, right, bottom.
pub type Area = (i32, i32, i32, i32);

/// The top-left corner that puts a `size` window in the middle of `work`.
pub fn centred(work: Area, size: (i32, i32)) -> (i32, i32) {
    let x = (work.0 + (work.2 - work.0 - size.0) / 2).max(work.0);
    let y = (work.1 + (work.3 - work.1 - size.1) / 2).max(work.1);
    (x, y)
}

/// The top-left corner that puts a `size` window in the middle across
/// `work` and near its top: a twentieth of the height down, or in the
/// middle when it is too tall for that.
pub fn near_top(work: Area, size: (i32, i32)) -> (i32, i32) {
    let height = work.3 - work.1;
    let spare = (height - size.1).max(0);
    let x = (work.0 + (work.2 - work.0 - size.0) / 2).max(work.0);
    (x, work.1 + (spare / 2).min(height / 20))
}

/// `at` moved just enough to keep the whole `size` window inside `work`, so
/// a monitor that got smaller or went away never hides it.
pub fn kept_inside(work: Area, size: (i32, i32), at: (i32, i32)) -> (i32, i32) {
    let x = at.0.min(work.2 - size.0).max(work.0);
    let y = at.1.min(work.3 - size.1).max(work.1);
    (x, y)
}

/// Where to move the window again after the first move, or None when its
/// size stayed the same. On a monitor with another scale Windows resizes the
/// window after the move, so the spot worked out for the old size is wrong.
fn second_move(
    before: (i32, i32),
    after: Option<(i32, i32)>,
    place: impl Fn((i32, i32)) -> (i32, i32),
) -> Option<(i32, i32)> {
    after.filter(|size| *size != before).map(place)
}

/// The window's top-left corner on the screen.
pub fn top_left(hwnd: HWND) -> Option<(i32, i32)> {
    rect(hwnd).map(|[left, top, _, _]| (left, top))
}

/// The window's box on the screen: left, top, right, bottom.
pub fn rect(hwnd: HWND) -> Option<[i32; 4]> {
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    if hwnd.is_null() || unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some([rect.left, rect.top, rect.right, rect.bottom])
}

/// Where the mouse is, in physical pixels.
pub fn cursor() -> Option<(i32, i32)> {
    let mut point = POINT { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y))
}

/// "Open on the main monitor": windows open there, not under the mouse.
static ON_MAIN: AtomicBool = AtomicBool::new(false);
/// Windows' main monitor always begins here.
const MAIN: (i32, i32) = (0, 0);

/// From the setting, at the start and at each change.
pub fn open_on_main(on: bool) {
    ON_MAIN.store(on, Ordering::Relaxed);
}

/// Puts a new window that has no place of its own on the main monitor, when
/// windows open there; else it stays where Windows put it.
pub fn to_main_if_asked(hwnd: HWND) {
    if ON_MAIN.load(Ordering::Relaxed) {
        centre_where_windows_open(hwnd);
    }
}

/// A point on the monitor WinCraft's windows open on.
pub fn opening_point() -> (i32, i32) {
    point_for(ON_MAIN.load(Ordering::Relaxed), cursor())
}

fn point_for(on_main: bool, mouse: Option<(i32, i32)>) -> (i32, i32) {
    mouse.filter(|_| !on_main).unwrap_or(MAIN)
}

/// Whether a window may open again at `at`, where the user left it.
pub fn may_open_at(at: (i32, i32)) -> bool {
    if !ON_MAIN.load(Ordering::Relaxed) {
        return true;
    }
    let area = |(x, y)| work_area_at(POINT { x, y });
    area(at) == area(MAIN)
}

/// Puts the window near the top of the monitor windows open on
/// (`near_top`).
pub fn near_top_where_windows_open(hwnd: HWND) {
    let (x, y) = opening_point();
    if let (Some(work), Some(size)) = (work_area_at(POINT { x, y }), size_of(hwnd)) {
        move_and_settle(hwnd, size, |size| near_top(work, size));
    }
}

/// Puts the window in the middle of the monitor windows open on.
pub fn centre_where_windows_open(hwnd: HWND) {
    let (x, y) = opening_point();
    if let (Some(work), Some(size)) = (work_area_at(POINT { x, y }), size_of(hwnd)) {
        move_and_settle(hwnd, size, |size| centred(work, size));
    }
}

/// Puts the window's top-left corner at `at`, kept inside the monitor
/// nearest to that point.
pub fn place_at(hwnd: HWND, at: (i32, i32)) {
    let point = POINT { x: at.0, y: at.1 };
    if let (Some(work), Some(size)) = (work_area_at(point), size_of(hwnd)) {
        move_and_settle(hwnd, size, |size| kept_inside(work, size, at));
    }
}

fn move_and_settle(hwnd: HWND, size: (i32, i32), place: impl Fn((i32, i32)) -> (i32, i32)) {
    move_to(hwnd, place(size));
    if let Some(at) = second_move(size, size_of(hwnd), &place) {
        move_to(hwnd, at);
    }
}

fn size_of(hwnd: HWND) -> Option<(i32, i32)> {
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    if hwnd.is_null() || unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some((rect.right - rect.left, rect.bottom - rect.top))
}

/// The work area (the monitor without the taskbar) of the monitor nearest
/// to `point`, in physical pixels.
pub fn work_area_at(point: POINT) -> Option<Area> {
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    let work = info.rcWork;
    Some((work.left, work.top, work.right, work.bottom))
}

fn move_to(hwnd: HWND, at: (i32, i32)) {
    unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            at.0,
            at.1,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Area = (0, 0, 1920, 1040);

    #[test]
    fn windows_open_under_the_mouse_or_on_the_main_monitor() {
        assert_eq!(point_for(false, Some((-900, 40))), (-900, 40));
        assert_eq!(point_for(true, Some((-900, 40))), MAIN);
        // Windows does not say where the mouse is on a locked screen.
        assert_eq!(point_for(false, None), MAIN);
    }

    #[test]
    fn a_window_goes_in_the_middle_of_the_work_area() {
        assert_eq!(centred(WORK, (1000, 600)), (460, 220));
        assert_eq!(centred((1920, 0, 3840, 1040), (1000, 600)), (2380, 220));
    }

    #[test]
    fn near_top_is_a_twentieth_down_or_in_the_middle_when_tall() {
        assert_eq!(near_top(WORK, (1000, 300)), (460, 52));
        // 90 % of the height leaves 52 px under and over it.
        assert_eq!(near_top(WORK, (1000, 936)), (460, 52));
        assert_eq!(near_top(WORK, (1000, 1000)), (460, 20));
        assert_eq!(near_top((0, 40, 1920, 1080), (2500, 1200)), (0, 40));
    }

    #[test]
    fn a_window_bigger_than_the_monitor_starts_at_its_top_left() {
        assert_eq!(centred(WORK, (2500, 1200)), (0, 0));
    }

    #[test]
    fn a_spot_inside_the_monitor_stays_where_it_is() {
        assert_eq!(kept_inside(WORK, (800, 500), (100, 200)), (100, 200));
    }

    #[test]
    fn a_spot_past_an_edge_is_pulled_back_inside() {
        assert_eq!(kept_inside(WORK, (800, 500), (1500, 900)), (1120, 540));
        assert_eq!(kept_inside(WORK, (800, 500), (-300, -50)), (0, 0));
    }

    #[test]
    fn a_window_resized_by_the_move_is_centred_again_with_its_new_size() {
        let place = |size| centred(WORK, size);
        assert_eq!(second_move((1000, 600), Some((1000, 600)), place), None);
        assert_eq!(second_move((1000, 600), None, place), None);
        assert_eq!(
            second_move((1000, 600), Some((1500, 900)), place),
            Some((210, 70)),
            "a 150% monitor made it bigger"
        );
    }
}
