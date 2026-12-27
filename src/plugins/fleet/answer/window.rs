//! The answer card on screen: a layered window above the taskbar, like
//! the shared notice card, that also tells where the mouse is and, while
//! the user gave it the keyboard (the hotkey, or a click on "Other"), the
//! keys typed. Clicks never take the keyboard by themselves.

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_CONTROL, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetForegroundWindow, GetWindowLongPtrW, PostMessageW, SetWindowLongPtrW,
    GWLP_USERDATA, MA_NOACTIVATE, WM_CHAR, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_SETFOCUS,
};

use super::card::{render, Look, Parts, View};
use crate::core::canvas::Canvas;
use crate::core::layered::Layered;
use crate::core::notice::card::{edges, place};
use crate::core::notice::listen::{KEY_AGAIN, KEY_CTRL, KEY_SHIFT};
use crate::core::notice::{
    corner, WM_APP_NOTICE_CHAR, WM_APP_NOTICE_CLICK, WM_APP_NOTICE_FOCUS, WM_APP_NOTICE_HOVER,
    WM_APP_NOTICE_KEY, WM_APP_NOTICE_MOVE, WM_APP_NOTICE_WHEEL,
};
use crate::core::theme;
use crate::ui::taskbar_badges;

/// The most of the work area's height the card takes; past it, its
/// middle part scrolls.
const MOST_OF_WORK: f32 = 0.7;

/// The answer card on screen; dropping it takes it away.
pub struct AnswerWindow {
    window: Layered,
    parts: Parts,
    scale: f32,
    work: [i32; 4],
    look: Look,
    /// How far it stands above the corner, over the notices that were there
    /// first. It keeps this place: a card does not move under the mouse.
    lift: i32,
    others: Vec<RECT>,
}

impl AnswerWindow {
    /// The card for `view` above the taskbar of the main monitor. What
    /// the mouse and the keys do is posted to `target`. `look` is the width
    /// and text size the user set; the width is cut to the work area.
    pub fn show(view: &View, look: Look, class_name: &str, target: HWND) -> Option<Self> {
        let monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        let (work, scale) = taskbar_badges::work_area(monitor)?;
        let window = Layered::create_with(class_name, answer_proc)
            .map_err(|reason| log::warn!("the Fleet answer card could not be made: {reason}"))
            .ok()?;
        unsafe { SetWindowLongPtrW(window.hwnd(), GWLP_USERDATA, target as isize) };
        let mut card = Self {
            window,
            parts: Parts::default(),
            scale,
            work,
            look: look.within(work[2] - work[0], scale),
            lift: 0,
            others: corner::others(),
        };
        if !card.redraw(view) {
            return None;
        }
        corner::mark(card.window.hwnd());
        card.window.show();
        Some(card)
    }

    /// Draws the card again, for the countdown, a pick or the mouse.
    pub fn redraw(&mut self, view: &View) -> bool {
        let most = (self.work[3] - self.work[1]) as f32 * MOST_OF_WORK;
        let (canvas, parts): (Canvas, Parts) = render(
            view,
            self.scale,
            self.look,
            &theme::current_tokens(),
            Some(most),
        );
        self.parts = parts;
        let scale = self.look.drawn_at(self.scale);
        let size = (canvas.width, canvas.height);
        let mut at = place(self.work, size, scale);
        if !self.others.is_empty() {
            let others = std::mem::take(&mut self.others);
            let free = corner::place(self.work, size, edges(scale), &others, None);
            self.lift = at.y - free.y;
        }
        at.y = (at.y - self.lift).max(self.work[1]);
        self.window.present(&canvas.into_image(), at)
    }

    pub fn parts(&self) -> &Parts {
        &self.parts
    }

    pub fn hwnd(&self) -> HWND {
        self.window.hwnd()
    }

    /// Whether the card has the keyboard now.
    pub fn has_keyboard(&self) -> bool {
        let front = unsafe { GetForegroundWindow() };
        front == self.window.hwnd()
    }
}

impl Drop for AnswerWindow {
    fn drop(&mut self) {
        corner::unmark(self.window.hwnd());
        self.window.destroy();
    }
}

/// Posts what the mouse and the keys do to the window kept in the window's
/// own data. A click never takes the keyboard. The list of the switcher
/// (`switcher`) hears its mouse with it too.
pub(in crate::plugins::fleet) unsafe extern "system" fn answer_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let target = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as HWND;
    let post = |message: u32, wparam: WPARAM, lparam: LPARAM| unsafe {
        PostMessageW(target, message, wparam, lparam);
    };
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            unsafe { TrackMouseEvent(&mut track) };
            post(WM_APP_NOTICE_HOVER, 1, 0);
            post(WM_APP_NOTICE_MOVE, 0, lparam);
            0
        }
        WM_MOUSELEAVE => {
            post(WM_APP_NOTICE_HOVER, 0, 0);
            0
        }
        WM_LBUTTONUP => {
            post(WM_APP_NOTICE_CLICK, 0, lparam);
            0
        }
        WM_KEYDOWN => {
            let down = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
            let mut with = 0;
            if down(VK_SHIFT) {
                with |= KEY_SHIFT;
            }
            if down(VK_CONTROL) {
                with |= KEY_CTRL;
            }
            // Bit 30: the key was down before this message.
            if lparam & (1 << 30) != 0 {
                with |= KEY_AGAIN;
            }
            post(WM_APP_NOTICE_KEY, wparam, with);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = i32::from((wparam >> 16) as u16 as i16);
            post(WM_APP_NOTICE_WHEEL, delta as u32 as usize, 0);
            0
        }
        WM_CHAR => {
            post(WM_APP_NOTICE_CHAR, wparam, 0);
            0
        }
        WM_SETFOCUS => {
            post(WM_APP_NOTICE_FOCUS, 1, 0);
            0
        }
        WM_KILLFOCUS => {
            post(WM_APP_NOTICE_FOCUS, 0, 0);
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
