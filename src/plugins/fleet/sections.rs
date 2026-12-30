//! The sections of the list (design sections 18 and 39): the line above a
//! group's header, and "Add a chat…" at the end. The Servers tab draws a
//! server's cold chats with a header of its own (`cold`).

use egui::{pos2, vec2, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui};

use crate::core::claude_sessions::Age;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::labels::{chats_label, days_label};
use super::listed::AddLine;
use super::marks;
use super::model::Mark;
use super::rows::{chevron, cut, put, Look, CHEVRON};
use super::sizes;
use super::window::{DeckUi, Pick};

/// A group's header.
pub const HEADER: f32 = 24.0;
/// The space above a group's header, but not the first.
pub const GROUP_GAP: f32 = 4.0;
/// The line of the forgotten sub-sessions, and the space above it.
pub const END_LINE: f32 = 26.0;
pub const END_GAP: f32 = 6.0;
pub const GROUP_NAME: f32 = 14.0;
const COLD_NAME: f32 = 13.0;
const COUNT: f32 = 12.0;
pub(super) const PAD: f32 = 10.0;
pub(super) const PART_GAP: f32 = 7.0;

pub const COLD_TITLE: &str = "Cold chats";

/// The cold chats of a server.
pub struct ColdLine {
    pub chats: usize,
    /// The youngest and the oldest, in whole days idle.
    pub days: (u64, u64),
    pub open: bool,
}

/// "3 chats · 1 – 3 days", "1 chat · 2 days": how many cold chats, and
/// how long the youngest and the oldest have been idle.
pub fn cold_count(chats: usize, days: (u64, u64)) -> String {
    format!("{} \u{b7} {}", chats_label(chats), days_label(days))
}

/// The 1 px line across the top of a group's header (not the first).
pub fn group_rule(painter: &Painter, header: Rect, tokens: &Tokens) {
    let stroke = theme::line(painter.ctx(), tokens.border);
    painter.hline(header.x_range(), header.top() + stroke.width / 2.0, stroke);
}

/// What a line stands on that can be picked and clicked.
pub(super) fn ground(
    painter: &Painter,
    rect: Rect,
    (hovered, selected): (bool, bool),
    tokens: &Tokens,
) {
    if selected {
        painter.rect_filled(rect, 0.0, tokens.selection_bg);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, tokens.accent),
            StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(rect, 0.0, tokens.hover_bg);
    }
}

/// The cold header of a server's card: the fold arrow, the snowflake, "Cold
/// chats" in the blue of the cold mark, and at the right the count and the
/// age range.
pub fn cold(
    painter: &Painter,
    rect: Rect,
    line: &ColdLine,
    look: &Look,
    hovered: bool,
    selected: bool,
) {
    let tokens = look.tokens;
    ground(painter, rect, (hovered, selected), tokens);
    let middle = rect.center().y;
    let mut left = rect.left() + PAD;
    chevron(
        painter,
        pos2(left, middle - CHEVRON / 2.0),
        !line.open,
        tokens.text_secondary,
    );
    left += CHEVRON + PART_GAP;
    marks::shape(
        painter,
        Rect::from_min_size(
            pos2(left, middle - marks::SIZE / 2.0),
            vec2(marks::SIZE, marks::SIZE),
        ),
        Mark::Idle(Age::Frozen),
        tokens,
        None,
    );
    left += marks::SIZE + PART_GAP;
    let count = painter.layout_job(text::job(
        &cold_count(line.chats, line.days),
        theme::regular(COUNT),
        tokens.text_secondary,
        None,
    ));
    let right = rect.right() - PAD - count.size().x;
    put(painter, right, middle, count);
    let title = text::job(COLD_TITLE, theme::semibold(COLD_NAME), tokens.info, None);
    put(
        painter,
        left,
        middle,
        cut(painter, title, right - PART_GAP - left),
    );
}

fn clicked_add(ui: &Ui, response: &Response, rect: Rect, state: &mut DeckUi) {
    let selected = state.selected == Some(Pick::Add);
    sizes::picked(ui, rect, selected, &mut state.scroll_to_selected);
    if response.clicked() {
        state.add_open = !state.add_open;
        state.selected = Some(Pick::Add);
    }
}

/// The "Add a chat…" line on its own: a click, or Enter or Space while it is picked,
/// lists the chats "Only open windows" does not show, or folds them away.
pub(super) fn add_line(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    line: &AddLine,
    look: &Look,
    state: &mut DeckUi,
) {
    let response = ui.interact(rect, ui.id().with("cd-add"), Sense::click());
    let selected = state.selected == Some(Pick::Add);
    let label = line.label();
    let lit = response.hovered() || selected;
    super::rows::fold_line(painter, rect, (&label, line.open), look, lit);
    clicked_add(ui, &response, rect, state);
}
