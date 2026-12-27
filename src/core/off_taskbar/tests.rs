use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, SendMessageW, UnhookWindowsHookEx, WS_EX_ACCEPTFILES,
    WS_OVERLAPPEDWINDOW, WS_POPUP,
};

use super::*;

/// A hidden window as winit makes one.
fn window(ex_style: u32) -> HWND {
    let class = w!("STATIC");
    let none = std::ptr::null_mut();
    let window = unsafe {
        CreateWindowExW(
            ex_style,
            class,
            w!("a test"),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            none,
            none,
            none,
            std::ptr::null(),
        )
    };
    assert!(!window.is_null());
    window
}

fn ex_style(window: HWND) -> u32 {
    unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 }
}

fn write(window: HWND, style: u32) {
    unsafe { SetWindowLongPtrW(window, GWL_EXSTYLE, style as isize) };
}

const BUTTON: u32 = WS_EX_APPWINDOW | WS_EX_TOOLWINDOW;

#[test]
fn a_window_that_is_kept_off_refuses_a_button_until_it_is_let_go() {
    let window = window(WS_EX_APPWINDOW);
    assert!(!is_kept_off(window));
    keep(window as isize, true);
    assert_eq!(ex_style(window) & BUTTON, WS_EX_TOOLWINDOW);
    assert!(is_kept_off(window));
    // winit writes its own style, for example when the window shows.
    write(window, WS_EX_APPWINDOW | WS_EX_ACCEPTFILES);
    assert_eq!(ex_style(window) & BUTTON, WS_EX_TOOLWINDOW);
    assert_ne!(ex_style(window) & WS_EX_ACCEPTFILES, 0, "the rest is kept");
    keep(window as isize, false);
    assert!(!is_kept_off(window));
    write(window, WS_EX_APPWINDOW);
    assert_eq!(ex_style(window) & BUTTON, WS_EX_APPWINDOW);
    unsafe { DestroyWindow(window) };
}

/// The size of a maximized window, as Windows asks the window for it.
fn maximized(window: HWND) -> MINMAXINFO {
    let mut info: MINMAXINFO = unsafe { std::mem::zeroed() };
    let frame = -8;
    (info.ptMaxPosition.x, info.ptMaxPosition.y) = (frame, frame);
    (info.ptMaxSize.x, info.ptMaxSize.y) = (9000, 9000);
    let at = &mut info as *mut MINMAXINFO as LPARAM;
    unsafe { SendMessageW(window, WM_GETMINMAXINFO, 0, at) };
    info
}

#[test]
fn a_maximized_window_that_is_kept_off_leaves_the_taskbar_free() {
    let window = window(WS_EX_APPWINDOW);
    assert_eq!(maximized(window).ptMaxSize.y, 9000, "Windows' own answer");
    keep(window as isize, true);
    let screens = monitors::screens();
    let at = monitors::screen_of(window, &screens).expect("a monitor");
    let [left, top, right, bottom] = screens[at].work;
    let size = maximized(window).ptMaxSize;
    assert_eq!((size.x, size.y), (right - left + 16, bottom - top + 16));
    unsafe { DestroyWindow(window) };
}

#[test]
fn it_ends_beside_a_taskbar_on_any_edge_and_monitor() {
    let ask = |rect, work| {
        let mut info: MINMAXINFO = unsafe { std::mem::zeroed() };
        (info.ptMaxPosition.x, info.ptMaxPosition.y) = (-12, -12);
        (info.ptMaxTrackSize.x, info.ptMaxTrackSize.y) = (2000, 2000);
        beside_taskbar(&mut info, rect, work);
        let (place, size, most) = (info.ptMaxPosition, info.ptMaxSize, info.ptMaxTrackSize);
        assert!(most.x >= size.x && most.y >= size.y);
        [place.x, place.y, size.x, size.y]
    };
    let upright = [3840, 0, 6400, 2880];
    assert_eq!(ask(upright, [3840, 0, 6400, 2796]), [-12, -12, 2584, 2820]);
    assert_eq!(ask(upright, [3840, 84, 6400, 2880]), [-12, 72, 2584, 2820]);
    assert_eq!(ask(upright, [3924, 0, 6400, 2880]), [72, -12, 2500, 2904]);
    assert_eq!(ask(upright, upright), [-12, -12, 2584, 2904], "none there");
}

/// The hook of a test instance, on this test's own thread.
#[test]
fn a_new_window_has_no_button_from_its_first_moment() {
    let thread = unsafe { GetCurrentThreadId() };
    let hook = unsafe { SetWindowsHookExW(WH_CBT, Some(on_new), std::ptr::null_mut(), thread) };
    assert!(!hook.is_null());
    let app = window(WS_EX_APPWINDOW);
    let plain = window(0);
    let panel = window(WS_EX_TOOLWINDOW);
    unsafe { UnhookWindowsHookEx(hook) };
    for kept in [app, plain] {
        assert_eq!(ex_style(kept) & BUTTON, WS_EX_TOOLWINDOW);
        assert!(is_kept_off(kept));
    }
    assert!(!is_kept_off(panel), "it never had one");
    for window in [app, plain, panel] {
        unsafe { DestroyWindow(window) };
    }
}

#[test]
fn only_a_window_that_would_get_a_button_is_guarded() {
    assert!(gets_button(WS_POPUP, 0, false));
    assert!(gets_button(WS_POPUP, WS_EX_APPWINDOW, true));
    assert!(!gets_button(WS_POPUP, 0, true), "owned, as input helpers");
    assert!(!gets_button(WS_POPUP, WS_EX_TOOLWINDOW, false));
    assert!(!gets_button(WS_CHILD, WS_EX_APPWINDOW, false));
}

#[test]
fn an_app_that_is_no_test_copy_keeps_its_buttons() {
    assert!(!quiet());
}
