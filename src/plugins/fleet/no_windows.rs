//! When no chat window is open (design section 23). With "Only open
//! windows" on, the list would be empty when every Claude chat window
//! closed at once, for example when the Claude app restarted. Fleet then
//! keeps the last list (`last_list`) under a slim blue line. Only when it
//! remembers none, at its first start, it shows all chats. The setting
//! never changes.

use egui::{pos2, vec2, Color32, Painter, Rect, Sense, Stroke, Ui};

use crate::core::claude_windows::Open;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::arrange::hidden_chats;
use super::last_list::{Found, Says};
use super::scale::Tips;
use super::window::DeckUi;

pub const ALL: &str = "No chat windows are open. Showing all chats.";
pub const LAST: &str = "No chat windows are open. This is your last list.";
/// The line's height in the Chats tab.
pub const HEIGHT: f32 = 28.0;
/// The info icon's place in mini mode, under the arrow to the full list.
pub const MINI: f32 = 22.0;
const ICON: f32 = 14.0;
const PAD: f32 = 10.0;
const GAP: f32 = 7.0;
const TEXT_SIZE: f32 = 12.0;
const TINT: f32 = 0.13;

impl Says {
    pub fn words(self) -> &'static str {
        match self {
            Says::All => ALL,
            Says::Last => LAST,
        }
    }
}

/// Tells the last list which chats have a window now; `open`: the windows as
/// read, None before the first read; `now` is a steady time. With the setting off it only looks, so the list
/// is right when the user turns it on.
pub(super) fn follow(state: &mut DeckUi, only_open: bool, open: Option<&Open>, now: u64) {
    // With no chats read yet, a window cannot be matched either.
    let open = open.filter(|_| !state.chats.is_empty());
    let found = open.map(|open| found(state, open.main));
    state.last_list.follow(found.as_ref(), now);
    state.last_list.keep_on_disk(only_open);
    state.last_list.save(false);
}

/// A hidden chat's window is open too, so its app runs.
fn found(state: &DeckUi, main: Option<isize>) -> Found {
    let hidden = hidden_chats(&state.chats, &state.saved.hidden);
    let mut found = Found {
        main,
        ..Found::default()
    };
    for (at, chat) in state.chats.iter().enumerate() {
        let id = chat.id.key();
        if !hidden.contains(&at) {
            found.visible.insert(id.to_string());
        }
        if chat.only_a_window() {
            found.other = true;
        } else if chat.terminal.is_some() {
            found.terminals.insert(id.to_string());
        } else if chat.window.is_some() {
            found.app.insert(id.to_string());
        }
    }
    found
}

/// Nobody looks at the chats from now on: the last list is kept as it is.
pub(super) fn let_go(state: &mut DeckUi) {
    state.last_list.pause();
    state.last_list.save(true);
}

/// What the line says now; `only_open` is the setting.
pub(super) fn says(state: &DeckUi, only_open: bool) -> Option<Says> {
    state.last_list.says().filter(|_| only_open)
}

/// "Only open windows" as the list uses it: off while all chats show.
pub(super) fn only_open(state: &DeckUi, only_open: bool) -> bool {
    only_open && says(state, only_open) != Some(Says::All)
}

/// The room mini mode adds at the top for the info icon.
pub fn mini_room(says: Option<Says>) -> f32 {
    says.map_or(0.0, |_| MINI)
}

/// Draws the line at the top of `rect` and gives back the room under it.
pub fn line(ui: &Ui, rect: Rect, says: Says, tokens: &Tokens) -> Rect {
    let strip = Rect::from_min_size(rect.min, vec2(rect.width(), HEIGHT));
    let painter = ui.painter_at(strip);
    painter.rect_filled(strip, 0.0, tint(tokens));
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, tokens.border),
    );
    let icon = Rect::from_min_size(
        pos2(strip.left() + PAD, strip.center().y - ICON / 2.0),
        vec2(ICON, ICON),
    );
    paint_icon(&painter, icon, tokens);
    let left = icon.right() + GAP;
    let mut job = text::job(
        says.words(),
        theme::regular(TEXT_SIZE),
        tokens.text_primary,
        None,
    );
    job.wrap.max_width = (strip.right() - PAD - left).max(0.0);
    job.wrap.max_rows = 1;
    let galley = painter.layout_job(job);
    let top = strip.center().y - galley.size().y / 2.0;
    painter.galley(pos2(left, top), galley, Color32::PLACEHOLDER);
    Rect::from_min_max(pos2(rect.left(), strip.bottom()), rect.max)
}

/// Draws the info icon in mini mode, with the line as its tooltip.
pub fn mini_icon(ui: &mut Ui, rect: Rect, says: Says, tokens: &Tokens) {
    ui.interact(rect, ui.id().with("cd-mini-no-windows"), Sense::hover())
        .tip(says.words());
    let icon = Rect::from_center_size(rect.center(), vec2(ICON, ICON));
    paint_icon(&ui.painter_at(rect), icon, tokens);
}

fn tint(tokens: &Tokens) -> Color32 {
    tokens.info.gamma_multiply(TINT)
}

/// The info icon of the design page: a ring, a stem and a dot, in a 14 px
/// box.
fn paint_icon(painter: &Painter, rect: Rect, tokens: &Tokens) {
    let scale = rect.width() / ICON;
    let at = |x: f32, y: f32| pos2(rect.left() + x * scale, rect.top() + y * scale);
    painter.circle_stroke(at(7.0, 7.0), 6.0 * scale, Stroke::new(1.3, tokens.info));
    let stem = Rect::from_min_size(at(6.35, 6.0), vec2(1.3 * scale, 4.2 * scale));
    painter.rect_filled(stem, 0.5 * scale, tokens.info);
    painter.circle_filled(at(7.0, 4.2), 0.8 * scale, tokens.info);
}
