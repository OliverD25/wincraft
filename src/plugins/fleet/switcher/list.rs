//! The list on the screen: a small window of its own that never takes the
//! keyboard (`core::layered`), made when the key goes down and gone when it
//! is let go, and the hotkeys Fleet has in between.

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::HMONITOR;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_ALT};
use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_USERDATA};

use crate::core::app::app;
use crate::core::hotkeys::format_modifiers;
use crate::core::layered::Layered;
use crate::core::notice::listen::{self, Heard, Listener};
use crate::core::{instance, theme};
use crate::ui::taskbar_badges;

use super::super::answer::window::answer_proc;
use super::draw::{self, Painter, Row};
use super::walk::{Hold, Walk};
use super::{emoji, LISTEN_CLASS, LIST_CLASS, POST_ID, ROWS};

/// The monitor the list opens on, looked up at each opening: Windows' main
/// one with the setting on, else the one of the window in front.
pub fn monitor(on_main: bool) -> HMONITOR {
    if on_main {
        taskbar_badges::main_monitor()
    } else {
        taskbar_badges::front_monitor()
    }
}

/// Where a list `size` big goes in a work area.
pub fn middle([left, top, right, bottom]: [i32; 4], size: (i32, i32)) -> POINT {
    POINT {
        x: (left + right - size.0) / 2,
        y: (top + bottom - size.1) / 2,
    }
}

/// What the list and its hotkeys heard since the last call.
pub fn heard() -> Vec<Heard> {
    listen::take(POST_ID)
}

pub struct List {
    window: Layered,
    listener: Listener,
    painter: Painter,
    work: [i32; 4],
    /// The ids of the hotkeys Windows gave.
    hotkeys: Vec<i32>,
    pub fits: usize,
    mouse: Option<(i32, i32)>,
}

impl List {
    /// For so many sessions, on `monitor`. It has its hotkeys at once and
    /// is on the screen after `show`.
    pub fn new(hold: Hold, count: usize, monitor: HMONITOR) -> Option<List> {
        let (work, scale) = taskbar_badges::work_area(monitor)?;
        let mut list = List::make((work, scale), &format_modifiers(hold.held), count)?;
        list.take_hotkeys(hold);
        Some(list)
    }

    /// The same for `measure`, with no hotkeys. It is never shown.
    pub fn off_screen(count: usize) -> Option<List> {
        let area = taskbar_badges::work_area(taskbar_badges::front_monitor())?;
        List::make(area, &format_modifiers(MOD_ALT), count)
    }

    fn make((work, scale): ([i32; 4], f32), held: &str, count: usize) -> Option<List> {
        let refused =
            |reason| log::warn!("Fleet: the list of sessions could not be made: {reason}");
        let listener = Listener::new(&instance::name(&LISTEN_CLASS), POST_ID)
            .map_err(refused)
            .ok()?;
        let window = Layered::create_with(&instance::name(&LIST_CLASS), answer_proc)
            .map_err(refused)
            .ok()?;
        unsafe { SetWindowLongPtrW(window.hwnd(), GWLP_USERDATA, listener.hwnd() as isize) };
        let [left, top, right, bottom] = work;
        let fits = draw::fits(bottom - top, scale, ROWS.min(count));
        let wide = (right - left, scale);
        let painter = Painter::new(fits, wide, theme::current_tokens(), held, app().list_name);
        Some(List {
            window,
            listener,
            painter,
            work,
            hotkeys: Vec::new(),
            fits,
            mouse: None,
        })
    }

    fn take_hotkeys(&mut self, hold: Hold) {
        for (id, key) in (1..).zip(hold.others()) {
            let window: HWND = self.listener.hwnd();
            if unsafe { RegisterHotKey(window, id, key.modifiers, key.vk) } != 0 {
                self.hotkeys.push(id);
            } else {
                // Another program has it: then that key does its own there.
                log::debug!("Fleet: a key of the list is taken: {key:?}");
            }
        }
    }

    /// Hands the picture to Windows, in the middle of the work area.
    pub fn draw(&mut self, rows: &[Row], walk: &Walk, now: u64) -> bool {
        let canvas = self.painter.draw(rows, walk, now);
        emoji::make(std::mem::take(&mut self.painter.missing));
        let at = middle(self.work, (canvas.width, canvas.height));
        self.window.present(&canvas.into_image(), at)
    }

    pub fn show(&self) {
        self.window.show();
    }

    /// The row at a point of the window.
    pub fn hit(&self, at: (i32, i32), walk: &Walk) -> Option<usize> {
        self.painter.hit(at, walk)
    }

    /// Whether the mouse really moved: Windows also tells of a mouse that
    /// rests where the window came up.
    pub fn moved(&mut self, to: (i32, i32)) -> bool {
        self.mouse.replace(to).is_some_and(|before| before != to)
    }
}

impl Drop for List {
    fn drop(&mut self) {
        for id in &self.hotkeys {
            unsafe { UnregisterHotKey(self.listener.hwnd(), *id) };
        }
        self.window.destroy();
    }
}
