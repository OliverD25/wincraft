//! WindowDeck in place of Windows' taskbar hover preview, for apps with
//! two or more windows. Off by default.
//!
//! How the mouse is watched, cheaply:
//! - While the mouse is away from the taskbar, a 100 ms timer reads the
//!   cursor and compares it with the taskbars' rectangles. Nothing else.
//! - On a taskbar, the timer runs every 15 ms. Once the mouse has been still
//!   for 60 ms, UI Automation is asked, on a thread of its own, which button
//!   it is on; moving along the taskbar asks nothing.
//! - Also only on a taskbar, two WinEvent hooks tell the moment Explorer
//!   shows its popup, so it can be hidden before it is drawn. They are
//!   removed when the mouse leaves.
//!
//! Hiding is a plain `ShowWindowAsync(SW_HIDE)` of Explorer's popup, never a
//! move, so the popup comes back on the next hover if WinCraft stops. The
//! key rules in `keys::decide` keep Win+number and Alt+Tab untouched.
//! While the mouse is on a taskbar, a popup the strip has hidden is also
//! kept see-through (`see_through`), so a show that comes before the hide
//! is never seen; it is visible again the moment the mouse leaves.
//!
//! When the mouse moves on from a button the strip holds, Windows shows the
//! next button's popup at once, before the lookup can say which button it
//! is; `carry` keeps it hidden until the answer comes.
//!
//! While the open strip is under the mouse and does not have the keyboard,
//! its keys follow the mouse into it (`super::hover_keys`).

mod carry;
mod machine;
mod see_through;

use std::cell::{Cell, RefCell};
use std::sync::mpsc::TryRecvError;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetCursorPos, GetForegroundWindow, GetWindowRect, KillTimer,
    SetTimer,
};

use super::hover_keys::HoverKeys;
use crate::core::taskbar_popup as popup;
use crate::core::{taskbar, ui_bridge, wide};
use machine::{contains, Answer, Button, Gate, Look, Machine, Point, Rect};
pub use machine::{delay_ms, Command, DEFAULT_DELAY_MS, OLD_DEFAULT_DELAY_SECONDS};

/// The host window is shared; "WD" and 2 keep it clear of every other
/// plugin's timers.
pub const TIMER_ID: usize = 0x5744_0002;
const IDLE_MS: u32 = 100;
const FAST_MS: u32 = 15;
/// How often the taskbars' rectangles are read again, for a taskbar that
/// moved, appeared on a new monitor or hides itself.
const TASKBARS_MS: u64 = 2000;

thread_local! {
    /// When Windows' popup may be hidden now. The WinEvent callback runs on
    /// the host thread, possibly while a plugin call is on the stack, so it
    /// reads only this copy and never the plugin.
    static GATE: RefCell<Option<Gate>> = const { RefCell::new(None) };
    static HIDDEN: Cell<u32> = const { Cell::new(0) };
    /// Popups hidden while the carry ran, to show again if its answer
    /// leaves them to Windows.
    static CARRY_HIDDEN: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

#[derive(Default)]
pub struct HoverPreview {
    machine: Machine,
    hwnd: Option<HWND>,
    timer_ms: Option<u32>,
    hooks: Vec<HWINEVENTHOOK>,
    lookup: Option<(Point, taskbar::Lookup)>,
    answer: Option<Answer>,
    taskbars: Vec<Rect>,
    taskbars_at: Option<u64>,
    /// False in a test instance without `--allow-hide-popup`: Windows'
    /// popup is then never hidden.
    pub may_hide: bool,
    /// The hover the test instance's refusal was last logged for.
    refusal_noted: bool,
    keys: HoverKeys,
}

impl HoverPreview {
    pub fn is_on(&self) -> bool {
        self.machine.on
    }

    /// False in a read-only test instance: the strip's keys never follow
    /// the mouse there, which is only logged.
    pub fn set_may_route_keys(&mut self, may: bool) {
        self.keys.may_route = may;
    }

    /// Applies the switch and the delay. Off stops every timer and hook and
    /// closes an open strip at once.
    pub fn set(&mut self, hwnd: Option<HWND>, on: bool, delay: u64) -> Vec<Command> {
        self.machine.delay_ms = delay;
        if hwnd.is_some() {
            self.hwnd = hwnd;
        }
        let mut out = Vec::new();
        if on != self.machine.on {
            out = self.machine.switch(on);
            log::info!(
                "taskbar hover strip {}",
                if on {
                    "on: apps with 2 or more windows show the Arrange strip"
                } else {
                    "off: Windows' own preview is left alone"
                }
            );
            if on && self.may_hide {
                see_through::repair();
            }
            if on && !self.may_hide {
                log::info!(
                    "read-only test instance: the hover strip opens, but Windows' taskbar preview \
                     is never hidden (start with --allow-hide-popup to allow it)"
                );
            }
        }
        if on {
            if self.timer_ms.is_none() {
                self.set_timer(IDLE_MS);
            }
        } else {
            self.stop_watching();
        }
        out
    }

    /// At plugin start: puts back a popup that a WinCraft that crashed left
    /// see-through. A test instance that may not hide touches nothing.
    pub fn repair(&self) {
        if self.may_hide {
            see_through::repair();
        }
    }

    /// For teardown: off, and nothing left behind.
    pub fn stop(&mut self) -> Vec<Command> {
        let out = self.machine.switch(false);
        self.stop_watching();
        out
    }

    /// One look at the mouse and keys. `windows_of` counts the windows of an
    /// app that the taskbar button at the given rectangle shows, from its
    /// taskbar app ID.
    pub fn tick(&mut self, windows_of: &dyn Fn(&str, Rect) -> usize) -> Vec<Command> {
        if !self.machine.on {
            return Vec::new();
        }
        let now = unsafe { GetTickCount64() };
        if self
            .taskbars_at
            .is_none_or(|at| now.saturating_sub(at) >= TASKBARS_MS)
        {
            self.taskbars = taskbar_rects();
            self.taskbars_at = Some(now);
        }
        let cursor = cursor();
        let taskbar = self
            .taskbars
            .iter()
            .copied()
            .find(|rect| contains(*rect, cursor));
        let keys = popup::key_state();
        let strip_hwnd = ui_bridge::arrange_window();
        let strip = strip_hwnd.and_then(|hwnd| window_rect(hwnd as HWND));
        let strip_focused =
            strip_hwnd.is_some_and(|hwnd| unsafe { GetForegroundWindow() } == hwnd as HWND);
        let look = Look {
            now,
            cursor,
            on_taskbar: taskbar.is_some(),
            taskbar,
            button_changes: crate::core::host::taskbar_button_changes(),
            keys,
            strip,
            strip_focused,
            // Only an Esc that reaches WindowDeck (it has the keyboard, or
            // the keys follow the mouse into it) can be kept there.
            strip_keeps_escape: (strip_focused || strip.is_some_and(|rect| contains(rect, cursor)))
                && ui_bridge::arrange_keeps_escape(now),
            answer: self.take_answer(windows_of),
            win_number: super::win_digit::is_running(),
            win_digit_taken: super::win_digit::took_digit_this_press(),
        };
        let was_open = self
            .machine
            .is_open()
            .then(|| self.machine.app().unwrap_or_default().to_string());
        let mut out = Vec::new();
        for command in self.machine.step(&look) {
            match command {
                Command::Lookup(at) => match taskbar::lookup(at.0, at.1) {
                    Some(receiver) => self.lookup = Some((at, receiver)),
                    None => self.answer = Some(Answer { at, button: None }),
                },
                Command::Open { ref app, .. } => {
                    log::info!("hover strip opens for {app}");
                    out.push(command);
                }
                Command::Close => out.push(command),
            }
        }
        if let Some(note) = self.machine.take_click_note() {
            log::info!("{note}");
        }
        if let (Some(app), false) = (was_open, self.machine.is_open()) {
            log::info!(
                "hover strip for {app} closed; Windows' preview was hidden {} times during the hover",
                HIDDEN.with(|cell| cell.replace(0))
            );
        }

        let digits_only = on_its_button(self.machine.open_button(), &look);
        let wanted = routes_keys(self.machine.is_open(), &look) || digits_only;
        self.keys.update(wanted, digits_only, now);

        self.undo_carry();

        let gate = self.machine.gate(strip);
        if gate.is_some() && !self.may_hide && !self.refusal_noted {
            log::info!("read-only test instance: hiding Windows' taskbar preview skipped");
        }
        self.refusal_noted = gate.is_some();
        let gate = gate.filter(|_| self.may_hide);
        see_through::set(self.may_hide && self.machine.see_through(strip, cursor, keys, now));
        GATE.with(|cell| *cell.borrow_mut() = gate.clone());
        if let Some(gate) = gate {
            // In case a WinEvent came late or not at all.
            for hwnd in popup::find_popups() {
                if popup::is_shown(hwnd) && gate.allows(cursor, keys, now) {
                    hide(hwnd, gate.area.is_some());
                }
            }
        }

        if self.machine.engaged() {
            self.start_hooks();
            self.set_timer(FAST_MS);
        } else {
            self.stop_hooks();
            self.set_timer(IDLE_MS);
        }
        out
    }

    /// Once the carry is over, forgets what it hid; when it left the popup
    /// to Windows, shows again what WinCraft itself hid, so the one-window
    /// app keeps its preview (Principle 1).
    fn undo_carry(&mut self) {
        let undo = self.machine.take_undo();
        if self.machine.carrying() {
            return;
        }
        let hidden = CARRY_HIDDEN.with(|cell| std::mem::take(&mut *cell.borrow_mut()));
        if !carry::reshow(undo.is_some(), !hidden.is_empty(), self.may_hide) {
            return;
        }
        for hwnd in hidden {
            if popup::is_popup_window(hwnd) && !popup::visible_and_cloak(hwnd).0 {
                popup::show_again(hwnd);
                if undo == Some(true) {
                    log::info!(
                        "Windows' preview, hidden for a moment, is shown again for the click"
                    );
                }
            }
        }
    }

    fn take_answer(&mut self, windows_of: &dyn Fn(&str, Rect) -> usize) -> Option<Answer> {
        if let Some(answer) = self.answer.take() {
            return Some(answer);
        }
        let (at, receiver) = self.lookup.as_ref()?;
        let at = *at;
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the lookup thread ended".to_string()),
        };
        self.lookup = None;
        let button = match result {
            Ok(button) => button,
            Err(reason) => {
                log::debug!("taskbar button lookup failed: {reason}");
                None
            }
        };
        let button = button.map(|button| Button {
            windows: windows_of(&button.app, button.rect),
            app: button.app,
            rect: button.rect,
        });
        if let Some(button) = button.as_ref().filter(|button| !button.eligible()) {
            log::debug!(
                "not eligible: {}, {} windows counted",
                button.app,
                button.windows
            );
        }
        Some(Answer { at, button })
    }

    fn set_timer(&mut self, ms: u32) {
        let Some(hwnd) = self.hwnd else {
            return;
        };
        if self.timer_ms == Some(ms) {
            return;
        }
        if unsafe { SetTimer(hwnd, TIMER_ID, ms, None) } == 0 {
            log::warn!("the taskbar hover strip could not start its timer");
            self.timer_ms = None;
        } else {
            self.timer_ms = Some(ms);
        }
    }

    fn start_hooks(&mut self) {
        if !self.hooks.is_empty() || !self.may_hide {
            return;
        }
        self.hooks = popup::hook_explorer(Some(on_event));
    }

    fn stop_hooks(&mut self) {
        popup::unhook_explorer(&mut self.hooks);
    }

    fn stop_watching(&mut self) {
        self.keys.stop();
        self.stop_hooks();
        see_through::restore_all();
        GATE.with(|cell| *cell.borrow_mut() = None);
        CARRY_HIDDEN.with(|cell| cell.borrow_mut().clear());
        if let (Some(hwnd), Some(_)) = (self.hwnd, self.timer_ms.take()) {
            unsafe { KillTimer(hwnd, TIMER_ID) };
        }
        self.lookup = None;
        self.answer = None;
        self.taskbars_at = None;
    }
}

/// Whether the strip's keys follow the mouse into it: the hover strip is
/// open, the mouse is in the strip itself (not only on its taskbar button),
/// and the strip does not have the keyboard already.
fn routes_keys(open: bool, look: &Look) -> bool {
    open && !look.strip_focused && look.strip.is_some_and(|strip| contains(strip, look.cursor))
}

/// Whether the mouse rests on the open strip's own taskbar button, where
/// the digits go to the strip too, so a card can be opened before the mouse
/// moves up. The strip must not have the keyboard already.
fn on_its_button(button: Option<Rect>, look: &Look) -> bool {
    !look.strip_focused
        && look.strip.is_some()
        && look.on_taskbar
        && button.is_some_and(|rect| contains(rect, look.cursor))
}

fn hide(hwnd: HWND, carried: bool) {
    see_through::learn(hwnd);
    popup::hide(hwnd);
    HIDDEN.with(|cell| cell.set(cell.get() + 1));
    if carried {
        CARRY_HIDDEN.with(|cell| {
            let mut hidden = cell.borrow_mut();
            if !hidden.contains(&hwnd) {
                hidden.push(hwnd);
            }
        });
    }
}

/// Explorer showed or uncloaked a window. Out of context, so it arrives
/// through the host's message loop and Explorer never waits for it.
unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if GATE.with(|cell| cell.try_borrow().map_or(true, |gate| gate.is_none())) {
        return;
    }
    if !popup::is_popup_event(hwnd, id_object, id_child) {
        return;
    }
    let (cursor, keys, now) = (cursor(), popup::key_state(), unsafe { GetTickCount64() });
    let (allows, carried) = GATE.with(|cell| {
        cell.try_borrow()
            .map_or((false, false), |gate| match gate.as_ref() {
                Some(gate) => (gate.allows(cursor, keys, now), gate.area.is_some()),
                None => (false, false),
            })
    });
    if allows {
        hide(hwnd, carried);
    }
}

fn cursor() -> Point {
    let mut point = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut point) };
    (point.x, point.y)
}

fn window_rect(hwnd: HWND) -> Option<Rect> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    (unsafe { GetWindowRect(hwnd, &mut rect) } != 0).then_some([
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
    ])
}

/// The main taskbar and the one on each other monitor.
fn taskbar_rects() -> Vec<Rect> {
    let mut rects = Vec::new();
    let main = unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()) };
    rects.extend(window_rect(main).filter(|_| !main.is_null()));
    let class = wide("Shell_SecondaryTrayWnd");
    let mut after: HWND = std::ptr::null_mut();
    while rects.len() < 16 {
        after = unsafe {
            FindWindowExW(
                std::ptr::null_mut(),
                after,
                class.as_ptr(),
                std::ptr::null(),
            )
        };
        if after.is_null() {
            break;
        }
        rects.extend(window_rect(after));
    }
    rects
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    fn button(app: &str) -> taskbar::Button {
        taskbar::Button {
            app: app.to_string(),
            rect: [10, 1040, 60, 1080],
        }
    }

    fn two_windows(_app: &str, _rect: Rect) -> usize {
        2
    }

    #[test]
    fn an_answer_that_is_already_known_is_given_once() {
        let mut hover = HoverPreview {
            answer: Some(Answer {
                at: (5, 6),
                button: None,
            }),
            ..Default::default()
        };
        let answer = hover.take_answer(&two_windows).expect("an answer");
        assert_eq!(answer.at, (5, 6));
        assert!(hover.take_answer(&two_windows).is_none());
    }

    #[test]
    fn with_no_lookup_asked_for_there_is_no_answer() {
        let mut hover = HoverPreview::default();
        assert!(hover.take_answer(&two_windows).is_none());
    }

    #[test]
    fn a_lookup_still_running_gives_no_answer_yet() {
        let (_sender, receiver) = channel();
        let mut hover = HoverPreview {
            lookup: Some(((1, 2), receiver)),
            ..Default::default()
        };
        assert!(hover.take_answer(&two_windows).is_none());
        assert!(hover.lookup.is_some(), "it is waited for, not dropped");
    }

    #[test]
    fn a_found_button_is_answered_with_the_windows_of_its_app() {
        let (sender, receiver) = channel();
        sender.send(Ok(Some(button("chrome.exe")))).unwrap();
        let mut hover = HoverPreview {
            lookup: Some(((11, 1050), receiver)),
            ..Default::default()
        };
        let asked = std::cell::RefCell::new(Vec::new());
        let answer = hover
            .take_answer(&|app, rect| {
                asked.borrow_mut().push((app.to_string(), rect));
                3
            })
            .expect("an answer");
        assert_eq!(answer.at, (11, 1050));
        let found = answer.button.expect("a button");
        assert_eq!(found.app, "chrome.exe");
        assert_eq!(found.windows, 3);
        assert!(found.eligible());
        assert_eq!(
            *asked.borrow(),
            [("chrome.exe".to_string(), [10, 1040, 60, 1080])]
        );
        assert!(hover.lookup.is_none());
    }

    #[test]
    fn a_failed_or_lost_lookup_answers_that_there_is_no_button() {
        let (sender, receiver) = channel();
        sender
            .send(Err("UI Automation said no".to_string()))
            .unwrap();
        let mut hover = HoverPreview {
            lookup: Some(((1, 1), receiver)),
            ..Default::default()
        };
        assert_eq!(hover.take_answer(&two_windows).unwrap().button, None);

        let (sender, receiver) = channel::<Result<Option<taskbar::Button>, String>>();
        drop(sender);
        hover.lookup = Some(((2, 2), receiver));
        let answer = hover.take_answer(&two_windows).expect("an answer");
        assert_eq!(answer.at, (2, 2));
        assert_eq!(answer.button, None);

        let (sender, receiver) = channel();
        sender.send(Ok(None)).unwrap();
        hover.lookup = Some(((3, 3), receiver));
        assert_eq!(hover.take_answer(&two_windows).unwrap().button, None);
    }

    #[test]
    fn a_button_with_one_window_is_answered_but_not_eligible() {
        let (sender, receiver) = channel();
        sender.send(Ok(Some(button("notepad.exe")))).unwrap();
        let mut hover = HoverPreview {
            lookup: Some(((1, 1), receiver)),
            ..Default::default()
        };
        let answer = hover.take_answer(&|_, _| 1).unwrap();
        assert!(!answer.button.unwrap().eligible());
    }

    #[test]
    fn keys_follow_the_mouse_only_into_an_open_strip_without_the_keyboard() {
        let strip = [100, 700, 900, 1000];
        let look = |cursor: Point, strip: Option<Rect>, focused: bool| Look {
            cursor,
            strip,
            strip_focused: focused,
            on_taskbar: cursor.1 >= 1040,
            ..Default::default()
        };
        let inside = (400, 800);
        let on_button = (30, 1060);
        let outside = (1500, 300);
        assert!(routes_keys(true, &look(inside, Some(strip), false)));
        assert!(
            !routes_keys(true, &look(inside, Some(strip), true)),
            "clicked into"
        );
        assert!(
            !routes_keys(true, &look(on_button, Some(strip), false)),
            "only on the button"
        );
        assert!(!routes_keys(true, &look(outside, Some(strip), false)));
        assert!(
            !routes_keys(true, &look(inside, None, false)),
            "not on screen yet"
        );
        for (cursor, focused) in [
            (inside, false),
            (inside, true),
            (on_button, false),
            (outside, false),
        ] {
            assert!(
                !routes_keys(false, &look(cursor, Some(strip), focused)),
                "closed, or a Win+Alt+A strip"
            );
        }
        assert!(
            routes_keys(true, &look((100, 700), Some(strip), false)),
            "its top-left corner"
        );
        assert!(
            !routes_keys(true, &look((900, 1000), Some(strip), false)),
            "past its far edge"
        );
    }

    #[test]
    fn digits_follow_the_mouse_on_the_strips_own_taskbar_button() {
        let strip = [100, 700, 900, 1000];
        let button = [0, 1040, 60, 1080];
        let look = |cursor: Point, strip: Option<Rect>, focused: bool| Look {
            cursor,
            strip,
            strip_focused: focused,
            on_taskbar: cursor.1 >= 1040,
            ..Default::default()
        };
        let on_button = (30, 1060);
        assert!(on_its_button(
            Some(button),
            &look(on_button, Some(strip), false)
        ));
        assert!(
            !on_its_button(Some(button), &look((300, 1060), Some(strip), false)),
            "another taskbar button"
        );
        assert!(
            !on_its_button(Some(button), &look((400, 800), Some(strip), false)),
            "in the strip, where every strip key goes"
        );
        assert!(
            !on_its_button(Some(button), &look(on_button, Some(strip), true)),
            "the strip has the keyboard"
        );
        assert!(
            !on_its_button(Some(button), &look(on_button, None, false)),
            "not on screen yet"
        );
        assert!(
            !on_its_button(None, &look(on_button, Some(strip), false)),
            "no strip open"
        );
    }

    #[test]
    fn switching_the_hover_strip_on_and_off_without_a_window_changes_only_the_state() {
        let mut hover = HoverPreview::default();
        assert!(!hover.is_on());
        assert!(hover.set(None, true, 400).is_empty());
        assert!(hover.is_on());
        assert!(hover.set(None, true, 400).is_empty(), "already on");
        assert!(hover.set(None, false, 400).is_empty());
        assert!(!hover.is_on());
        hover.set(None, true, 400);
        assert!(hover.stop().is_empty());
        assert!(!hover.is_on());
        assert!(
            hover.tick(&two_windows).is_empty(),
            "off: nothing is watched"
        );
    }
}
