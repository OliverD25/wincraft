//! The sections of the list (design sections 18 and 31): the line above a
//! group's header, and the line at the end with the folded cold chats at the
//! left and "Add a chat…" at the right. Open, the cold chats lie on a
//! darker shelf under it. The Servers tab draws a server's cold chats with a
//! header of its own (`cold`).

use std::sync::Arc;

use egui::{pos2, vec2, Color32, Galley, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui};

use crate::core::claude_sessions::Age;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::labels::{chats_label, days_label};
use super::listed::AddLine;
use super::marks;
use super::model::{ColdLine, Line, Mark};
use super::rows::{chevron, cut, put, Look, CHEVRON};
use super::scale::Tips;
use super::sizes;
use super::window::{DeckUi, Pick};

/// A group's header.
pub const HEADER: f32 = 24.0;
/// The space above a group's header, but not the first.
pub const GROUP_GAP: f32 = 4.0;
/// The line of the cold chats and "Add a chat…", and the space above it.
pub const END_LINE: f32 = 26.0;
pub const END_GAP: f32 = 6.0;
pub const GROUP_NAME: f32 = 14.0;
const COLD_NAME: f32 = 13.0;
const COUNT: f32 = 12.0;
pub(super) const PAD: f32 = 10.0;
pub(super) const PART_GAP: f32 = 7.0;

pub const COLD_TITLE: &str = "Cold chats";

/// "3 chats · 1 – 3 days", "1 chat · 2 days": how many cold chats, and
/// how long the youngest and the oldest have been idle.
pub fn cold_count(chats: usize, days: (u64, u64)) -> String {
    format!("{} \u{b7} {}", chats_label(chats), days_label(days))
}

/// The ground of the cold area, darker than the window.
pub fn shelf_bg(tokens: &Tokens) -> Color32 {
    tokens.sunken_bg()
}

/// The tokens a cold chat's row is drawn with: its name is grey, so the
/// eye goes to the active chats first.
pub fn cold_tokens(tokens: &Tokens) -> Tokens {
    Tokens {
        text_primary: tokens.text_secondary,
        ..*tokens
    }
}

/// The 1 px line across the top of a group's header (not the first).
pub fn group_rule(painter: &Painter, header: Rect, tokens: &Tokens) {
    let stroke = theme::line(painter.ctx(), tokens.border);
    painter.hline(header.x_range(), header.top() + stroke.width / 2.0, stroke);
}

/// The shelf behind the open cold chats, from their line's top to `bottom`.
pub fn shelf(painter: &Painter, top: Rect, bottom: f32, tokens: &Tokens) {
    let area = top.with_max_y(bottom.max(top.bottom()));
    painter.rect_filled(area, 0.0, shelf_bg(tokens));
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

/// Where the cold area ends: under the last cold chat after the cold
/// line at `at`, whose bottom is `top`.
pub(super) fn cold_bottom(
    lines: &[Line],
    at: usize,
    top: f32,
    height_of: &dyn Fn(usize, &Line) -> f32,
) -> f32 {
    top + lines
        .iter()
        .enumerate()
        .skip(at + 1)
        .take_while(|(_, line)| matches!(line, Line::Chat(_) | Line::Outside(_) | Line::Sub(_)))
        .map(|(index, line)| height_of(index, line))
        .sum::<f32>()
}

/// The words at the right end of the cold chats' line, and the arrow that
/// says the chats are listed under it.
fn add_width(painter: &Painter, line: &AddLine, tokens: &Tokens) -> f32 {
    let arrow = if line.open { CHEVRON + PART_GAP } else { 0.0 };
    arrow
        + end_words(
            painter,
            &line.short_label(),
            tokens.text_secondary,
            f32::INFINITY,
        )
        .size()
        .x
}

fn end_words(painter: &Painter, words: &str, colour: Color32, room: f32) -> Arc<Galley> {
    cut(
        painter,
        text::job(words, theme::regular(COUNT), colour, None),
        room,
    )
}

/// The two buttons of a line that the cold chats and "Add a chat…"
/// share.
pub(super) fn halves(
    painter: &Painter,
    line: Rect,
    add: &AddLine,
    tokens: &Tokens,
) -> (Rect, Rect) {
    let x = line.right() - add_width(painter, add, tokens) - 2.0 * PAD;
    (line.with_max_x(x), line.with_min_x(x))
}

/// The folded or open cold chats: "Cold chats 2" after the fold arrow, and
/// how long they have been idle on hover. A click folds or opens them and
/// picks the line, so the arrow keys and Space can fold it too.
pub(super) fn cold_line(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    line: &ColdLine,
    look: &Look,
    state: &mut DeckUi,
) {
    let tokens = look.tokens;
    let response = ui.interact(rect, ui.id().with("cd-cold"), Sense::click());
    let selected = state.selected == Some(Pick::Cold);
    ground(painter, rect, (response.hovered(), selected), tokens);
    let middle = rect.center().y;
    let left = rect.left() + PAD;
    let arrow = pos2(left, middle - CHEVRON / 2.0);
    chevron(painter, arrow, !line.open, tokens.text_secondary);
    let left = left + CHEVRON + PART_GAP;
    let words = format!("{COLD_TITLE} {}", line.chats);
    let words = end_words(painter, &words, tokens.info, rect.right() - left);
    put(painter, left, middle, words);
    sizes::picked(ui, rect, selected, &mut state.scroll_to_selected);
    if response.clicked() {
        state.saved.cold_open = !state.saved.cold_open;
        state.selected = Some(Pick::Cold);
    }
    response.tip(cold_count(line.chats, line.days));
}

/// "Add a chat… 118" at the right end of the cold chats' line. It does
/// what the line of its own does (`add_line`).
pub(super) fn add_beside(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    line: &AddLine,
    look: &Look,
    state: &mut DeckUi,
) {
    let tokens = look.tokens;
    let response = ui.interact(rect, ui.id().with("cd-add"), Sense::click());
    let selected = state.selected == Some(Pick::Add);
    ground(painter, rect, (response.hovered(), selected), tokens);
    let middle = rect.center().y;
    let mut left = rect.left() + PAD;
    if line.open {
        let arrow = pos2(left, middle - CHEVRON / 2.0);
        chevron(painter, arrow, false, tokens.text_secondary);
        left += CHEVRON + PART_GAP;
    }
    let words = end_words(
        painter,
        &line.short_label(),
        tokens.text_secondary,
        f32::INFINITY,
    );
    put(painter, left, middle, words);
    clicked_add(ui, &response, rect, state);
    response.tip(line.label());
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
