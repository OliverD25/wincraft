//! How the projects look in the list (design section 30): a project's row
//! with its box and the "beta" mark, a thread's row under it, and the row
//! of words that stands in the place of all projects.

use deck_engine::list::spaces::{mark, SpaceLine};
use egui::text::LayoutJob;
use egui::{
    pos2, vec2, Color32, Galley, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind,
    Ui,
};
use std::sync::Arc;

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::find;
use super::super::labels::time_label;
use super::super::marks;
use super::super::model::Mark;
use super::super::parts::click_opens;
use super::super::rows::{self, cut, put, Look};
use super::super::scale::Tips;
use super::super::sizes;
use super::super::window::DeckUi;
use super::super::MarkStyle;
use super::words;

/// Where the mark of a chat's row stands, after the room of a fold arrow.
const LEFT: f32 = 27.0;
const RIGHT: f32 = 10.0;
/// How far a thread stands right of its project.
const UNDER: f32 = 24.0;
const GAP: f32 = 5.0;
const PART_GAP: f32 = 6.0;
const MARK_TOP: f32 = 5.0;
/// The middles of the name and of the line of text under it.
const NAME_MIDDLE: f32 = 11.5;
const TEXT_MIDDLE: f32 = 25.5;
const SIZE: f32 = 13.0;
const SMALL: f32 = 12.0;
/// The least of the name that stays when the time has to go.
const LEAST_NAME: f32 = 40.0;
pub const CUBE: f32 = 16.0;
const BETA_PAD: f32 = 6.0;
const BETA_HEIGHT: f32 = 16.0;

/// A project's icon: a box. Every status mark is round, so the shape alone
/// tells a project.
pub fn cube(painter: &Painter, at: Pos2, size: f32, colour: Color32) {
    let point = |(x, y): (f32, f32)| at + vec2(x, y) * (size / CUBE);
    let stroke = Stroke::new(1.3 * size / CUBE, colour);
    let outline = [
        (8.0, 1.4),
        (14.0, 4.7),
        (14.0, 11.3),
        (8.0, 14.6),
        (2.0, 11.3),
        (2.0, 4.7),
    ];
    painter.add(Shape::closed_line(outline.map(point).to_vec(), stroke));
    let edges = [(2.0, 4.7), (8.0, 8.0), (14.0, 4.7)];
    painter.add(Shape::line(edges.map(point).to_vec(), stroke));
    painter.line_segment([point((8.0, 8.0)), point((8.0, 14.6))], stroke);
}

fn beta_words(painter: &Painter, tokens: &Tokens) -> Arc<Galley> {
    let font = theme::regular(SMALL);
    painter.layout_job(text::job(words::BETA, font, tokens.text_secondary, None))
}

pub fn beta_width(painter: &Painter, tokens: &Tokens) -> f32 {
    beta_words(painter, tokens).size().x + 2.0 * BETA_PAD
}

/// The small outlined "beta" at `left`, around `middle`.
pub fn beta(painter: &Painter, (left, middle): (f32, f32), tokens: &Tokens) {
    let words = beta_words(painter, tokens);
    let size = vec2(words.size().x + 2.0 * BETA_PAD, BETA_HEIGHT);
    let frame = Rect::from_min_size(pos2(left, middle - size.y / 2.0), size);
    let line = theme::line(painter.ctx(), tokens.border);
    painter.rect_stroke(frame, BETA_HEIGHT / 2.0, line, StrokeKind::Inside);
    put(painter, left + BETA_PAD, middle, words);
}

/// One row: draws it, and does what a click on it does. The caller adds
/// its menu.
pub fn row(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    line: &SpaceLine,
    look: &Look,
    state: &mut DeckUi,
) -> Option<Response> {
    let Some(pick) = super::pick_of(line) else {
        says(ui, painter, rect, line.name(), look.tokens);
        return None;
    };
    let id = ui.id().with(("cd-project", line.key()));
    let response = ui.interact(rect, id, Sense::click());
    let selected = state.selected.as_ref() == Some(&pick);
    back(painter, rect, (selected, response.hovered()), look.tokens);
    paint(painter, rect, line, look);
    sizes::picked(ui, rect, selected, &mut state.scroll_to_selected);
    if response.clicked() {
        state.selected = Some(pick);
        if click_opens(ui, &response, look.settings) {
            super::open(line);
        }
    }
    Some(response)
}

fn back(painter: &Painter, rect: Rect, (selected, hovered): (bool, bool), tokens: &Tokens) {
    if selected {
        painter.rect_filled(rect, 0.0, tokens.selection_bg);
        let line = Stroke::new(1.0, tokens.accent);
        painter.rect_stroke(rect, 0.0, line, StrokeKind::Inside);
    } else if hovered {
        painter.rect_filled(rect, 0.0, tokens.hover_bg);
    }
}

fn says(ui: &Ui, painter: &Painter, rect: Rect, words: &str, tokens: &Tokens) {
    let middle = rect.center().y;
    let left = rect.left() + LEFT;
    let grey = tokens.text_secondary;
    cube(painter, pos2(left, middle - CUBE / 2.0), CUBE, grey);
    let left = left + CUBE + GAP;
    let job = text::job(words, theme::regular(SIZE), grey, None);
    let galley = cut(painter, job, rect.right() - RIGHT - left);
    let elided = galley.elided;
    put(painter, left, middle, galley);
    if elided {
        let id = ui.id().with("cd-projects-say");
        ui.interact(rect, id, Sense::hover()).tip(words);
    }
}

/// What a row shows of a project or a thread.
struct Parts<'a> {
    mark: Mark,
    name: &'a str,
    under: String,
    /// A thread's last message; None for a project.
    time: Option<String>,
}

fn paint(painter: &Painter, rect: Rect, line: &SpaceLine, look: &Look) {
    let (tokens, settings) = (look.tokens, look.settings);
    let parts = match line {
        SpaceLine::Space(space) => Parts {
            mark: mark(space.doing),
            name: &space.name,
            under: words::as_of(space.as_of, look.now),
            time: None,
        },
        SpaceLine::Thread(line) => Parts {
            mark: mark(line.thread.doing),
            name: &line.thread.name,
            under: words::thread(line.thread.doing).to_string(),
            time: Some(time_label(line.thread.since, look.now)),
        },
        SpaceLine::Says(_) => return,
    };
    let project = parts.time.is_none();
    let mut x = rect.left() + LEFT + if project { 0.0 } else { UNDER };
    let at = pos2(x, rect.top() + MARK_TOP);
    let style = rows::style(settings);
    let used = marks::paint(painter, at, parts.mark, style, tokens, look.clock);
    if used > 0.0 {
        x += used + GAP;
    }
    let middle = rect.top() + NAME_MIDDLE;
    if project {
        let top = rect.top() + MARK_TOP + (marks::SIZE - CUBE) / 2.0;
        cube(painter, pos2(x, top), CUBE, tokens.text_primary);
        x += CUBE + GAP;
    }
    let mut right = rect.right() - RIGHT;
    if let Some(time) = parts.time.as_deref().filter(|_| settings.time) {
        let font = theme::regular(SMALL);
        let time = painter.layout_job(text::job(time, font, tokens.text_secondary, None));
        let left = right - time.size().x;
        if left - PART_GAP >= x + LEAST_NAME {
            put(painter, left, middle, time);
            right = left - PART_GAP;
        }
    }
    let font = theme::regular(SIZE);
    let name = find::marked(parts.name, font, tokens.text_primary, look.find, tokens);
    let mut after = x;
    if project {
        let beta_room = beta_width(painter, tokens) + PART_GAP;
        let name = cut(painter, name, right - x - beta_room);
        after += put(painter, x, middle, name) + PART_GAP;
        beta(painter, (after, middle), tokens);
        after += beta_room;
    } else {
        after += put(painter, x, middle, cut(painter, name, right - x)) + PART_GAP;
    }
    // The round mark of a thread says "Idle" already.
    let says = project || !matches!(parts.mark, Mark::Idle(_));
    if settings.text_beside() && says && right - after >= LEAST_NAME {
        let style = if project {
            MarkStyle::Shapes
        } else {
            settings.mark
        };
        let under = cut(painter, under(&parts, style, tokens), right - after);
        put(painter, after, middle, under);
    }
    if settings.two_lines() {
        let under = under(&parts, settings.mark, tokens);
        let under = cut(painter, under, rect.right() - RIGHT - x);
        put(painter, x, rect.top() + TEXT_MIDDLE, under);
    }
}

fn under(parts: &Parts, style: MarkStyle, tokens: &Tokens) -> LayoutJob {
    if style == MarkStyle::ShapesAndWords {
        return marks::before(parts.mark, Some(&parts.under), tokens);
    }
    let font = theme::regular(SMALL);
    text::job(&parts.under, font, tokens.text_secondary, None)
}
