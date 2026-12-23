//! The points of one stage, under its track: what is met, what is not, and
//! which of them wait for a task of the user.

use std::sync::Arc;

use egui::{
    pos2, vec2, Color32, Galley, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
};

use crate::core::theme::{self, Tokens};

use super::super::page::{buttons, lines, select};
use super::draw::{fold, Pen, HEADING, RADIUS};
use super::view::{Card, PointRow};
use super::{words, Act, Stop};

const POINTS_PAD: egui::Vec2 = vec2(18.0, 14.0);
const POINT: f32 = 14.0;
const POINT_ROW: f32 = 26.0;
const POINT_LINE: f32 = 20.0;
const POINT_LINES: usize = 4;
const BOX: f32 = 14.0;
const BOX_GAP: f32 = 9.0;

/// Between two texts beside each other.
const GAP: f32 = 8.0;

/// The points of the stage that is picked, or of the current one. `cut`: a
/// card's goal did not fit, so it stands here.
pub fn show(ui: &mut Ui, track: usize, card: &Card, (picked, cut): (bool, bool), pen: &mut Pen) {
    let tokens = pen.tokens;
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let room = width - 2.0 * POINTS_PAD.x;
    let small = |words: &str| {
        let font = theme::regular(lines::SMALL);
        lines::cut(&painter, words, font, tokens.text_secondary, room)
    };
    let note = small(if picked {
        words::YOU_PICKED
    } else {
        words::YOU_ARE
    });
    let title = |room: f32| {
        let words = words::stage(&card.id, &card.name);
        let font = theme::semibold(HEADING);
        fold(&painter, &words, font, tokens.text_primary, (21.0, room, 3))
    };
    let title = title(room);
    let last = title.rows.last().map_or(0.0, |row| row.size.x);
    let beside = last + GAP + note.size().x <= room;
    let mut height = title.size().y + if beside { 0.0 } else { 17.0 };
    let wrapped = |words: &str| {
        let font = theme::regular(lines::SIZE);
        fold(
            &painter,
            words,
            font,
            tokens.text_secondary,
            (18.0, room, 6),
        )
    };
    let mut said = Vec::new();
    if let Some(goal) = card.goal.as_deref().filter(|_| cut) {
        said.push(wrapped(goal));
    }
    if card.points.is_empty() {
        said.push(wrapped(
            card.delivered.as_deref().unwrap_or(words::NO_POINTS),
        ));
    }
    height += said.iter().map(|text| 4.0 + text.size().y).sum::<f32>();
    let rows: Vec<Laid> = card
        .points
        .iter()
        .map(|point| laid(&painter, point, room, tokens))
        .collect();
    if !rows.is_empty() {
        height += 8.0;
    }
    height += rows.iter().map(|row| row.height).sum::<f32>();
    let more = (card.more > 0).then(|| small(&words::more(card.more)));
    height += more.as_ref().map_or(0.0, |more| 6.0 + more.size().y);
    let size = vec2(width, height + 2.0 * POINTS_PAD.y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    painter.rect_filled(rect, RADIUS, tokens.elevated_bg);
    let x = rect.left() + POINTS_PAD.x;
    let mut y = rect.top() + POINTS_PAD.y;
    let end = y + title.size().y;
    select::text(&painter, pos2(x, y), title);
    let note_at = if beside {
        pos2(x + last + GAP, end - note.size().y - 2.0)
    } else {
        pos2(x, end)
    };
    y = if beside { end } else { end + 17.0 };
    select::text(&painter, note_at, note);
    for text in said {
        y += 4.0;
        let next = y + text.size().y;
        select::text(&painter, pos2(x, y), text);
        y = next;
    }
    if !rows.is_empty() {
        y += 8.0;
    }
    for (at, row) in rows.into_iter().enumerate() {
        let next = y + row.height;
        point(ui, pos2(x, y), row, (track, &card.id, at), pen);
        y = next;
    }
    if let Some(more) = more {
        select::text(&painter, pos2(x, y + 6.0), more);
    }
}

/// A point laid out: its words, and what it waits for, beside or under them.
struct Laid {
    words: Arc<Galley>,
    met: bool,
    waits: Option<(u32, bool)>,
    height: f32,
}

fn laid(painter: &Painter, point: &PointRow, room: f32, tokens: &Tokens) -> Laid {
    let room = room - BOX - BOX_GAP;
    let colour = if point.met {
        tokens.text_secondary
    } else {
        tokens.text_primary
    };
    let font = theme::regular(POINT);
    let words = fold(
        painter,
        &point.words,
        font,
        colour,
        (POINT_LINE, room, POINT_LINES),
    );
    let last = words.rows.last().map_or(0.0, |row| row.size.x);
    let waits = point.waits.map(|number| {
        let wide = buttons::link_width(painter, &words::waits(number));
        (number, last + 13.0 + wide <= room)
    });
    let under = matches!(waits, Some((_, false)));
    let height = words.size().y + (POINT_ROW - POINT_LINE) + if under { 17.0 } else { 0.0 };
    Laid {
        words,
        met: point.met,
        waits,
        height,
    }
}

fn point(ui: &Ui, at: Pos2, row: Laid, (track, id, nth): (usize, &str, usize), pen: &mut Pen) {
    let tokens = pen.tokens;
    let painter = ui.painter();
    let gap = (POINT_ROW - POINT_LINE) / 2.0;
    let middle = at.y + POINT_ROW / 2.0;
    let square = Rect::from_min_size(pos2(at.x, middle - BOX / 2.0), vec2(BOX, BOX));
    let line = if row.met {
        tokens.success
    } else {
        tokens.text_secondary
    };
    let line = Stroke::new(1.0, line);
    painter.rect_stroke(square, 3.0, line, StrokeKind::Inside);
    if row.met {
        tick(painter, square.min, tokens.success);
    }
    let x = at.x + BOX + BOX_GAP;
    let last = row.words.rows.last().map_or(0.0, |row| row.size.x);
    let bottom = at.y + gap + row.words.size().y;
    select::text(painter, pos2(x, at.y + gap), row.words);
    if let Some((number, beside)) = row.waits {
        let at = if beside {
            pos2(x + last + 13.0, bottom - POINT_LINE / 2.0)
        } else {
            pos2(x, bottom + 8.0)
        };
        let name = ui.id().with(("fleet-point", track, id, nth));
        let words = words::waits(number);
        let response = buttons::link(ui, (at, false), &words, tokens.warning, name);
        pen.stop(ui, &response, Stop::Point(nth, number), Act::Task(number));
    }
}

/// A check mark in a square of 14: the fonts have none.
pub fn tick(painter: &Painter, corner: Pos2, colour: Color32) {
    let at = |x: f32, y: f32| corner + vec2(x, y);
    let line = vec![at(3.4, 7.2), at(6.0, 9.8), at(10.6, 4.4)];
    painter.add(Shape::line(line, Stroke::new(1.4, colour)));
}
