//! The replies under an unfolded row of the Inbox: the dot of a new one, one
//! or two lines each with the time at the right, and the amber "N earlier
//! replies". A click opens one in place and marks it seen.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Color32, CursorIcon, Galley, Painter, Rect, Sense, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::labels::time_label;
use super::super::marks;
use super::super::news::collect::Item;
use super::super::news::view;
use super::super::rows::{mark_left, put, Look};
use super::super::scale::Tips;
use super::super::sections;
use super::super::sizes;

const SMALL: f32 = 12.0;
const PAD: f32 = 10.0;
/// The "earlier replies" line.
const EARLIER: f32 = 2.0 + LINE + 4.0;
const LINE: f32 = 16.0;
const DOT: f32 = 8.0;
const REPLY_PAD: f32 = 3.0;
const TIME_GAP: f32 = 6.0;
const LINK_GAP: f32 = 4.0;
const ACT_GAP: f32 = 8.0;
const BUTTON_H: f32 = 24.0;
const BUTTON_PAD: f32 = 10.0;

/// Where the text starts: under the chat's name. The dot of a new reply is
/// under the chat's mark.
fn text_left() -> f32 {
    mark_left(0) + marks::SIZE + 5.0
}

/// How a reply shows this frame.
#[derive(Clone, Copy, Default)]
pub(super) struct Shown {
    pub open: bool,
    /// All its lines, not only the first ones.
    pub whole: bool,
    pub selected: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    /// Open it in place, or close it.
    Toggle,
    Whole,
    OpenChat,
}

fn galley(painter: &Painter, words: &str, font: egui::FontId, colour: Color32) -> Arc<Galley> {
    painter.layout_job(text::job(words, font, colour, None))
}

fn cut(mut job: LayoutJob, width: f32, rows: usize) -> LayoutJob {
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        max_rows: rows,
        break_anywhere: rows == 1,
        overflow_character: Some('\u{2026}'),
    };
    job
}

/// The text of an item, laid out: its first lines when closed, its whole
/// reply cut at `LONG_LINES` when open. With the link's words when cut.
fn text_of(
    painter: &Painter,
    item: &Item,
    open: bool,
    whole: bool,
    width: f32,
    tokens: &Tokens,
) -> (Arc<Galley>, Option<String>) {
    let colour = if item.unseen || open {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    if !open {
        let job = text::job(
            &view::short_text(&item.text),
            theme::regular(SMALL),
            colour,
            Some(LINE),
        );
        return (painter.layout_job(cut(job, width, view::SHORT_LINES)), None);
    }
    let job = text::job(item.text.trim(), theme::regular(SMALL), colour, Some(LINE));
    let all = painter.layout_job(cut(job.clone(), width, usize::MAX));
    let (rows, link) = view::cut(all.rows.len(), whole);
    if link.is_none() {
        return (all, None);
    }
    (painter.layout_job(cut(job, width, rows)), link)
}

/// One reply below what the tab drew so far. Open, it has the whole text,
/// "Show all" when that is cut, and "Open the chat".
pub(super) fn show(
    ui: &mut Ui,
    item: &Item,
    shown: Shown,
    look: &Look,
    scroll: &mut bool,
) -> Option<Asked> {
    let tokens = look.tokens;
    let width = ui.available_width();
    let time = galley(
        ui.painter(),
        &time_label(Some(item.at), look.now),
        theme::regular(SMALL),
        tokens.text_secondary,
    );
    let room = width - text_left() - TIME_GAP - time.size().x - PAD;
    let (words, link) = text_of(ui.painter(), item, shown.open, shown.whole, room, tokens);
    let mut high = REPLY_PAD + words.size().y + REPLY_PAD;
    if shown.open {
        high += ACT_GAP + BUTTON_H + REPLY_PAD;
        high += link.as_ref().map_or(0.0, |_| LINK_GAP + LINE);
    }
    let (rect, _) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
    sizes::picked(ui, rect, shown.selected, scroll);
    if !ui.is_rect_visible(rect) {
        return None;
    }
    let painter = ui.painter_at(rect);
    let id = ui.id().with(("cd-reply", &item.key));
    let response = ui.interact(rect, id, Sense::click());
    if shown.open && !shown.selected {
        painter.rect_filled(rect, 0.0, tokens.selection_bg);
    }
    let on = (response.hovered() && !shown.open, shown.selected);
    sections::ground(&painter, rect, on, tokens);
    let top = rect.top() + REPLY_PAD;
    let first = top + LINE / 2.0;
    let new = item.unseen && item.mark.is_none();
    if new {
        let at = pos2(rect.left() + mark_left(0) + marks::SIZE / 2.0, first);
        painter.circle_filled(at, DOT / 2.0, tokens.accent);
    }
    let body = rect.left() + text_left();
    let mut y = top + words.size().y;
    painter.galley(pos2(body, top), words, Color32::PLACEHOLDER);
    put(&painter, rect.right() - PAD - time.size().x, first, time);
    let mut asked = if response.double_clicked() {
        Some(Asked::OpenChat)
    } else {
        response.clicked().then_some(Asked::Toggle)
    };
    if !shown.open {
        if new {
            response.tip(view::NOT_SEEN);
        }
        return asked;
    }
    if let Some(link) = &link {
        y += LINK_GAP;
        let words = galley(&painter, link, theme::regular(SMALL), tokens.accent);
        let hit = Rect::from_min_size(pos2(body, y), vec2(words.size().x, LINE));
        put(&painter, body, hit.center().y, words);
        let click = ui
            .interact(hit, id.with("all"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if click.clicked() {
            asked = Some(Asked::Whole);
        }
        y += LINE;
    }
    y += ACT_GAP;
    let words = galley(
        &painter,
        view::OPEN_CHAT,
        theme::semibold(SMALL),
        tokens.window_bg,
    );
    let size = vec2(words.size().x + 2.0 * BUTTON_PAD, BUTTON_H);
    let button = Rect::from_min_size(pos2(body, y), size);
    let pressed = ui
        .interact(button, id.with("open"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let fill = if pressed.hovered() {
        tokens.accent_hover
    } else {
        tokens.accent
    };
    painter.rect_filled(button, 4.0, fill);
    put(&painter, body + BUTTON_PAD, button.center().y, words);
    let hint = galley(
        &painter,
        view::OPEN_HINT,
        theme::regular(SMALL),
        tokens.text_secondary,
    );
    put(&painter, button.right() + 10.0, button.center().y, hint);
    if pressed.clicked() {
        asked = Some(Asked::OpenChat);
    }
    asked
}

/// "N earlier replies" in amber, under the text of the replies. True when it
/// was clicked: then all of them show.
pub(super) fn earlier(ui: &mut Ui, chat: &str, count: usize, tokens: &Tokens) -> bool {
    let size = vec2(ui.available_width(), EARLIER);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let painter = ui.painter_at(rect);
    let words = galley(
        &painter,
        &view::earlier(count),
        theme::regular(SMALL),
        tokens.accent,
    );
    let at = pos2(rect.left() + text_left(), rect.top() + 2.0);
    let hit = Rect::from_min_size(at, vec2(words.size().x, LINE));
    put(&painter, at.x, hit.center().y, words);
    let id = ui.id().with(("cd-replies-earlier", chat));
    ui.interact(hit, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}
