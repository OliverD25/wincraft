//! A hidden window that hears a notice's mouse for a plugin. A notice
//! posts `WM_APP_NOTICE_HOVER` and `WM_APP_NOTICE_CLICK` to a window; the
//! host's window does not pass those on, so a plugin keeps one of these.
//! It only queues what it heard and wakes the plugin with
//! `host::post_to_plugins(post_id)`, so the work runs on the host's turn.
//! Each listener has its own queue, so plugins never take each other's
//! clicks.

use std::cell::RefCell;
use std::collections::HashMap;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_CONTROL, MOD_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, RegisterClassW,
    SetWindowLongPtrW, GWLP_USERDATA, HWND_MESSAGE, WM_HOTKEY, WNDCLASSW,
};

use super::{
    WM_APP_NOTICE_CHAR, WM_APP_NOTICE_CLICK, WM_APP_NOTICE_FOCUS, WM_APP_NOTICE_HOVER,
    WM_APP_NOTICE_KEY, WM_APP_NOTICE_MOVE, WM_APP_NOTICE_WHEEL,
};
use crate::core::{host, wide};

/// What goes with a key: the bits of `WM_APP_NOTICE_KEY`'s `lparam`.
pub const KEY_SHIFT: isize = 1;
pub const KEY_CTRL: isize = 2;
/// The key is held down: Windows says it again.
pub const KEY_AGAIN: isize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyState {
    pub shift: bool,
    pub ctrl: bool,
    pub again: bool,
}

impl KeyState {
    fn of(bits: isize) -> Self {
        Self {
            shift: bits & KEY_SHIFT != 0,
            ctrl: bits & KEY_CTRL != 0,
            again: bits & KEY_AGAIN != 0,
        }
    }
}

/// What a notice heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The mouse came onto the notice (true) or left it.
    Hover(bool),
    /// A click, at this point of the notice's own pixels.
    Click(i32, i32),
    /// The mouse moved to this point (a card that tracks it).
    Move(i32, i32),
    /// A key went down on a card with the keyboard.
    Key(u32, KeyState),
    /// A character typed on a card with the keyboard.
    Char(char),
    /// The card got (true) or lost the keyboard.
    Focus(bool),
    /// The mouse wheel turned over the card: positive away from the user.
    Wheel(i32),
}

thread_local! {
    /// What each listener heard, by its post id.
    static HEARD: RefCell<HashMap<usize, Vec<Heard>>> = RefCell::new(HashMap::new());
}

/// Turns a notice's message into what it means.
pub fn heard(msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<Heard> {
    match msg {
        WM_APP_NOTICE_HOVER => Some(Heard::Hover(wparam != 0)),
        WM_APP_NOTICE_CLICK => {
            let point = super::click_point(lparam);
            Some(Heard::Click(point.x, point.y))
        }
        WM_APP_NOTICE_MOVE => {
            let point = super::click_point(lparam);
            Some(Heard::Move(point.x, point.y))
        }
        WM_APP_NOTICE_KEY => Some(Heard::Key(wparam as u32, KeyState::of(lparam))),
        // A plugin can give this window hotkeys of its own for a moment.
        WM_HOTKEY => {
            let (held, key) = (lparam as u32 & 0xFFFF, lparam as u32 >> 16);
            let with = KeyState {
                shift: held & MOD_SHIFT != 0,
                ctrl: held & MOD_CONTROL != 0,
                again: false,
            };
            Some(Heard::Key(key, with))
        }
        WM_APP_NOTICE_CHAR => char::from_u32(wparam as u32).map(Heard::Char),
        WM_APP_NOTICE_FOCUS => Some(Heard::Focus(wparam != 0)),
        WM_APP_NOTICE_WHEEL => Some(Heard::Wheel(wparam as i32)),
        _ => None,
    }
}

/// Queues `what` for the listener with this post id.
fn queue(post_id: usize, what: Heard) {
    HEARD.with(|heard| heard.borrow_mut().entry(post_id).or_default().push(what));
}

/// A plugin's listener; dropping it destroys the window.
pub struct Listener {
    hwnd: HWND,
    post_id: usize,
}

impl Listener {
    /// A listener whose window class is `class_name` (the plugin's own);
    /// what it hears wakes the plugin with `post_id`.
    pub fn new(class_name: &str, post_id: usize) -> Result<Self, String> {
        let hinstance = unsafe { GetModuleHandleW(std::ptr::null()) };
        let name = wide(class_name);
        let mut class: WNDCLASSW = unsafe { std::mem::zeroed() };
        class.lpfnWndProc = Some(listen_proc);
        class.hInstance = hinstance;
        class.lpszClassName = name.as_ptr();
        // Fails harmlessly with "class already exists" after a restart.
        unsafe { RegisterClassW(&class) };
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return Err("could not create its window".to_string());
        }
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, post_id as isize) };
        Ok(Self { hwnd, post_id })
    }

    /// The window a notice reports the mouse to.
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// What was heard since the last call, oldest first.
    pub fn take(&self) -> Vec<Heard> {
        take(self.post_id)
    }
}

/// What the listener with this post id heard since the last call.
pub fn take(post_id: usize) -> Vec<Heard> {
    HEARD.with(|heard| heard.borrow_mut().remove(&post_id).unwrap_or_default())
}

impl Drop for Listener {
    fn drop(&mut self) {
        take(self.post_id);
        unsafe { DestroyWindow(self.hwnd) };
    }
}

unsafe extern "system" fn listen_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match heard(msg, wparam, lparam) {
        Some(what) => {
            let post_id = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as usize;
            queue(post_id, what);
            host::post_to_plugins(post_id);
            0
        }
        None => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_messages_turn_into_what_was_heard_and_queues_stay_apart() {
        assert_eq!(heard(WM_APP_NOTICE_HOVER, 1, 0), Some(Heard::Hover(true)));
        assert_eq!(heard(WM_APP_NOTICE_HOVER, 0, 0), Some(Heard::Hover(false)));
        assert_eq!(
            heard(WM_APP_NOTICE_CLICK, 0, (40 << 16) | 25),
            Some(Heard::Click(25, 40))
        );
        assert_eq!(heard(0x0200, 0, 0), None);
        assert_eq!(
            heard(WM_APP_NOTICE_MOVE, 0, (7 << 16) | 3),
            Some(Heard::Move(3, 7))
        );
        assert_eq!(
            heard(WM_APP_NOTICE_KEY, 0x0D, 1),
            Some(Heard::Key(
                0x0D,
                KeyState {
                    shift: true,
                    ..KeyState::default()
                }
            ))
        );
        assert_eq!(
            heard(WM_APP_NOTICE_CHAR, 'é' as usize, 0),
            Some(Heard::Char('é'))
        );
        assert_eq!(heard(WM_APP_NOTICE_FOCUS, 0, 0), Some(Heard::Focus(false)));
        assert_eq!(
            heard(WM_HOTKEY, 1, (0x26 << 16) | MOD_SHIFT as isize | 1),
            Some(Heard::Key(
                0x26,
                KeyState {
                    shift: true,
                    ..KeyState::default()
                }
            ))
        );
        queue(7, Heard::Hover(true));
        queue(8, Heard::Click(1, 2));
        queue(7, Heard::Click(3, 4));
        assert_eq!(take(7), vec![Heard::Hover(true), Heard::Click(3, 4)]);
        assert_eq!(take(7), vec![]);
        assert_eq!(take(8), vec![Heard::Click(1, 2)]);
    }
}
