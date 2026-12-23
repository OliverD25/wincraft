//! The rows of the page: a sign, words that are cut, and small words at the
//! right. A task's row also has the user's way through it, "4 of 9" with a
//! short bar, and its time. The Stats page and the Tasks page draw it.

use egui::{pos2, vec2, Color32, CursorIcon, Painter, Rect, Response, Sense, Shape, Stroke, Ui};

use crate::core::theme::{self, Tokens};

use super::super::scale::Tips;
use super::super::tasks::progress::Counts;
use super::lines;
use super::select;
use super::view::Task;
use super::words;

pub const ROW: f32 = 30.0;
const TEXT: f32 = 14.0;
const MARK: f32 = 14.0;
const MARK_GAP: f32 = 8.0;
/// The least width of the column with the times.
const TIME: f32 = 46.0;
/// The bar of the user's way through a task.
const BAR: egui::Vec2 = vec2(52.0, 4.0);
/// The least room its title keeps; the bar goes first, then "4 of 9".
const TITLE: f32 = 120.0;

/// What a row starts with.
#[derive(Clone, Copy)]
pub enum Sign {
    Tick,
    Full,
    Hollow,
}

fn sign(painter: &Painter, rect: Rect, sign: Sign, tokens: &Tokens) {
    // The letters' own middle is a little under the line's.
    let centre = pos2(rect.left() + MARK / 2.0, rect.center().y + 1.5);
    match sign {
        Sign::Tick => {
            let at = |x: f32, y: f32| centre + vec2(x - 7.0, y - 7.0);
            let tick = vec![at(3.0, 7.4), at(5.6, 10.0), at(11.0, 4.4)];
            painter.add(Shape::line(tick, Stroke::new(1.7, tokens.success)));
        }
        Sign::Full => {
            painter.circle_filled(centre, 4.0, tokens.info);
        }
        Sign::Hollow => {
            painter.circle_stroke(centre, 4.0, Stroke::new(1.3, tokens.text_secondary));
        }
    }
}

/// A sign, words cut at what the side words leave free, the way through
/// it, and the side words with `free` room before them. Whether the words
/// were cut, and where the side words start.
pub fn row(
    ui: &Ui,
    rect: Rect,
    (mark, colour): (Sign, Color32),
    (words, begun, side): (&str, Option<Counts>, &str),
    free: f32,
    tokens: &Tokens,
) -> (bool, f32) {
    let painter = ui.painter();
    sign(painter, rect, mark, tokens);
    let small = |words: &str, width: f32| {
        let font = theme::regular(lines::SMALL);
        lines::cut(painter, words, font, tokens.text_secondary, width)
    };
    let side = small(side, rect.width() * 0.4);
    let x = rect.left() + MARK + MARK_GAP;
    let side_x = rect.right() - side.size().x;
    let mut room = side_x - 12.0 - free - x;
    let way = begun.map(|counts| small(&words::of(counts), 80.0));
    let way = way.filter(|way| room - way.size().x - MARK_GAP >= TITLE);
    let mut bar = false;
    if let Some(way) = &way {
        room -= way.size().x + MARK_GAP;
        bar = room - BAR.x - 2.0 * MARK_GAP >= TITLE;
        if bar {
            room -= BAR.x + 2.0 * MARK_GAP;
        }
    }
    let words = lines::cut(painter, words, theme::regular(TEXT), colour, room);
    let top = |height: f32| rect.center().y - height / 2.0;
    let elided = words.elided;
    let mut after = x + words.size().x + MARK_GAP;
    select::text(painter, pos2(x, top(words.size().y)), words);
    if let (Some(way), Some(counts)) = (way, begun) {
        let wide = way.size().x;
        painter.galley(pos2(after, top(way.size().y)), way, Color32::PLACEHOLDER);
        after += wide + 2.0 * MARK_GAP;
        if bar {
            let at = pos2(after, rect.center().y - BAR.y / 2.0 + 0.5);
            through(painter, Rect::from_min_size(at, BAR), counts, tokens);
        }
    }
    let at = pos2(side_x, top(side.size().y));
    painter.galley(at, side, Color32::PLACEHOLDER);
    (elided, side_x)
}

/// The bar of a task: done in green, then what looks wrong.
pub fn through(painter: &Painter, rect: Rect, counts: Counts, tokens: &Tokens) {
    let part = |steps: usize| steps as f32 / counts.total.max(1) as f32;
    let done = part(counts.done);
    let mut pieces = Vec::new();
    if counts.done > 0 {
        pieces.push((0.0, done, tokens.success));
    }
    if counts.wrong > 0 {
        pieces.push((done, done + part(counts.wrong), tokens.warning));
    }
    lines::bar(painter, rect, 2, lines::faint(tokens, 0.2), &pieces);
}

/// The words of the time column: a dash where the task has no time.
fn time_words(task: &Task) -> String {
    task.minutes
        .map_or_else(|| words::NO_TIME.to_string(), words::minutes)
}

/// How wide the times at the right are; None when no task has one.
pub fn time_column(painter: &Painter, tasks: &[Task]) -> Option<f32> {
    tasks.iter().find(|task| task.minutes.is_some())?;
    let wide = |task: &Task| {
        let font = theme::regular(lines::SMALL);
        let words = time_words(task);
        let words = lines::cut(painter, &words, font, Color32::PLACEHOLDER, 200.0);
        words.size().x
    };
    Some(tasks.iter().map(wide).fold(TIME, f32::max))
}

/// A task's row, to be clicked, with `free` room before the words at its
/// right. Also where these words start.
pub fn task(
    ui: &mut Ui,
    task: &Task,
    column: Option<f32>,
    free: f32,
    tokens: &Tokens,
) -> (Response, f32) {
    let size = vec2(ui.available_width(), ROW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.contains_pointer() {
        let back = rect.expand2(vec2(6.0, 0.0));
        ui.painter().rect_filled(back, 4.0, tokens.hover_bg);
    }
    let look = if task.ready {
        (Sign::Full, tokens.accent)
    } else {
        (Sign::Hollow, tokens.text_secondary)
    };
    let mut room = rect;
    if let Some(column) = column {
        let colour = if task.ready && task.minutes.is_some() {
            tokens.text_primary
        } else {
            tokens.text_secondary
        };
        let font = theme::regular(lines::SMALL);
        let time = lines::cut(ui.painter(), &time_words(task), font, colour, column);
        let at = rect.right_center() - vec2(time.size().x, time.size().y / 2.0);
        ui.painter().galley(at, time, Color32::PLACEHOLDER);
        room.max.x -= column + MARK_GAP;
    }
    let words = (task.words.as_str(), task.begun, task.side.as_str());
    let (elided, side) = row(ui, room, look, words, free, tokens);
    if elided && response.hovered() {
        response.clone().tip(&task.words);
    }
    (response, side)
}
