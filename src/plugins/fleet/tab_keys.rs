//! The keys of the two rows of tabs, with one rule: Alt is for the tabs at
//! the top, Ctrl for the pages of the right part. Page Down goes to the next
//! one and Page Up to the one before, round at the ends, and a digit opens
//! one directly (Ctrl and a digit is in `keys::page_asked`). Ctrl or Alt held
//! alone for a moment shows the digits on their row.
//!
//! The keys are read and taken before anything is drawn: with Alt a digit
//! also comes as text, which the search box would write down.

use std::time::Duration;

use egui::{pos2, vec2, Color32, Event, Key, Modifiers, Painter, Rect, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::keys::{busy, step_round};
use super::news;
use super::page;
use super::projects;
use super::window::DeckUi;

/// How long Ctrl or Alt is held alone before the digits show, in seconds.
const HELD_S: f64 = 0.5;
/// A digit on a tab.
const CHIP: f32 = 14.0;
const CHIP_PAD: f32 = 2.0;
const CHIP_TEXT: f32 = 12.0;

/// A row of tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// The tabs of the list, with Alt.
    Top,
    /// The pages of the right part, with Ctrl.
    Page,
}

/// Ctrl or Alt, held alone.
#[derive(Clone, Copy, Debug)]
struct Held {
    row: Row,
    since: f64,
    /// Another key or the mouse was used with it: it was no question.
    used: bool,
}

#[derive(Debug, Default)]
pub struct TabKeys {
    held: Option<Held>,
    /// The digits show on this row.
    shows: Option<Row>,
    /// The right part is asked for, for it does not show. Ctrl+Right asks
    /// for it here too.
    pub wants_right: bool,
}

impl TabKeys {
    /// Whether the tabs of this row show their digits now.
    pub fn on(&self, row: Row) -> bool {
        self.shows == Some(row)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum To {
    Next,
    Before,
    /// Counted from 0.
    At(usize),
}

const DIGITS: [Key; 6] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
];

/// The row whose key is held, with no other of these keys.
fn row_of(held: Modifiers) -> Option<Row> {
    match (held.ctrl || held.command, held.alt, held.shift) {
        (false, true, false) => Some(Row::Top),
        (true, false, false) => Some(Row::Page),
        _ => None,
    }
}

/// Where a key event goes, and whether the key was held down for it.
fn asked(event: &Event) -> Option<(Row, To, bool)> {
    let Event::Key {
        key,
        pressed: true,
        repeat,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    let row = row_of(*modifiers)?;
    let to = match key {
        Key::PageDown => To::Next,
        Key::PageUp => To::Before,
        _ if row == Row::Top => To::At(DIGITS.iter().position(|digit| digit == key)?),
        _ => return None,
    };
    Some((row, to, *repeat))
}

/// A digit of the number pad is down. Windows writes a sign with Alt and
/// these, so they open no tab.
fn pad_is_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_NUMPAD0, VK_NUMPAD9};
    (VK_NUMPAD0..=VK_NUMPAD9).any(|key| unsafe { GetKeyState(i32::from(key)) } < 0)
}

/// The keys of one frame, before it is drawn. Not called in mini mode.
pub fn frame(ui: &Ui, state: &mut DeckUi) {
    state.tab_keys.wants_right = false;
    if busy(ui, state, false) {
        state.tab_keys.held = None;
        state.tab_keys.shows = None;
        return;
    }
    hold(ui, state);
    let wanted = ui.input(|i| i.events.iter().find_map(asked));
    let Some((row, to, repeat)) = wanted else {
        return;
    };
    let digit = matches!(to, To::At(_));
    if digit && pad_is_down() {
        return;
    }
    ui.input_mut(|i| {
        i.events.retain(|event| {
            let typed = digit && matches!(event, Event::Text(text) if text.len() == 1);
            asked(event).is_none() && !typed
        });
    });
    match row {
        Row::Top if digit && repeat => {}
        Row::Top => top(state, to),
        Row::Page if projects::page::is_on(state) => {}
        // Nobody sees which page it is on, so it only shows first.
        Row::Page if !state.page.shown => state.tab_keys.wants_right = !repeat,
        Row::Page => page::step_page(state, to == To::Before),
    }
    ui.ctx().request_repaint();
}

/// Turns to a tab at the top, and the keyboard goes to the list.
fn top(state: &mut DeckUi, to: To) {
    let servers = state.servers.is_on();
    let tabs = news::keys::tabs(servers);
    let own = |tab: &&news::Tab, at| news::keys::digit_of(**tab, servers) == at + 1;
    let next = match to {
        To::At(at) => tabs.iter().find(|tab| own(tab, at)).copied(),
        _ => step_round(tabs, state.news.tab, to == To::Before),
    };
    if let Some(next) = next {
        state.news.tab = next;
        state.keyboard = true;
        state.page.focused = false;
    }
}

/// Follows Ctrl or Alt while it is held. Only then is another frame asked
/// for.
fn hold(ui: &Ui, state: &mut DeckUi) {
    let (now, row, used) = ui.input(|i| {
        let used = i.events.iter().any(|event| {
            match event {
                // Ctrl and Alt come as keys too.
                Event::Key { key, pressed, .. } => {
                    *pressed
                        && !matches!(
                            key,
                            Key::AltLeft | Key::AltRight | Key::ControlLeft | Key::ControlRight
                        )
                }
                Event::PointerButton { pressed, .. } => *pressed,
                Event::MouseWheel { .. } | Event::Copy | Event::Cut | Event::Paste(_) => true,
                _ => false,
            }
        });
        (i.time, row_of(i.modifiers).filter(|_| i.focused), used)
    });
    let keys = &mut state.tab_keys;
    let before = keys.held.filter(|held| Some(held.row) == row);
    keys.held = row.map(|row| {
        let held = before.unwrap_or(Held {
            row,
            since: now,
            used: false,
        });
        Held {
            used: held.used || used,
            ..held
        }
    });
    let waits = keys.held.filter(|held| !held.used);
    let left = waits.map(|held| held.since + HELD_S - now);
    keys.shows = waits.filter(|_| left <= Some(0.0)).map(|held| held.row);
    if let Some(left) = left.filter(|left| *left > 0.0) {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(left));
    }
}

/// A tab's digit at its lower left, right before its name, which starts `pad`
/// from the tab's left end. It is drawn over the tab, so nothing moves. A tab
/// with no room for it shows none.
pub fn chip(painter: &Painter, (tab, pad): (Rect, f32), number: usize, tokens: &Tokens) {
    let font = theme::semibold(CHIP_TEXT);
    let digit = painter.layout_job(text::job(&number.to_string(), font, tokens.window_bg, None));
    let size = vec2(digit.size().x + 2.0 * CHIP_PAD, CHIP);
    if tab.width() < 2.0 * size.x {
        return;
    }
    let left = (tab.left() + pad - size.x).max(painter.clip_rect().left());
    let chip = Rect::from_min_size(pos2(left, tab.bottom() - CHIP), size);
    painter.rect_filled(chip, 3.0, tokens.text_primary);
    let at = chip.center() - digit.size() / 2.0;
    painter.galley(at, digit, Color32::PLACEHOLDER);
}
