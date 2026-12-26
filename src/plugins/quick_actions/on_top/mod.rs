//! A blue line round every window that "Window: Toggle Always on Top" keeps
//! on top, so the user sees at a glance which one it is (stage D14, part 6).
//!
//! The line is four click-through strips over the window's own edge. They
//! never take the keyboard, and the window itself is not touched. Windows
//! tells when the window moves, hides or closes (WinEvent hooks for that
//! window's thread only). A look once a second catches what no event tells:
//! another program took the window off the top, or ended it. With no window
//! on top nothing runs (Principle 5). All of it is on the host's thread.
//!
//! - `strips`: where the strips stand and how they look.
//! - `kept`: the windows, written down for the next start.

mod kept;
mod strips;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindow, GetWindowLongPtrW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
    IsZoomed, KillTimer, SetTimer, SetWindowPos, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY,
    EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_UNCLOAKED,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, GWL_EXSTYLE,
    GW_HWNDPREV, HWND_TOPMOST, OBJID_WINDOW, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW,
    WINEVENT_OUTOFCONTEXT, WS_EX_TOPMOST,
};

use crate::core::app::Name;
use crate::core::layered::Layered;
use crate::core::monitors::{self, Rect};
use crate::core::{instance, theme, wide, windows_list};
use crate::ui::taskbar_badges::scale_at;

use strips::Look;

static CLASS: Name = Name::new(|app| app.class("OnTopLine"));
const LOOK_MS: u32 = 1000;
/// What is heard of a window: it closed, came or went, moved, went to
/// another desktop, came to the front, was minimised.
const HEARD: [(u32, u32); 5] = [
    (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
    (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
    (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
    (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
    (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
];

/// How a window is now.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Now {
    /// Closed, or no longer on top: its line goes for good.
    Over,
    /// Minimised, on another desktop, full screen: no line for now.
    Unseen,
    Seen(Look),
}

/// What is read of a window.
#[derive(Clone, Copy, Debug)]
struct Facts {
    exists: bool,
    topmost: bool,
    /// Shown, not minimised, on this desktop.
    visible: bool,
    maximized: bool,
    /// Snapped to a side: Windows gives it square corners.
    snapped: bool,
    frame: Rect,
    screen: Rect,
    work: Rect,
    scale: f32,
}

fn judge(facts: &Facts, colour: egui::Color32) -> Now {
    if !facts.exists || !facts.topmost {
        return Now::Over;
    }
    let full_screen = facts.frame == facts.screen && !facts.maximized;
    if !facts.visible || full_screen {
        return Now::Unseen;
    }
    let rect = if facts.maximized {
        let ([l, t, r, b], [wl, wt, wr, wb]) = (facts.frame, facts.work);
        [l.max(wl), t.max(wt), r.min(wr), b.min(wb)]
    } else {
        facts.frame
    };
    let round = !facts.maximized && !facts.snapped;
    Now::Seen(Look::new(rect, facts.scale, round, colour))
}

struct Framed {
    window: isize,
    process: u32,
    hooks: Vec<HWINEVENTHOOK>,
    strips: Vec<Layered>,
    shown: Option<Look>,
}

#[derive(Default)]
struct Lines {
    all: Vec<Framed>,
    timer: usize,
}

thread_local! {
    static LINES: RefCell<Lines> = RefCell::new(Lines::default());
}

fn with_lines(run: impl FnOnce(&mut Lines)) {
    // An event may arrive while the strips are moved: the next look sees it.
    LINES.with(|lines| {
        if let Ok(mut lines) = lines.try_borrow_mut() {
            run(&mut lines);
        }
    });
}

/// The windows that were on top when WinCraft ended get their lines back.
pub fn start() {
    with_lines(|lines| {
        for (window, process) in kept::load(&kept::path()) {
            if process_of(window) == Some(process) {
                lines.add(window);
            }
        }
        lines.look();
        lines.keep();
    });
}

/// Takes all lines away. The windows stay as they are.
pub fn stop() {
    with_lines(|lines| {
        lines.all.clear();
        lines.time();
    });
}

/// `window` was put on top, or no longer is.
pub fn set(window: isize, on: bool) {
    with_lines(|lines| {
        lines.all.retain(|framed| framed.window != window);
        if on {
            lines.add(window);
        }
        lines.look();
        lines.keep();
    });
}

impl Lines {
    fn add(&mut self, window: isize) {
        let Some(process) = process_of(window) else {
            return;
        };
        self.all.push(Framed {
            window,
            process,
            hooks: listen(window),
            strips: Vec::new(),
            shown: None,
        });
        self.time();
    }

    /// Looks at every window, and forgets those that are over.
    fn look(&mut self) {
        let colour = theme::current_tokens().on_top();
        let before = self.all.len();
        self.all
            .retain_mut(|framed| framed.follow(judge(&facts(framed.window), colour)));
        if self.all.len() != before {
            self.time();
            self.keep();
        }
    }

    fn keep(&self) {
        if cfg!(test) || instance::is_test() {
            return;
        }
        let windows: Vec<kept::Kept> = self
            .all
            .iter()
            .map(|framed| (framed.window, framed.process))
            .collect();
        kept::save(&kept::path(), &windows);
    }

    /// The look once a second runs only while there is a line.
    fn time(&mut self) {
        let wanted = !self.all.is_empty();
        if wanted && self.timer == 0 {
            self.timer = unsafe { SetTimer(std::ptr::null_mut(), 0, LOOK_MS, Some(on_timer)) };
        } else if !wanted && self.timer != 0 {
            unsafe { KillTimer(std::ptr::null_mut(), self.timer) };
            self.timer = 0;
        }
    }
}

impl Framed {
    /// Brings the strips in line with the window; false when it is over.
    fn follow(&mut self, now: Now) -> bool {
        match now {
            Now::Over => return false,
            Now::Unseen => self.hide(),
            Now::Seen(look) => match look.strips() {
                Some(places) => self.draw(look, places),
                None => self.hide(),
            },
        }
        true
    }

    fn hide(&mut self) {
        if self.shown.take().is_some() {
            self.strips.iter().for_each(Layered::hide);
        }
    }

    fn draw(&mut self, look: Look, places: [Rect; 4]) {
        while self.strips.len() < places.len() {
            match Layered::create(&instance::name(&CLASS)) {
                Ok(strip) => self.strips.push(strip),
                Err(reason) => {
                    log::warn!("QuickActions: no line round a window on top: {reason}");
                    return;
                }
            }
        }
        let fresh = !self.shown.is_some_and(|before| look.only_moved(&before));
        if self.shown == Some(look) && self.is_stacked() {
            return;
        }
        if fresh {
            for (strip, place) in self.strips.iter().zip(places) {
                let image = look.picture(place).into_image();
                let at = POINT {
                    x: place[0],
                    y: place[1],
                };
                strip.present(&image, at);
            }
        }
        let above = self.first_above();
        for (strip, place) in self.strips.iter().zip(places) {
            unsafe {
                SetWindowPos(
                    strip.hwnd(),
                    above,
                    place[0],
                    place[1],
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                )
            };
        }
        self.shown = Some(look);
    }

    fn is_strip(&self, window: HWND) -> bool {
        self.strips.iter().any(|strip| strip.hwnd() == window)
    }

    /// The strips stand right above their window, so a window over it covers
    /// them too.
    fn is_stacked(&self) -> bool {
        let mut at = self.window as HWND;
        self.strips.iter().all(|_| {
            at = unsafe { GetWindow(at, GW_HWNDPREV) };
            self.is_strip(at)
        })
    }

    /// The window the strips go under.
    fn first_above(&self) -> HWND {
        let mut at = unsafe { GetWindow(self.window as HWND, GW_HWNDPREV) };
        while !at.is_null() && self.is_strip(at) {
            at = unsafe { GetWindow(at, GW_HWNDPREV) };
        }
        if at.is_null() {
            HWND_TOPMOST
        } else {
            at
        }
    }
}

impl Drop for Framed {
    fn drop(&mut self) {
        for hook in self.hooks.drain(..) {
            unsafe { UnhookWinEvent(hook) };
        }
        self.strips.iter_mut().for_each(Layered::destroy);
    }
}

fn process_of(window: isize) -> Option<u32> {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window as HWND, &mut process) };
    (process != 0).then_some(process)
}

/// Hooks for the window's own thread, so nothing of other programs is heard.
fn listen(window: isize) -> Vec<HWINEVENTHOOK> {
    let mut process = 0;
    let thread = unsafe { GetWindowThreadProcessId(window as HWND, &mut process) };
    if thread == 0 {
        return Vec::new();
    }
    HEARD
        .iter()
        .map(|(first, last)| unsafe {
            SetWinEventHook(
                *first,
                *last,
                std::ptr::null_mut(),
                Some(on_event),
                process,
                thread,
                WINEVENT_OUTOFCONTEXT,
            )
        })
        .filter(|hook| !hook.is_null())
        .collect()
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    if object != OBJID_WINDOW || child != 0 {
        return;
    }
    with_lines(|lines| {
        let ours = |framed: &Framed| framed.window == window as isize;
        if event == EVENT_SYSTEM_FOREGROUND || lines.all.iter().any(ours) {
            lines.look();
        }
    });
}

unsafe extern "system" fn on_timer(_window: HWND, _message: u32, _id: usize, _time: u32) {
    with_lines(Lines::look);
}

/// Only reads.
fn facts(window: isize) -> Facts {
    let hwnd = window as HWND;
    let exists = unsafe { IsWindow(hwnd) } != 0;
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    let screens = monitors::screens();
    let screen = monitors::screen_of(hwnd, &screens).and_then(|index| screens.get(index));
    let frame = frame_of(hwnd);
    let shown = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
    let bounds = frame.unwrap_or_default();
    Facts {
        exists,
        topmost: style & WS_EX_TOPMOST != 0,
        visible: shown && frame.is_some() && windows_list::cloak(hwnd) == 0,
        maximized: unsafe { IsZoomed(hwnd) } != 0,
        snapped: is_snapped(hwnd),
        frame: bounds,
        screen: screen.map_or(bounds, |screen| screen.rect),
        work: screen.map_or(bounds, |screen| screen.work),
        scale: scale_at(POINT {
            x: (bounds[0] + bounds[2]) / 2,
            y: (bounds[1] + bounds[3]) / 2,
        }),
    }
}

fn frame_of(window: HWND) -> Option<Rect> {
    let mut frame: RECT = unsafe { std::mem::zeroed() };
    let read = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut frame as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )
    } == 0;
    (read && frame.right > frame.left && frame.bottom > frame.top).then_some([
        frame.left,
        frame.top,
        frame.right,
        frame.bottom,
    ])
}

/// `IsWindowArranged` is in user32 but in no import library.
fn is_snapped(window: HWND) -> bool {
    type Asks = unsafe extern "system" fn(HWND) -> i32;
    static ASKS: OnceLock<Option<Asks>> = OnceLock::new();
    let asks = ASKS.get_or_init(|| unsafe {
        let user32 = GetModuleHandleW(wide("user32.dll").as_ptr());
        let found = GetProcAddress(user32, c"IsWindowArranged".as_ptr().cast())?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Asks,
        >(found))
    });
    asks.is_some_and(|asks| unsafe { asks(window) } != 0)
}
