//! When no chat window is open (design section 23). With "Only open
//! windows" on, the list would be empty when every Claude chat window
//! closed at once, for example when the Claude app restarted. Fleet
//! then shows all chats under a slim blue line, and goes back to only open
//! windows by itself as soon as one opens. The setting never changes.

use egui::{pos2, vec2, Color32, Painter, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::arrange::hidden_chats;
use super::scale::Tips;
use super::window::DeckUi;

pub const LINE: &str = "No chat windows are open. Showing all chats.";
/// The line's height in the Chats tab.
pub const HEIGHT: f32 = 28.0;
/// The info icon's place in mini mode, under the arrow to the full list.
pub const MINI: f32 = 22.0;
const ICON: f32 = 14.0;
const PAD: f32 = 10.0;
const GAP: f32 = 7.0;
const TEXT_SIZE: f32 = 12.0;
const TINT: f32 = 0.13;

/// True when "Only open windows" is on, the list has chats, and none of
/// them has a window open. The chats the user hid do not count.
pub fn all_shown(state: &DeckUi, only_open: bool) -> bool {
    if !only_open {
        return false;
    }
    let hidden = hidden_chats(&state.chats, &state.saved.hidden);
    let mut listed = state
        .chats
        .iter()
        .enumerate()
        .filter(|(at, _)| !hidden.contains(at))
        .peekable();
    listed.peek().is_some() && listed.all(|(_, chat)| chat.window.is_none())
}

/// "Only open windows" as the list uses it: off while all chats show.
pub fn only_open(only_open: bool, all_shown: bool) -> bool {
    only_open && !all_shown
}

/// The room mini mode adds at the top for the info icon.
pub fn mini_room(all_shown: bool) -> f32 {
    if all_shown {
        MINI
    } else {
        0.0
    }
}

/// Draws the line at the top of `rect` and gives back the room under it.
pub fn line(ui: &Ui, rect: Rect, tokens: &Tokens) -> Rect {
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
    let mut job = text::job(LINE, theme::regular(TEXT_SIZE), tokens.text_primary, None);
    job.wrap.max_width = (strip.right() - PAD - left).max(0.0);
    job.wrap.max_rows = 1;
    let galley = painter.layout_job(job);
    let top = strip.center().y - galley.size().y / 2.0;
    painter.galley(pos2(left, top), galley, Color32::PLACEHOLDER);
    Rect::from_min_max(pos2(rect.left(), strip.bottom()), rect.max)
}

/// Draws the info icon in mini mode, with the line as its tooltip.
pub fn mini_icon(ui: &mut Ui, rect: Rect, tokens: &Tokens) {
    ui.interact(rect, ui.id().with("cd-mini-no-windows"), Sense::hover())
        .tip(LINE);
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
