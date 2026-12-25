use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, UnhookWindowsHookEx, WS_EX_ACCEPTFILES, WS_OVERLAPPEDWINDOW,
    WS_POPUP,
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
