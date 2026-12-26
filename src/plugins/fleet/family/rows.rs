//! The sub-sessions in the list: the line "3 more, not in Fleet" under a
//! main chat, the line of the forgotten ones at the end, and under each of
//! them, while it is open, a dashed row with "Add" for each chat.

use egui::{pos2, vec2, Color32, Id, Painter, Rect, Response, Sense, Shape, Stroke, Ui};
use egui::{CursorIcon, StrokeKind};

use deck_engine::list::outside::{ForgottenLine, OutsideLine, Place, SubLine};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::favorites::draw::room as badge_room;
use super::super::find;
use super::super::labels::time_label;
use super::super::marks;
use super::super::model::{Line, Mark};
use super::super::page::select;
use super::super::rows::{self, chevron, cut, put, Look, CHEVRON};
use super::super::scale::Tips;
use super::super::sections;
use super::super::sizes;
use super::super::window::{DeckUi, Pick};
use super::super::MarkStyle;
use super::words;

const LINE: f32 = 24.0;
/// A dashed row with one and with two lines of text, and the space under it.
const CARD: f32 = 26.0;
const CARD_TWO: f32 = 38.0;
const CARD_GAP: f32 = 2.0;
/// The dashed frame starts this far left of the marks of the listed forks.
const CARD_OUT: f32 = 4.0;
const CARD_RIGHT: f32 = 8.0;
const CARD_PAD: f32 = 9.0;
const RADIUS: f32 = 4.0;
/// From the frame's top to where a row of the list would start.
const CARD_TOP: f32 = 2.0;
const NAME_MIDDLE: f32 = 11.5;
const TEXT_MIDDLE: f32 = 25.5;
const MARK_TOP: f32 = 5.0;
const PAD_RIGHT: f32 = 10.0;
const GAP: f32 = 5.0;
const PART_GAP: f32 = 6.0;
const NAME: f32 = 13.0;
const SMALL: f32 = 12.0;
const LEAST_NAME: f32 = 40.0;
pub(super) const BUTTON: f32 = 22.0;
const BUTTON_PAD: f32 = 8.0;

/// The height of one of these lines, its space included.
pub fn height(line: &Line, first: bool, two: bool) -> f32 {
    match line {
        Line::Outside(_) => LINE,
        Line::Forgotten(_) if first => sections::END_LINE,
        Line::Forgotten(_) => sections::END_LINE + sections::END_GAP,
        _ if two => CARD_TWO + CARD_GAP,
        _ => CARD + CARD_GAP,
    }
}

/// Where the mark of a listed fork stands at this place.
fn column(row: Rect, place: &Place) -> f32 {
    row.left() + badge_room(place.badge) + rows::mark_left(place.depth)
}

/// The arrow, the words after it and the words at the right end, which go
/// when both do not fit.
fn fold_line(
    painter: &Painter,
    row: Rect,
    (left, text_left): (f32, f32),
    (label, open): (&str, bool),
    right: Option<(&str, Color32)>,
    tokens: &Tokens,
) {
    let middle = row.center().y;
    let arrow = pos2(left, middle - CHEVRON / 2.0);
    chevron(painter, arrow, !open, tokens.accent);
    let job = |words: &str, colour| text::job(words, theme::regular(SMALL), colour, None);
    let room = row.right() - PAD_RIGHT - text_left;
    let label = cut(painter, job(label, tokens.accent), room);
    let used = put(painter, text_left, middle, label);
    if let Some((words, colour)) = right {
        let words = painter.layout_job(job(words, colour));
        if used + PART_GAP + words.size().x <= room {
            put(
                painter,
                row.right() - PAD_RIGHT - words.size().x,
                middle,
                words,
            );
        }
    }
}

/// What both lines do with the mouse.
fn foldable(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    id: Id,
    (pick, open): (Pick, bool),
    state: &mut DeckUi,
    tokens: &Tokens,
) {
    let response = ui.interact(row, id, Sense::click());
    let selected = state.selected.as_ref() == Some(&pick);
    sections::ground(painter, row, (response.hovered(), selected), tokens);
    sizes::picked(ui, row, selected, &mut state.scroll_to_selected);
    if response.clicked() {
        super::fold(state, &pick, !open);
        state.selected = Some(pick);
    }
}

/// "3 more, not in Fleet", and "1 quiet for 6 days" at the right.
pub fn outside(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    line: &OutsideLine,
    look: &Look,
    state: &mut DeckUi,
) {
    let tokens = look.tokens;
    let id = ui.id().with(("cd-outside", &line.main));
    let pick = Pick::Outside(line.main.clone());
    foldable(ui, painter, row, id, (pick, line.open), state, tokens);
    let lines = row.translate(vec2(badge_room(line.place.badge), 0.0));
    rows::rails(painter, lines, &line.place.rails, tokens.border);
    let mark = column(row, &line.place);
    let left = mark + (marks::SIZE - CHEVRON) / 2.0;
    let quiet = words::quiet(line);
    fold_line(
        painter,
        row,
        (left, mark + marks::SIZE + GAP),
        (&words::more(line.chats), line.open),
        quiet.as_deref().map(|words| (words, tokens.text_secondary)),
        tokens,
    );
}

/// "2 forgotten sub-sessions", with a line above it.
pub fn forgotten(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    line: &ForgottenLine,
    look: &Look,
    state: &mut DeckUi,
) {
    let tokens = look.tokens;
    let id = ui.id().with("cd-forgotten");
    foldable(
        ui,
        painter,
        row,
        id,
        (Pick::Forgotten, line.open),
        state,
        tokens,
    );
    let left = row.left() + sections::PAD;
    fold_line(
        painter,
        row,
        (left, left + CHEVRON + sections::PART_GAP),
        (&words::forgotten(line.chats), line.open),
        Some((words::QUIET, tokens.accent)),
        tokens,
    );
}

/// A small button with a frame: `main` in the accent colour. Where it ends
/// is given.
pub(super) fn button(
    ui: &Ui,
    painter: &Painter,
    (right, middle): (f32, f32),
    (words, main): (&str, bool),
    id: Id,
    tokens: &Tokens,
) -> Response {
    let size = vec2(button_width(painter, words), BUTTON);
    let rect = Rect::from_min_size(pos2(right - size.x, middle - BUTTON / 2.0), size);
    let response = ui.interact(rect, id, Sense::click());
    select::control(&response);
    let (line, colour) = if main {
        (tokens.accent, tokens.accent)
    } else {
        (tokens.border, tokens.text_secondary)
    };
    if response.hovered() {
        painter.rect_filled(rect, RADIUS, tokens.hover_bg);
    }
    let line = theme::line(painter.ctx(), line);
    painter.rect_stroke(rect, RADIUS, line, StrokeKind::Inside);
    let words = painter.layout_job(text::job(words, theme::regular(SMALL), colour, None));
    put(painter, rect.left() + BUTTON_PAD, middle, words);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub(super) fn button_width(painter: &Painter, words: &str) -> f32 {
    let job = text::job(words, theme::regular(SMALL), Color32::PLACEHOLDER, None);
    painter.layout_job(job).size().x + 2.0 * BUTTON_PAD
}

/// The dashed row of one chat. The response is the row's, for its menu;
/// with whether the mouse rests on it and not on "Add".
pub fn sub(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    line: &SubLine,
    look: &Look,
    state: &mut DeckUi,
) -> (Response, bool) {
    let tokens = look.tokens;
    let lines = row.translate(vec2(badge_room(line.place.badge), 0.0));
    rows::rails(painter, lines, &line.place.rails, tokens.border);
    let place = if line.forgotten {
        // They stand as far in as those under a main chat.
        &Place {
            depth: 1,
            ..Place::default()
        }
    } else {
        &line.place
    };
    let card = Rect::from_min_max(
        pos2(column(row, place) - CARD_OUT, row.top()),
        pos2(row.right() - CARD_RIGHT, row.bottom() - CARD_GAP),
    );
    let key = (line.line.chat.id.key(), line.forgotten);
    let response = ui.interact(card, ui.id().with(("cd-sub", key)), Sense::click());
    let pick = Pick::Sub {
        id: key.0.to_string(),
        forgotten: line.forgotten,
    };
    let selected = state.selected.as_ref() == Some(&pick);
    if selected {
        painter.rect_filled(card, RADIUS, tokens.selection_bg);
        let line = Stroke::new(1.0, tokens.accent);
        painter.rect_stroke(card, RADIUS, line, StrokeKind::Inside);
    } else {
        if response.hovered() {
            painter.rect_filled(card, RADIUS, tokens.hover_bg);
        }
        dashed(painter, card, tokens);
    }
    sizes::picked(ui, card, selected, &mut state.scroll_to_selected);
    if response.clicked() {
        state.selected = Some(pick);
    } else if response.middle_clicked() {
        super::super::chat_tabs::open_to_stay(state, key.0);
    }
    let right = card.right() - 7.0;
    let ends = (right, card.center().y);
    let id = ui.id().with(("cd-sub-add", key));
    let add = button(ui, painter, ends, (words::ADD, true), id, tokens);
    let text_right = add.rect.left() - PART_GAP;
    let clicked = add.clicked();
    let on_add = add.contains_pointer();
    add.tip(words::ADD_TIP);
    if clicked {
        super::keep::set(&mut state.saved, key.0, &line.line.chat.title, true);
        state.selected = Some(Pick::Chat(key.0.to_string()));
    }
    words_of(painter, card, text_right, line, look);
    let rests = response.hovered() && !on_add;
    (response, rests)
}

fn dashed(painter: &Painter, card: Rect, tokens: &Tokens) {
    let card = card.shrink(0.5);
    let corners = [
        card.left_top(),
        card.right_top(),
        card.right_bottom(),
        card.left_bottom(),
        card.left_top(),
    ];
    let line = Stroke::new(1.0, tokens.border);
    painter.extend(Shape::dashed_line(&corners, line, 3.0, 3.0));
}

/// The mark, the name, the time and the line of text of a row.
fn words_of(painter: &Painter, card: Rect, right: f32, line: &SubLine, look: &Look) {
    let (tokens, settings) = (look.tokens, look.settings);
    let chat = &line.line.chat;
    let top = card.top() + CARD_TOP;
    let mut x = card.left() + CARD_PAD;
    let at = pos2(x, top + MARK_TOP);
    let used = marks::paint(
        painter,
        at,
        chat.mark,
        rows::style(settings),
        tokens,
        look.clock,
    );
    if used > 0.0 {
        x += used + GAP;
    }
    let middle = top + NAME_MIDDLE;
    let grey = tokens.text_secondary;
    let job = |words: &str| text::job(words, theme::regular(SMALL), grey, None);
    let mut name_right = right;
    if settings.time {
        let time = painter.layout_job(job(&time_label(chat.since, look.now)));
        let left = right - time.size().x;
        if left - PART_GAP >= x + LEAST_NAME {
            put(painter, left, middle, time);
            name_right = left - PART_GAP;
        }
    }
    let name = find::marked(&chat.title, theme::regular(NAME), grey, look.find, tokens);
    let name = cut(painter, name, name_right - x);
    let after = x + put(painter, x, middle, name) + PART_GAP;
    let status = settings.mark == MarkStyle::ShapesAndWords && !line.forgotten;
    let plain = words::text(chat).map(job);
    if settings.two_lines() {
        let text = if status {
            Some(marks::before(chat.mark, chat.text.as_deref(), tokens))
        } else {
            plain
        };
        if let Some(text) = text {
            put(painter, x, top + TEXT_MIDDLE, cut(painter, text, right - x));
        }
    } else if settings.text_beside() && name_right - after >= LEAST_NAME {
        // The round mark says "Idle" already.
        let text = if status && !matches!(chat.mark, Mark::Idle(_)) {
            Some(marks::before(chat.mark, chat.text.as_deref(), tokens))
        } else {
            plain
        };
        if let Some(text) = text {
            put(
                painter,
                after,
                middle,
                cut(painter, text, name_right - after),
            );
        }
    }
}
