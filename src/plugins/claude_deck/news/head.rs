//! A group's line in the News tab: the fold arrow, the name and count, and the "Only unseen" and "Mark all seen" controls.

use egui::{pos2, Color32, CursorIcon, Painter, Rect, Sense, Shape, Stroke, Ui};

use crate::core::theme::{self, Tokens};

use super::draw::{galley, put, Asks, PAD, PART_GAP, SMALL};
use super::view::{self, Head};

const DOT: f32 = 8.0;
const SWITCH: egui::Vec2 = egui::Vec2::new(24.0, 13.0);

pub(super) struct HeadParts {
    pub(super) head: Head,
    pub(super) count: usize,
    pub(super) folded: bool,
    pub(super) dot: bool,
    pub(super) selected: bool,
    pub(super) only_unseen: bool,
}

/// A group's line: the fold arrow, the name and count; the line of the
/// last 24 hours also holds "Only unseen" and "Mark all seen".
pub(super) fn head_line(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    parts: &HeadParts,
    tokens: &Tokens,
    asks: &mut Asks,
    at: usize,
) {
    let response = ui
        .interact(rect, ui.id().with(("cd-news-head", at)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if parts.selected {
        painter.rect_filled(rect, 0.0, tokens.selection_bg);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, tokens.accent),
            egui::StrokeKind::Inside,
        );
    } else if response.hovered() {
        painter.rect_filled(rect, 0.0, tokens.hover_bg);
    }
    let middle = rect.center().y;
    let mut x = rect.left() + PAD;
    chevron(
        painter,
        pos2(x, middle - 5.0),
        parts.folded,
        tokens.text_secondary,
    );
    x += 10.0 + PART_GAP;
    let name = galley(
        painter,
        parts.head.name(),
        theme::semibold(SMALL),
        tokens.text_secondary,
    );
    x += put(painter, x, middle, name) + PART_GAP;
    let count = galley(
        painter,
        &parts.count.to_string(),
        theme::regular(SMALL),
        tokens.text_secondary,
    );
    if parts.head == Head::Recent {
        put(painter, x, middle, count);
        controls(ui, painter, rect, parts.only_unseen, tokens, asks);
    } else {
        let mut right = rect.right() - PAD - count.size().x;
        put(painter, right, middle, count);
        if parts.dot {
            right -= PART_GAP + DOT / 2.0;
            painter.circle_filled(pos2(right, middle), DOT / 2.0, tokens.accent);
        }
    }
    if response.clicked() {
        asks.fold = Some(parts.head);
        asks.select = Some(parts.head.key());
    }
}

/// "Only unseen" with its switch, and "Mark all seen", at the right.
fn controls(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    only_unseen: bool,
    tokens: &Tokens,
    asks: &mut Asks,
) {
    let middle = rect.center().y;
    let mark = galley(
        painter,
        view::MARK_ALL,
        theme::regular(SMALL),
        tokens.accent,
    );
    let mut right = rect.right() - PAD;
    let mark_rect = Rect::from_min_max(
        pos2(right - mark.size().x, rect.top()),
        pos2(right, rect.bottom()),
    );
    let mark_click = ui
        .interact(mark_rect, ui.id().with("cd-news-mark-all"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    put(painter, mark_rect.left(), middle, mark);
    if mark_click.clicked() {
        asks.mark_all = true;
    }
    right = mark_rect.left() - 8.0;
    let label = galley(
        painter,
        view::ONLY_UNSEEN,
        theme::regular(SMALL),
        tokens.text_secondary,
    );
    let label_left = right - label.size().x;
    let switch = Rect::from_min_size(
        pos2(label_left - PART_GAP - SWITCH.x, middle - SWITCH.y / 2.0),
        SWITCH,
    );
    let switch_rect =
        Rect::from_min_max(pos2(switch.left(), rect.top()), pos2(right, rect.bottom()));
    let switch_click = ui
        .interact(
            switch_rect,
            ui.id().with("cd-news-only-unseen"),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    super::super::header::paint_switch(painter, switch, only_unseen, tokens);
    put(painter, label_left, middle, label);
    if switch_click.clicked() {
        asks.only_unseen = true;
    }
}

/// The fold arrow: pointing down when open, right when folded.
pub(in crate::plugins::claude_deck) fn chevron(
    painter: &Painter,
    at: egui::Pos2,
    folded: bool,
    colour: Color32,
) {
    let points: [(f32, f32); 3] = if folded {
        [(3.5, 8.0), (6.5, 5.0), (3.5, 2.0)]
    } else {
        [(2.0, 3.5), (5.0, 6.5), (8.0, 3.5)]
    };
    let points = points
        .iter()
        .map(|(x, y)| pos2(at.x + x, at.y + y))
        .collect();
    painter.add(Shape::line(points, Stroke::new(1.4, colour)));
}
