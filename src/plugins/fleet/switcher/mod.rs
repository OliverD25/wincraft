//! "Switch between sessions": like Alt+Tab, but for the sessions of this PC,
//! from any program (stage D14). Hold the keys of the hotkey, tap, let go:
//! the marked session opens. The list shows the sessions in the order the
//! user was in them (`deck_engine::list::visits`).
//!
//! There is no keyboard hook. Windows tells of the first press as of any
//! hotkey. While the key is held, and only then, Fleet has a few hotkeys
//! more (Shift, the arrows, Esc: `walk::Hold::others`), and a short timer
//! looks whether the key is still down. The list never gets the keyboard.
//!
//! - `walk`: what the keys do to the mark, and when it ends.
//! - `draw`: the picture of the list.
//! - `emoji`: its icons.
//! - `list`: the list on the screen, and the hotkeys while it is held.
//! - `visits`: what Fleet notes about which session the user is in.

mod draw;
mod emoji;
mod list;
#[cfg(test)]
mod tests;
mod visits;
mod walk;

use deck_engine::list::icons;
use deck_engine::list::model::group_name;
use deck_engine::list::visits::Visit;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_WIN, VK_ESCAPE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    KillTimer, SetTimer, WM_TIMER, WM_WTSSESSION_CHANGE,
};

use crate::core::app::{app, Name};
use crate::core::clock::now_ms;
use crate::core::notice::listen::Heard;
use crate::core::traits::{Hotkey, HotkeyAction};
use crate::core::{host, key_state, mask_key};

use super::notice::side::open_here;
use super::window::DeckUi;
use super::Fleet;
use draw::Row;
use list::List;
use walk::{End, Hold, Keys, Look, Step, Walk};

pub const LABEL: &str = "Switch between sessions";
pub const ACTION: u32 = 8;
pub const MAIN_KEY: &str = "switcher_on_main";
pub const MAIN_LABEL: &str = "Switch between sessions on the main monitor";
pub const MAIN_HELP: &str = "The list of Switch between sessions opens in the middle of the main monitor of Windows, wherever you work. Off: on the monitor of the window in front.";
/// So many rows show; more scroll.
const ROWS: usize = super::jump::ROWS;
const NONE: &str = "Fleet: there is no session to switch to yet.";

const TIMER_ID: usize = 0xC1A0_DECA;
const POST_ID: usize = 0xC1A0_DECA;
/// How often it looks whether the key is still held.
const EVERY_MS: u32 = 10;

pub(crate) static LIST_CLASS: Name = Name::new(|app| app.class("FleetSwitch"));
pub(crate) static LISTEN_CLASS: Name = Name::new(|app| app.class("FleetSwitchListen"));

/// No key by default: `Win+Alt` keys are the default ones, and this is held
/// down, so the user gives it a key for one hand, as Alt+`.
pub fn hotkey() -> HotkeyAction {
    HotkeyAction {
        id: ACTION,
        name: "switch",
        label: LABEL,
        default: Hotkey::NONE,
    }
}

/// The switcher on the host thread.
#[derive(Default)]
pub(super) struct Switcher {
    /// None while the hotkey has no keys.
    hold: Option<Hold>,
    visits: visits::Notes,
    /// While the key is held.
    open: Option<Open>,
}

struct Open {
    rows: Vec<Row>,
    walk: Walk,
    hold: Hold,
    /// The first row is the session of the window in front.
    in_front: bool,
    list: Option<List>,
    /// The picture is older than the mark.
    old: bool,
}

/// The sessions in the order the user was in them, and whether the window
/// in front shows the first.
fn rows(state: &DeckUi, visits: &[Visit], current: Option<&str>) -> Vec<Row> {
    let chats = || visits.iter().map(|visit| &state.chats[visit.chat]);
    let icons = icons::shown_for_each(
        chats().map(|chat| chat.id.key()),
        &state.chats,
        &state.saved,
    );
    visits
        .iter()
        .zip(chats())
        .zip(icons)
        .map(|((visit, chat), icon)| Row {
            id: chat.id.to_string(),
            title: chat.title.clone(),
            project: chat.folder.as_deref().map(group_name).unwrap_or_default(),
            mark: chat.mark,
            icon,
            at: (current != Some(chat.id.key())).then_some(visit.at),
            window: chat.window.map(isize::from),
        })
        .collect()
}

fn keys_now(hold: Hold) -> Keys {
    let held = hold.is_held(key_state::modifiers_now());
    // Windows keeps Ctrl+Esc for itself and tells no hotkey of it.
    if key_state::key_down(VK_ESCAPE) || !key_state::is_ours() {
        Keys::Gone
    } else if held {
        Keys::Down
    } else {
        Keys::Up
    }
}

impl Fleet {
    /// The hotkey was pressed: the first time, or a tap while it is held.
    pub(super) fn switch_pressed(&mut self) {
        if self.switcher.open.is_some() {
            self.switch_step(Step::Next);
            return;
        }
        let pressed = now_ms();
        let Some((rows, in_front)) = self.switch_rows() else {
            let app = app();
            host::notify(app.list_name, &app.list_words(NONE));
            return;
        };
        let hold = self.switcher.hold;
        let hold = hold.filter(|hold| hold.is_held(key_state::modifiers_now()));
        let Some(hold) = hold else {
            // Let go already, or pressed by a command: one tap.
            let walk = Walk::new(rows.len(), in_front, 1, pressed);
            self.switch_open(&rows[walk.marked], in_front && walk.marked == 0);
            return;
        };
        if hold.held & (MOD_ALT | MOD_WIN) != 0 {
            // The program in front saw Alt go down and will see it go up,
            // with nothing in between: that opens its menu bar, and Win
            // alone opens Start.
            mask_key::send("Fleet");
        }
        let on_main = self
            .shared
            .lock()
            .is_ok_and(|shared| shared.settings.switcher_on_main);
        let list = List::new(hold, rows.len(), list::monitor(on_main));
        let fits = list.as_ref().map_or(ROWS, |list| list.fits);
        self.switcher.open = Some(Open {
            walk: Walk::new(rows.len(), in_front, fits, pressed),
            rows,
            hold,
            in_front,
            list,
            old: true,
        });
        unsafe { SetTimer(self.home_hwnd() as HWND, TIMER_ID, EVERY_MS, None) };
    }

    /// The sessions, from what is in memory; None when the user was in none.
    fn switch_rows(&mut self) -> Option<(Vec<Row>, bool)> {
        self.switcher.visits.look();
        let state = self.home.state.lock().ok()?;
        let notes = &mut self.switcher.visits;
        let (visits, current) = notes.now(&state.chats, &state.saved, now_ms());
        let rows = rows(&state, &visits, current.as_deref());
        let in_front = current.is_some() && rows.first().is_some_and(|row| row.at.is_none());
        (!rows.is_empty()).then_some((rows, in_front))
    }

    fn switch_step(&mut self, step: Step) {
        let Some(open) = &mut self.switcher.open else {
            return;
        };
        open.old = true;
        let end = open.walk.step(step);
        if let Some(end) = end {
            self.switch_end(end);
        } else {
            self.switch_draw();
        }
    }

    /// Draws the list again when the mark moved. Before it shows, the timer
    /// does it, so quick taps wait for no picture.
    fn switch_draw(&mut self) {
        if let Some(open) = &mut self.switcher.open {
            if let Some(list) = open.list.as_mut().filter(|_| open.walk.is_shown()) {
                open.old = !list.draw(&open.rows, &open.walk, now_ms());
            }
        }
    }

    pub(super) fn on_switch_message(&mut self, msg: u32, wparam: usize) {
        if msg == WM_TIMER && wparam == TIMER_ID {
            self.switch_look();
        }
        if msg == WM_WTSSESSION_CHANGE {
            // The PC was locked, or another user came.
            self.switch_end(End::Nothing);
        }
        if msg == host::PLUGIN_POST && wparam == POST_ID {
            for what in list::heard() {
                self.switch_heard(what);
            }
        }
        if msg == host::PLUGIN_POST && wparam == visits::FRONT_POST_ID {
            self.switcher.visits.look();
            // Never waits: the UI thread may hold it for a whole frame.
            if let Ok(state) = self.home.state.try_lock() {
                self.switcher.visits.keep(&state.chats, false);
            }
        }
    }

    fn switch_look(&mut self) {
        let Some(open) = &mut self.switcher.open else {
            unsafe { KillTimer(self.home_hwnd() as HWND, TIMER_ID) };
            return;
        };
        let look = open.walk.look(keys_now(open.hold), now_ms());
        if let Look::End(end) = look {
            self.switch_end(end);
            return;
        }
        let Some(list) = &mut open.list else {
            return;
        };
        if emoji::came() || open.old {
            open.old = !list.draw(&open.rows, &open.walk, now_ms());
        }
        if look == Look::Show {
            list.show();
        }
    }

    fn switch_heard(&mut self, what: Heard) {
        let Some(open) = &mut self.switcher.open else {
            return;
        };
        let row = |open: &Open, at| open.list.as_ref()?.hit(at, &open.walk);
        match what {
            Heard::Key(vk, with) => {
                if let Some(step) = open.hold.step(vk, with.shift) {
                    self.switch_step(step);
                }
            }
            Heard::Move(x, y) => {
                // The list can come up under a mouse that rests.
                let moved = open.list.as_mut().is_some_and(|list| list.moved((x, y)));
                let row = row(open, (x, y)).filter(|row| moved && *row != open.walk.marked);
                if let Some(row) = row {
                    open.walk.mark(row);
                    self.switch_draw();
                }
            }
            Heard::Click(x, y) => {
                if let Some(row) = row(open, (x, y)) {
                    open.walk.mark(row);
                    self.switch_end(End::Open);
                }
            }
            Heard::Wheel(by) => {
                if by != 0 && open.walk.scroll(if by > 0 { -1 } else { 1 }) {
                    self.switch_draw();
                }
            }
            Heard::Hover(_) | Heard::Char(_) | Heard::Focus(_) => {}
        }
    }

    /// Takes the list and its hotkeys away, and opens the marked session.
    fn switch_end(&mut self, end: End) {
        let Some(open) = self.switcher.open.take() else {
            return;
        };
        unsafe { KillTimer(self.home_hwnd() as HWND, TIMER_ID) };
        let Open {
            rows,
            walk,
            in_front,
            list,
            ..
        } = open;
        drop(list);
        log::info!(
            "Fleet: the list of sessions ended: {end:?}, row {} of {}, shown: {}",
            walk.marked + 1,
            rows.len(),
            walk.is_shown()
        );
        if end == End::Open {
            self.switch_open(&rows[walk.marked], in_front && walk.marked == 0);
        }
    }

    fn switch_open(&self, row: &Row, is_in_front: bool) {
        if !is_in_front {
            open_here(row.window, &row.id, &row.title);
        }
    }

    /// The hotkey's keys as the user set them; empty for none. Without a key
    /// nothing is watched.
    pub(super) fn switch_keys(&mut self, keys: &str) {
        self.switch_end(End::Nothing);
        self.switcher.hold = Hold::of(keys);
        if keys.is_empty() {
            self.switch_stop();
        } else {
            self.switcher.visits.watch(true);
        }
    }

    pub(super) fn switch_stop(&mut self) {
        self.switch_end(End::Nothing);
        if let Ok(state) = self.home.state.try_lock() {
            self.switcher.visits.keep(&state.chats, true);
        }
        self.switcher.visits.watch(false);
    }

    /// For `measure`: a press, then a tap, with no key and nothing on the
    /// screen. How long each took until its picture was handed to Windows,
    /// in milliseconds; empty when there is no session.
    pub(super) fn switch_measured(&mut self) -> Vec<f64> {
        let ms = |since: std::time::Instant| since.elapsed().as_secs_f64() * 1000.0;
        let pressed = std::time::Instant::now();
        let Some((rows, in_front)) = self.switch_rows() else {
            return Vec::new();
        };
        let mut walk = Walk::new(rows.len(), in_front, ROWS, now_ms());
        let Some(mut list) = List::off_screen(rows.len()) else {
            return Vec::new();
        };
        walk.fits = list.fits;
        list.draw(&rows, &walk, now_ms());
        let first = ms(pressed);
        let tapped = std::time::Instant::now();
        walk.step(Step::Next);
        list.draw(&rows, &walk, now_ms());
        vec![first, ms(tapped)]
    }
}
