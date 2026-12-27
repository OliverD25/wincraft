//! Keeps a window out of the taskbar and Alt+Tab from before it is shown.
//!
//! winit writes its own window style, with `WS_EX_APPWINDOW`, whenever one of
//! its flags changes, also when the window shows. A style put right after that
//! is too late: the button came for a moment and moved all others. So the
//! window itself refuses that part of the style (`WM_STYLECHANGING`).
//!
//! Windows lets a window with no taskbar button cover the taskbar when it is
//! maximized. One that is kept off here ends beside it, as any other.
//!
//! A test instance does this to every window it makes: it runs beside the
//! user's own apps, and nothing of it may move their taskbar (Principle 1).

use windows_sys::core::{w, PCWSTR};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Shell::{
    DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetPropW, GetWindowLongPtrW, RemovePropW, SetPropW, SetWindowLongPtrW,
    SetWindowsHookExW, CBT_CREATEWNDW, CREATESTRUCTW, GWL_EXSTYLE, HCBT_CREATEWND, MINMAXINFO,
    STYLESTRUCT, WH_CBT, WM_CREATE, WM_GETMINMAXINFO, WM_NCDESTROY, WM_STYLECHANGING, WS_CHILD,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

use crate::core::app::Name;
use crate::core::instance;
use crate::core::monitors::{self, Rect};

const SUBCLASS_ID: usize = 0x5743_5442;

/// On a window that would have a button without this module.
const MARK: PCWSTR = w!("WinCraft.OffTaskbar");

/// Set for a test instance that is about the taskbar button itself.
static ENV: Name = Name::new(|app| app.env("TASKBAR"));

/// Whether no window of this process may have a taskbar button.
pub fn quiet() -> bool {
    instance::is_test() && std::env::var_os(&*ENV).is_none()
}

/// A tool window has no taskbar button and no Alt+Tab entry, and
/// `WS_EX_APPWINDOW` would put both back.
pub fn without_button(style: u32) -> u32 {
    (style | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW
}

/// Whether Windows gives a window made like this a taskbar button.
fn gets_button(style: u32, ex_style: u32, owned: bool) -> bool {
    style & WS_CHILD == 0
        && ex_style & WS_EX_TOOLWINDOW == 0
        && (ex_style & WS_EX_APPWINDOW != 0 || !owned)
}

/// Keeps the window off the taskbar from now on, or lets go of it. It takes
/// no button away: a window that has one must be hidden and shown again.
/// Call it on the thread that owns the window.
pub fn keep(hwnd: isize, off: bool) {
    let handle = hwnd as HWND;
    if off {
        guard(handle);
        let style = unsafe { GetWindowLongPtrW(handle, GWL_EXSTYLE) };
        if without_button(style as u32) != style as u32 {
            // The guard turns this into the right style.
            unsafe { SetWindowLongPtrW(handle, GWL_EXSTYLE, style) };
        }
    } else if guarded(handle) {
        unsafe {
            RemoveWindowSubclass(handle, Some(proc), SUBCLASS_ID);
            RemovePropW(handle, MARK);
        }
    }
}

/// Whether this window has no taskbar button only because of `keep`.
pub fn is_kept_off(window: HWND) -> bool {
    !unsafe { GetPropW(window, MARK) }.is_null()
}

fn guarded(window: HWND) -> bool {
    let mut data = 0usize;
    unsafe { GetWindowSubclass(window, Some(proc), SUBCLASS_ID, &mut data) != 0 }
}

fn guard(window: HWND) {
    if guarded(window) {
        return;
    }
    if unsafe { SetWindowSubclass(window, Some(proc), SUBCLASS_ID, 0) } == 0 {
        log::warn!("could not keep a window off the taskbar");
        return;
    }
    unsafe { SetPropW(window, MARK, 1 as _) };
}

/// The maximized size on `screen` without its taskbar. The frame of a
/// maximized window stands past the edges, on each side by as much as Windows
/// put into the place.
fn beside_taskbar(info: &mut MINMAXINFO, screen: Rect, work: Rect) {
    let ([left, top, ..], [w_left, w_top, w_right, w_bottom]) = (screen, work);
    let frame = (-info.ptMaxPosition.x, -info.ptMaxPosition.y);
    info.ptMaxPosition.x = w_left - left - frame.0;
    info.ptMaxPosition.y = w_top - top - frame.1;
    info.ptMaxSize.x = w_right - w_left + 2 * frame.0;
    info.ptMaxSize.y = w_bottom - w_top + 2 * frame.1;
    // Windows cuts the size to this one, made for the primary monitor.
    info.ptMaxTrackSize.x = info.ptMaxTrackSize.x.max(info.ptMaxSize.x);
    info.ptMaxTrackSize.y = info.ptMaxTrackSize.y.max(info.ptMaxSize.y);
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
        WM_CREATE => unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        },
        WM_STYLECHANGING if wparam as i32 == GWL_EXSTYLE && lparam != 0 => {
            let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
            let style = unsafe { &mut *(lparam as *mut STYLESTRUCT) };
            style.styleNew = without_button(style.styleNew);
            return result;
        }
        WM_GETMINMAXINFO if lparam != 0 => {
            let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
            let screens = monitors::screens();
            if let Some(at) = monitors::screen_of(hwnd, &screens) {
                beside_taskbar(
                    unsafe { &mut *(lparam as *mut MINMAXINFO) },
                    screens[at].rect,
                    screens[at].work,
                );
            }
            return result;
        }
        WM_NCDESTROY => unsafe {
            RemovePropW(hwnd, MARK);
            RemoveWindowSubclass(hwnd, Some(proc), SUBCLASS_ID);
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// In a test instance every window this thread makes from now on stays off
/// the taskbar.
pub fn quiet_thread() {
    if !quiet() {
        return;
    }
    let thread = unsafe { GetCurrentThreadId() };
    let hook = unsafe { SetWindowsHookExW(WH_CBT, Some(on_new), std::ptr::null_mut(), thread) };
    if hook.is_null() {
        log::warn!("the windows of this test copy can come to the taskbar");
    }
}

unsafe extern "system" fn on_new(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_CREATEWND as i32 && lparam != 0 {
        let made = unsafe { (*(lparam as *const CBT_CREATEWNDW)).lpcs };
        let made: Option<&CREATESTRUCTW> = unsafe { made.as_ref() };
        if made.is_some_and(|made| {
            gets_button(
                made.style as u32,
                made.dwExStyle,
                !made.hwndParent.is_null(),
            )
        }) {
            guard(wparam as HWND);
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

#[cfg(test)]
mod tests;
