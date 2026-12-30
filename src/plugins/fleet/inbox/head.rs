//! The line of a part of the Inbox: the fold arrow, its name, and at the
//! right how many chats it has, or "Mark all seen".

use egui::{pos2, vec2, CursorIcon, Rect, Sense, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::rows::{chevron, put, CHEVRON};
use super::super::sections;
use super::super::sizes;
use super::Part;
use deck_engine::view::news::lines::MARK_ALL;

const HEIGHT: f32 = 28.0;
/// Above every part but the first.
const GAP: f32 = 4.0;
const PAD: f32 = 10.0;
const NAME: f32 = 13.0;
const SMALL: f32 = 12.0;
const PART_GAP: f32 = 7.0;
const DOT: f32 = 8.0;

pub(super) struct Head {
    pub part: Part,
    pub chats: usize,
    pub folded: bool,
    pub selected: bool,
    /// Something new is folded away in it.
    pub dot: bool,
    pub first: bool,
}

/// What a click on the line asks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    Turn,
    MarkAll,
}

pub(super) fn line(ui: &mut Ui, head: &Head, tokens: &Tokens, scroll: &mut bool) -> Option<Asked> {
    let gap = if head.first { 0.0 } else { GAP };
    let size = vec2(ui.available_width(), HEIGHT + gap);
    let (whole, _) = ui.allocate_exact_size(size, Sense::hover());
    let rect = Rect::from_min_max(pos2(whole.left(), whole.top() + gap), whole.max);
    sizes::picked(ui, rect, head.selected, scroll);
    if !ui.is_rect_visible(whole) {
        return None;
    }
    let painter = ui.painter_at(whole);
    let id = ui.id().with(("cd-inbox-part", head.part));
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let on = (response.hovered(), head.selected);
    sections::ground(&painter, rect, on, tokens);
    if !head.first {
        sections::group_rule(&painter, rect, tokens);
    }
    let middle = rect.center().y;
    let left = rect.left() + PAD;
    let at = pos2(left, middle - CHEVRON / 2.0);
    chevron(&painter, at, head.folded, tokens.text_secondary);
    let (font, colour) = match head.part {
        Part::Older => (theme::regular(NAME), tokens.text_secondary),
        _ => (theme::semibold(NAME), tokens.text_primary),
    };
    let name = painter.layout_job(text::job(head.part.name(), font, colour, None));
    let name_end = left + CHEVRON + PART_GAP + name.size().x;
    put(&painter, left + CHEVRON + PART_GAP, middle, name);
    let right = rect.right() - PAD;
    let small = |words: &str, colour| {
        painter.layout_job(text::job(words, theme::regular(SMALL), colour, None))
    };
    let mut asked = response.clicked().then_some(Asked::Turn);
    if head.part == Part::Replies && !head.folded {
        let words = small(MARK_ALL, tokens.accent);
        let left = right - words.size().x;
        if left < name_end + PART_GAP {
            return asked;
        }
        let hit = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
        put(&painter, left, middle, words);
        let mark = ui
            .interact(hit, id.with("mark-all"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if mark.clicked() {
            asked = Some(Asked::MarkAll);
        }
        return asked;
    }
    let count = small(&head.chats.to_string(), tokens.text_secondary);
    let left = right - count.size().x;
    put(&painter, left, middle, count);
    if head.dot {
        let at = pos2(left - PART_GAP - DOT / 2.0, middle);
        painter.circle_filled(at, DOT / 2.0, tokens.accent);
    }
    asked
}
