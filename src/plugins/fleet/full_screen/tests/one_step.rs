//! A real window on a desktop of its own, which nobody sees: how often it
//! moves on its way back from full screen to maximized.

use std::cell::RefCell;

use windows_sys::Win32::Foundation::{GENERIC_ALL, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, CreateDesktopW, SetThreadDesktop,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, ShowWindow, SWP_NOMOVE,
    SWP_NOSIZE, SW_MAXIMIZE, SW_RESTORE, SW_SHOWNOACTIVATE, WINDOWPOS, WM_WINDOWPOSCHANGED,
    WNDCLASSW, WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW,
};

use super::*;
use crate::core::{off_taskbar, wide};

thread_local! {
    static MOVES: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn note(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_WINDOWPOSCHANGED {
        let to = unsafe { &*(l as *const WINDOWPOS) };
        if to.flags & (SWP_NOMOVE | SWP_NOSIZE) != SWP_NOMOVE | SWP_NOSIZE {
            let rect = [to.x, to.y, to.x + to.cx, to.y + to.cy];
            MOVES.with_borrow_mut(|moves| moves.push(rect));
        }
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}

fn window() -> HWND {
    let class = wide("FleetOneStepTest");
    let mut info: WNDCLASSW = unsafe { std::mem::zeroed() };
    info.lpfnWndProc = Some(note);
    info.lpszClassName = class.as_ptr();
    let none = std::ptr::null_mut();
    unsafe {
        RegisterClassW(&info);
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            120,
            90,
            720,
            500,
            none,
            none,
            none,
            std::ptr::null(),
        )
    }
}

/// `check` on a thread whose windows nobody sees.
fn unseen(check: fn()) {
    let run = move || {
        let name = wide("fleet-one-step-test");
        let none = std::ptr::null();
        let desktop = unsafe {
            CreateDesktopW(
                name.as_ptr(),
                none,
                std::ptr::null(),
                0,
                GENERIC_ALL,
                std::ptr::null(),
            )
        };
        assert!(!desktop.is_null(), "a desktop");
        assert!(unsafe { SetThreadDesktop(desktop) } != 0);
        check();
        unsafe { CloseDesktop(desktop) };
    };
    std::thread::spawn(run).join().expect("the check");
}

#[test]
fn back_to_maximized_is_one_step_and_the_own_size_is_kept() {
    unseen(|| {
        let window = window();
        off_taskbar::keep(window as isize, true);
        unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
        let own = window_place::rect(window).expect("its size");
        let back = place::read(window as isize).expect("its place");
        unsafe { ShowWindow(window, SW_MAXIMIZE) };
        let whole = window_place::rect(window).expect("maximized");
        let screens = monitors::screens();
        let at = monitors::screen_of(window, &screens).expect("a monitor");
        maximize::forget(window as isize);
        put(window as isize, cover(at, &screens), None, SWP_FRAMECHANGED);
        MOVES.with_borrow_mut(Vec::clear);

        let full = Full {
            back,
            maximized: true,
            raised: false,
        };
        back_to(window as isize, full);
        assert_eq!(MOVES.with_borrow(Vec::clone), [whole], "one step");
        assert!(maximize::is(window as isize));
        unsafe { ShowWindow(window, SW_RESTORE) };
        assert_eq!(window_place::rect(window), Some(own));
        unsafe { DestroyWindow(window) };
    });
}
