//! What the page is drawn with: text that wraps or is cut, headings, rules
//! between the sections, rows of a label and a value, and stacked bars.

use std::sync::Arc;

use egui::text::TextWrapping;
use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, FontId, Galley, Painter, Pos2, Rect, Response,
    Sense, Ui, Vec2,
};

use super::super::scale::Tips;
use super::select;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};
use crate::ui::widgets::text;

pub const SIZE: f32 = 13.0;
pub const SMALL: f32 = 12.0;
const SMALL_LINE: f32 = 17.0;
const LABEL: f32 = 94.0;
const ROW: f32 = 20.0;
/// The sign after words that open a page outside the app.
const OUTSIDE: f32 = 12.0;
const OUTSIDE_GAP: f32 = 5.0;
const DOT: f32 = 8.0;
const DOT_GAP: f32 = 5.0;
const LEGEND_GAP: f32 = 14.0;
const LEGEND_LINE: f32 = 19.0;

/// One line, cut with an ellipsis at `width`.
pub fn cut(
    painter: &Painter,
    words: &str,
    font: FontId,
    colour: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = text::job(words, font, colour, None);
    job.wrap = one_row(width);
    painter.layout_job(job)
}

/// One row, cut with "…" where it is longer than `width`.
pub fn one_row(width: f32) -> TextWrapping {
    TextWrapping {
        max_width: width.max(1.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    }
}

/// Text over the whole width, at most `rows` lines of `line` points.
pub fn wrapped(
    ui: &mut Ui,
    words: &str,
    font: FontId,
    colour: Color32,
    (line, rows): (f32, usize),
) -> Response {
    let mut job = text::job(words, font, colour, Some(line));
    job.wrap = TextWrapping {
        max_width: ui.available_width().max(1.0),
        max_rows: rows,
        break_anywhere: false,
        overflow_character: Some('\u{2026}'),
    };
    let galley = ui.painter().layout_job(job);
    let size = vec2(ui.available_width(), galley.size().y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    select::text(ui.painter(), rect.min, galley);
    response
}

/// A small line in the secondary colour, 6 below what is above it.
pub fn small(ui: &mut Ui, words: &str, tokens: &Tokens) -> Response {
    ui.add_space(6.0);
    let font = theme::regular(SMALL);
    wrapped(ui, words, font, tokens.text_secondary, (SMALL_LINE, 4))
}

/// The start of a section: a rule above every one but the first, and its
/// heading.
pub fn section(ui: &mut Ui, first: bool, heading: &str, colour: Color32, tokens: &Tokens) {
    section_beside(ui, first, heading, colour, tokens, 0.0);
}

/// The same with `room` left free at the right of the heading. Where the
/// heading is, over the whole width.
pub fn section_beside(
    ui: &mut Ui,
    first: bool,
    heading: &str,
    colour: Color32,
    tokens: &Tokens,
    room: f32,
) -> Rect {
    if !first {
        ui.add_space(16.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(
            rect.x_range(),
            rect.center().y,
            theme::line(ui.ctx(), tokens.border),
        );
    }
    ui.add_space(14.0);
    let mut job = text::job(heading, theme::semibold(SIZE), colour, Some(17.0));
    job.wrap = TextWrapping {
        max_width: (ui.available_width() - room).max(1.0),
        max_rows: 2,
        break_anywhere: false,
        overflow_character: Some('\u{2026}'),
    };
    let galley = ui.painter().layout_job(job);
    let size = vec2(ui.available_width(), galley.size().y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    select::text(ui.painter(), rect.min, galley);
    ui.add_space(8.0);
    rect
}

/// "Today    41.2M · about $38".
pub fn pair(ui: &mut Ui, label: &str, value: &str, tokens: &Tokens) {
    pair_in(ui, label, value, tokens.text_primary, tokens);
}

/// The same with the value in a colour of its own.
pub fn pair_in(ui: &mut Ui, label: &str, value: &str, colour: Color32, tokens: &Tokens) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let painter = ui.painter();
    let font = theme::regular(SIZE);
    let label = cut(
        painter,
        label,
        font.clone(),
        tokens.text_secondary,
        LABEL - 8.0,
    );
    let room = rect.width() - LABEL;
    let shown = cut(painter, value, font, colour, room);
    let top = |galley: &Galley| rect.center().y - galley.size().y / 2.0;
    let elided = shown.elided;
    select::text(painter, pos2(rect.left(), top(&label)), label);
    select::text(painter, pos2(rect.left() + LABEL, top(&shown)), shown);
    if elided {
        response.tip(value);
    }
}

/// Words that open a page outside the app, laid out but not placed yet.
pub fn link_words(painter: &Painter, words: &str, tokens: &Tokens) -> Arc<Galley> {
    cut(
        painter,
        words,
        theme::regular(SIZE),
        tokens.accent,
        f32::INFINITY,
    )
}

/// The width of such a link with its sign.
pub fn link_width(words: &Galley) -> f32 {
    words.size().x + OUTSIDE_GAP + OUTSIDE
}

/// Draws the link with its left middle at `at`.
pub fn link(ui: &mut Ui, at: Pos2, shown: Arc<Galley>, tokens: &Tokens) -> Response {
    let words = Rect::from_min_size(at - vec2(0.0, shown.size().y / 2.0), shown.size());
    let sign = Rect::from_center_size(
        pos2(words.right() + OUTSIDE_GAP + OUTSIDE / 2.0, at.y),
        Vec2::splat(OUTSIDE),
    );
    let id = ui.id().with("fleet-link");
    let whole = words.union(sign).expand2(vec2(2.0, 1.0));
    let response = ui.interact(whole, id, Sense::click());
    select::control(&response);
    ui.painter().galley(words.min, shown, Color32::PLACEHOLDER);
    icons::paint(ui.painter(), sign, Icon::ExternalLink, tokens.accent);
    if response.hovered() {
        let line = theme::line(ui.ctx(), tokens.accent);
        let under = words.bottom();
        ui.painter().hline(words.x_range(), under, line);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// A piece of a bar: from and to, 0 to 1, and its colour.
pub type Piece = (f32, f32, Color32);

/// A bar with its pieces on a faint track.
pub fn bar(painter: &Painter, rect: Rect, radius: u8, track: Color32, pieces: &[Piece]) {
    painter.rect_filled(rect, radius, track);
    for &(from, to, colour) in pieces {
        let at = |part: f32| rect.left() + rect.width() * part.clamp(0.0, 1.0);
        // The shortest stretch is still seen.
        let (left, right) = (at(from).min(rect.right() - 1.0), at(to));
        let right = right.max(left + 1.0);
        let whole = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
        let end = |near: bool| if near { radius } else { 0 };
        let (first, last) = (left <= rect.left() + 0.5, right >= rect.right() - 0.5);
        let corners = CornerRadius {
            nw: end(first),
            sw: end(first),
            ne: end(last),
            se: end(last),
        };
        painter.rect_filled(whole, corners, colour);
    }
}

/// The faint colour a bar lies on.
pub fn faint(tokens: &Tokens, part: f32) -> Color32 {
    tokens.text_secondary.gamma_multiply(part)
}

/// Small words, each after its square when it has one, on as many lines as
/// they need.
pub fn legend(ui: &mut Ui, items: &[(Option<Color32>, &str)], tokens: &Tokens) {
    let width = ui.available_width();
    let painter = ui.painter().clone();
    let mut placed = Vec::new();
    let (mut x, mut row) = (0.0, 0);
    for (colour, words) in items {
        let font = theme::regular(SMALL);
        let galley = cut(&painter, words, font, tokens.text_secondary, width);
        let before = colour.map_or(0.0, |_| DOT + DOT_GAP);
        let takes = before + galley.size().x;
        if x > 0.0 && x + takes > width {
            (x, row) = (0.0, row + 1);
        }
        placed.push((x, row, *colour, galley));
        x += takes + LEGEND_GAP;
    }
    if placed.is_empty() {
        return;
    }
    let height = (row + 1) as f32 * LEGEND_LINE;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    for (x, row, colour, galley) in placed {
        let middle = rect.top() + (row as f32 + 0.5) * LEGEND_LINE;
        let mut left = rect.left() + x;
        if let Some(colour) = colour {
            let dot = Rect::from_min_size(pos2(left, middle - DOT / 2.0), vec2(DOT, DOT));
            painter.rect_filled(dot, 2.0, colour);
            left += DOT + DOT_GAP;
        }
        let top = middle - galley.size().y / 2.0;
        select::text(&painter, pos2(left, top), galley);
    }
}
