//! The list of the Tasks page: what waits for the user in the project, how
//! old the list is, the task to continue, and every task as a row.

use egui::{pos2, vec2, Rect, Sense, StrokeKind, Ui};

use crate::core::theme;

use super::super::super::scale::Tips;
use super::super::super::tasks::order::{self, Order};
use super::super::super::tasks::progress;
use super::super::super::tasks::steps::Body;
use super::super::buttons::{self, Button, Kind};
use super::super::{lines, rows, select, words as page_words};
use super::act::Act;
use super::{mark, remark, small, words, DeckUi, Face, Shown, Stop, WalkUi};

const GAP: f32 = 8.0;
/// The least room between the heading and what stands at its right.
const APART: f32 = 16.0;
const CARD_PAD: egui::Vec2 = vec2(14.0, 10.0);
const CARD_TITLE: f32 = 20.0;
const CARD_LINE: f32 = 17.0;
/// With less room beside its button the words of the card go over it.
const CARD_WORDS: f32 = 150.0;

/// The task to continue, as its card says it.
struct Continue {
    number: u32,
    title: String,
    place: Option<String>,
}

pub(super) fn show(ui: &mut Ui, shown: &Shown, face: &Face, state: &mut DeckUi) -> Option<Act> {
    let next = to_continue(shown, face, state);
    let walk = &mut state.page.walk;
    walk.stops.clear();
    if shown.chat {
        walk.stops.push(Stop::Check);
    }
    walk.stops.extend(next.iter().map(|_| Stop::Continue));
    let numbers = shown.rows.iter().map(|row| Stop::Row(row.number));
    walk.stops.extend(numbers);
    if !walk.at.as_ref().is_some_and(|at| walk.stops.contains(at)) {
        let first = walk.stops.iter().find(|stop| **stop != Stop::Check);
        walk.at = first.cloned();
    }
    // In a scope: it takes one line or more, and the ids of what follows
    // must not change with that.
    let mut act = ui.scope(|ui| head(ui, shown, face, walk)).inner;
    if shown.rows.is_empty() {
        small(ui, page_words::NO_TASKS, face.tokens);
        return act;
    }
    if order(ui, shown, state.tasks.order, face) {
        act = Some(Act::Order);
    }
    let walk = &mut state.page.walk;
    if let Some(next) = next {
        ui.add_space(14.0);
        if card(ui, &next, face, walk) {
            act = Some(Act::Open(next.number));
        }
    }
    ui.add_space(10.0);
    let column = rows::time_column(ui.painter(), &shown.rows);
    for task in &shown.rows {
        let size = vec2(ui.available_width(), rows::ROW);
        let row = Rect::from_min_size(ui.cursor().min, size);
        let picked = walk.at == Some(Stop::Row(task.number));
        let remarks = picked || ui.rect_contains_pointer(row);
        let free = if remarks { remark::ROOM } else { 0.0 };
        let (response, side) = rows::task(ui, task, column, free, face.tokens);
        if remarks {
            let at = (side - 8.0, response.rect.center().y);
            let of = (task.number, None);
            act = remark::icon(ui, at, of, walk, face.tokens).or(act);
        }
        mark(ui, response.rect, &Stop::Row(task.number), face, walk);
        if response.clicked() {
            act = Some(Act::Open(task.number));
        }
    }
    act
}

/// How many tasks are ready and wait, and at the right the button with
/// their order; whether it was clicked.
fn order(ui: &mut Ui, shown: &Shown, now: Order, face: &Face) -> bool {
    let words = page_words::split(&shown.rows);
    if shown.rows.len() < 2 {
        small(ui, &words, face.tokens);
        return false;
    }
    let button = Button::small(now.label(), order::SWITCH_KEY);
    let wide = button.size(ui.painter()).x;
    let size = vec2(ui.available_width(), buttons::SMALL_HEIGHT);
    let line = ui.allocate_exact_size(size, Sense::hover()).0;
    let painter = ui.painter().clone();
    let font = theme::regular(lines::SMALL);
    let room = line.width() - wide - GAP;
    let words = lines::cut(&painter, &words, font, face.tokens.text_secondary, room);
    let y = line.center().y - words.size().y / 2.0;
    select::text(&painter, pos2(line.left(), y), words);
    let at = pos2(line.right() - wide, line.top());
    let button = button.put(ui, at, ui.id().with("fleet-order"), face.tokens);
    button.tip(now.explain()).clicked()
}

fn to_continue(shown: &Shown, face: &Face, state: &mut DeckUi) -> Option<Continue> {
    let number = state.tasks.continues(&shown.project)?;
    let row = shown.rows.iter().find(|row| row.number == number)?;
    let body = state.tasks.body(&shown.project, number)?;
    let walk = state.tasks.walk(&shown.project.path, number);
    let counts = progress::counts(&body, walk);
    let place = progress::current(&body, walk).map(|step| {
        let last = walk.map_or(0, |walk| walk.last);
        let at = place_of(&body, &step.key);
        words::at_step(at, counts.total, last, face.look.now)
    });
    Some(Continue {
        number,
        title: format!("{} {}", words::CONTINUE, row.words),
        place,
    })
}

/// The place of a step in its task, from 1, as `progress::counts` counts:
/// "1-4" is four steps.
fn place_of(body: &Body, key: &str) -> usize {
    let before = body.steps().take_while(|step| step.key != key);
    before.map(|step| steps_in(&step.label)).sum::<usize>() + 1
}

fn steps_in(label: &str) -> usize {
    let number = |part: &str| part.trim().parse::<usize>().ok();
    let ends = label.split_once(['-', '\u{2013}']);
    let ends = ends.and_then(|(from, to)| Some((number(from)?, number(to)?)));
    ends.map_or(1, |(from, to)| (to + 1).saturating_sub(from).max(1))
}

/// The heading, and at its right, or under it where there is no room, how
/// old the list is with the icon and the button.
fn head(ui: &mut Ui, shown: &Shown, face: &Face, walk: &mut WalkUi) -> Option<Act> {
    let tokens = face.tokens;
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let now = face.look.now;
    let ages = [
        words::since(shown.project.modified, now).map(|age| format!("Changed {age}")),
        shown
            .project
            .checked
            .as_deref()
            .and_then(|written| words::checked(written, now)),
    ];
    let ages: Vec<String> = ages.into_iter().flatten().collect();
    let ages = match ages.join(" \u{b7} ") {
        // "checked" starts the line when the change is not known.
        words if words.starts_with('c') => words.replacen('c', "C", 1),
        words => words,
    };
    let font = theme::regular(lines::SMALL);
    let ages = lines::cut(&painter, &ages, font, tokens.text_secondary, width);
    let check = Button::small(words::CHECK, "");
    let tools = buttons::SMALL_HEIGHT + GAP + check.size(&painter).x;
    let side = ages.size().x + GAP + tools;
    let heading = page_words::tasks(&shown.project.name, &shown.rows);
    let title = |width: f32| {
        let font = theme::semibold(lines::SIZE);
        lines::cut(&painter, &heading, font, tokens.text_primary, width)
    };
    let mut line = |height: f32| {
        let size = vec2(width, height);
        ui.allocate_exact_size(size, Sense::hover()).0
    };
    let first = line(buttons::SMALL_HEIGHT);
    let whole = title(width);
    let beside = whole.size().x + APART + side <= width;
    let put = |galley: std::sync::Arc<egui::Galley>, x: f32, rect: Rect| {
        let at = pos2(x, rect.center().y - galley.size().y / 2.0);
        select::text(&painter, at, galley);
    };
    put(whole, first.left(), first);
    let at = if beside {
        let x = first.right() - side;
        let after = x + ages.size().x + GAP;
        put(ages, x, first);
        pos2(after, first.top())
    } else {
        let second = line(buttons::SMALL_HEIGHT);
        let after = second.left() + ages.size().x + GAP;
        let fits = side <= width;
        put(ages, second.left(), second);
        if fits {
            pos2(after, second.top())
        } else {
            line(buttons::SMALL_HEIGHT).min
        }
    };
    let mut act = None;
    let look = (face.reading, face.look.clock);
    if buttons::refresh(ui, at, look, tokens).clicked() {
        act = Some(Act::Read);
    }
    let at = at + vec2(buttons::SMALL_HEIGHT + GAP, 0.0);
    let id = ui.id().with("fleet-check");
    let response = ui
        .add_enabled_ui(shown.chat, |ui| check.put(ui, at, id, tokens))
        .inner;
    mark(ui, response.rect, &Stop::Check, face, walk);
    if response.clicked() {
        act = Some(Act::Check);
    }
    response
        .tip(words::CHECK_TIP)
        .on_disabled_hover_text(words::NO_CHAT_TIP);
    act
}

/// The card with the task to continue; whether it was clicked.
fn card(ui: &mut Ui, next: &Continue, face: &Face, walk: &mut WalkUi) -> bool {
    let tokens = face.tokens;
    let button = Button::new(words::CONTINUE, words::ENTER, Kind::Main);
    let wide = button.size(ui.painter()).x;
    let width = ui.available_width() - 2.0 * CARD_PAD.x;
    let over = width - wide - 12.0 < CARD_WORDS;
    let mut height = 2.0 * CARD_PAD.y + CARD_TITLE + CARD_LINE;
    if over {
        height += CARD_PAD.y + buttons::HEIGHT;
    }
    let size = vec2(ui.available_width(), height);
    let (rect, whole) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter().clone();
    let radius = 6.0;
    painter.rect_filled(rect, radius, tokens.accent_tint);
    let line = theme::line(ui.ctx(), tokens.accent);
    painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
    let at = if over {
        pos2(
            rect.left() + CARD_PAD.x,
            rect.bottom() - CARD_PAD.y - buttons::HEIGHT,
        )
    } else {
        pos2(
            rect.right() - CARD_PAD.x - wide,
            rect.center().y - buttons::HEIGHT / 2.0,
        )
    };
    let pressed = button.put(ui, at, ui.id().with("fleet-continue"), tokens);
    let left = rect.min + CARD_PAD;
    let room = if over { width } else { width - wide - 12.0 };
    let put = |words: &str, font, colour, top: f32, height: f32| {
        let words = lines::cut(&painter, words, font, colour, room);
        let y = left.y + top + (height - words.size().y) / 2.0;
        select::text(&painter, pos2(left.x, y), words);
    };
    let font = theme::semibold(14.0);
    put(&next.title, font, tokens.text_primary, 0.0, CARD_TITLE);
    if let Some(place) = &next.place {
        let font = theme::regular(lines::SMALL);
        put(place, font, tokens.text_secondary, CARD_TITLE, CARD_LINE);
    }
    mark(ui, rect, &Stop::Continue, face, walk);
    whole.clicked() || pressed.clicked()
}

#[cfg(test)]
mod tests {
    use super::steps_in;

    #[test]
    fn a_range_counts_as_its_steps() {
        let counted = ["9", "1-4", "1\u{2013}3", "", "2a", "4-1"].map(steps_in);
        assert_eq!(counted, [1, 4, 3, 1, 1, 1]);
    }
}
