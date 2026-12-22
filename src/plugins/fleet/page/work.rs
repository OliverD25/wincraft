//! The wide column of the page: the question or the state, the steps the
//! session keeps for itself, and the user's open tasks in its project.
//! Nothing is answered from here: it opens the chat.

use deck_engine::agent::session::StepState;
use egui::{pos2, vec2, Color32, CursorIcon, Painter, Rect, Sense, Shape, Stroke, StrokeKind, Ui};

use crate::core::theme::{self, Tokens};

use super::super::marks;
use super::super::model::Mark;
use super::super::tasks;
use super::lines::{self, section};
use super::view::{done, Plan, Task, Tasks, View};
use super::{words, Act, Control, PageUi};

const BIG: f32 = 18.0;
const TEXT: f32 = 14.0;
const ROW: f32 = 30.0;
const MARK: f32 = 14.0;
const MARK_GAP: f32 = 8.0;
const BUTTON: f32 = 26.0;
const BUTTON_PAD: f32 = 14.0;
/// The least width of the column with the times.
const TIME: f32 = 46.0;
/// The tasks shown where there is no room for all.
const FEW: usize = 5;
/// The most lines of the question, and of a reply.
const ASKS_ROWS: usize = 8;
const SAID_ROWS: usize = 4;
/// Kept free under the tasks when they are all shown.
const FOOT: f32 = 24.0;

/// Draws the column. `height` is the room it has; None when the page
/// scrolls anyway, so only the first tasks show.
pub(super) fn show(
    ui: &mut Ui,
    view: &View,
    height: Option<f32>,
    tokens: &Tokens,
    page: &mut PageUi,
) -> Option<Act> {
    let top = ui.cursor().top();
    let mut controls = Vec::new();
    let mut act = state(ui, view, tokens, page, &mut controls);
    plan(ui, &view.plan, tokens);
    let used = ui.cursor().top() - top;
    let room = height.map(|height| height - used - FOOT);
    act = your_tasks(ui, &view.tasks, room, tokens, page, &mut controls).or(act);
    page.controls = controls;
    act
}

fn state(
    ui: &mut Ui,
    view: &View,
    tokens: &Tokens,
    page: &mut PageUi,
    controls: &mut Vec<Control>,
) -> Option<Act> {
    let colour = match view.mark {
        Mark::Idle(_) | Mark::Stopped | Mark::Unknown => tokens.text_secondary,
        mark => marks::colour(mark, tokens),
    };
    section(ui, true, &view.state, colour, tokens);
    if let Some(text) = &view.text {
        let (size, line, rows) = if view.asks {
            (BIG, 26.0, ASKS_ROWS)
        } else {
            (TEXT, 20.0, SAID_ROWS)
        };
        let font = theme::regular(size);
        lines::wrapped(ui, text.trim(), font, tokens.text_primary, (line, rows));
        ui.add_space(12.0);
    }
    controls.push(Control::Open);
    open_button(ui, view.asks, tokens, page).then_some(Act::Open)
}

/// "Open the chat  Enter", filled while the chat waits for the user.
fn open_button(ui: &mut Ui, asks: bool, tokens: &Tokens, page: &mut PageUi) -> bool {
    let colour = if asks {
        tokens.window_bg
    } else {
        tokens.text_primary
    };
    let painter = ui.painter().clone();
    let label = |words: &str, font, colour| lines::cut(&painter, words, font, colour, 400.0);
    let open = label(words::OPEN, theme::semibold(lines::SIZE), colour);
    let key = label(
        words::OPEN_KEY,
        theme::regular(lines::SMALL),
        colour.gamma_multiply(0.75),
    );
    let width = 2.0 * BUTTON_PAD + open.size().x + 8.0 + key.size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(width, BUTTON), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let radius = tokens.radius_row;
    if asks {
        let fill = if response.hovered() {
            tokens.accent_hover
        } else {
            tokens.accent
        };
        painter.rect_filled(rect, radius, fill);
    } else {
        if response.hovered() {
            painter.rect_filled(rect, radius, tokens.hover_bg);
        }
        let line = theme::line(ui.ctx(), tokens.border);
        painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
    }
    let middle = rect.center().y;
    let x = rect.left() + BUTTON_PAD;
    let after = x + open.size().x + 8.0;
    let top = middle - open.size().y / 2.0;
    painter.galley(pos2(x, top), open, Color32::PLACEHOLDER);
    let top = middle - key.size().y / 2.0;
    painter.galley(pos2(after, top), key, Color32::PLACEHOLDER);
    ring(ui, rect, &Control::Open, tokens, page);
    response.clicked()
}

/// The keyboard's mark on a control, and the scroll that brings it in view.
fn ring(ui: &Ui, rect: Rect, control: &Control, tokens: &Tokens, page: &mut PageUi) {
    if page.control.as_ref() != Some(control) {
        return;
    }
    if std::mem::take(&mut page.scroll_to_control) {
        ui.scroll_to_rect(rect.expand(8.0), None);
    }
    if page.focused {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            6.0,
            theme::stroke(ui.ctx(), 2.0, tokens.focus_ring),
            StrokeKind::Outside,
        );
    }
}

/// What a row starts with.
#[derive(Clone, Copy)]
enum Sign {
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

/// A sign, words cut at what the side words leave free, and the side words.
fn row(
    ui: &Ui,
    rect: Rect,
    (mark, colour): (Sign, Color32),
    words: &str,
    side: &str,
    tokens: &Tokens,
) -> bool {
    let painter = ui.painter();
    sign(painter, rect, mark, tokens);
    let font = theme::regular(lines::SMALL);
    let side = lines::cut(
        painter,
        side,
        font,
        tokens.text_secondary,
        rect.width() * 0.4,
    );
    let x = rect.left() + MARK + MARK_GAP;
    let side_x = rect.right() - side.size().x;
    let words = lines::cut(
        painter,
        words,
        theme::regular(TEXT),
        colour,
        side_x - 12.0 - x,
    );
    let top = |height: f32| rect.center().y - height / 2.0;
    let elided = words.elided;
    let (at, side_at) = (
        pos2(x, top(words.size().y)),
        pos2(side_x, top(side.size().y)),
    );
    painter.galley(at, words, Color32::PLACEHOLDER);
    painter.galley(side_at, side, Color32::PLACEHOLDER);
    elided
}

fn said(ui: &mut Ui, words: &str, tokens: &Tokens) {
    let font = theme::regular(lines::SMALL);
    lines::wrapped(ui, words, font, tokens.text_secondary, (17.0, 3));
}

fn plan(ui: &mut Ui, plan: &Plan, tokens: &Tokens) {
    let steps = match plan {
        Plan::Steps(steps) => steps,
        Plan::Words(words) => {
            section(ui, false, words::PLAN, tokens.text_primary, tokens);
            return said(ui, words, tokens);
        }
    };
    let heading = words::plan(done(steps), steps.len());
    section(ui, false, &heading, tokens.text_primary, tokens);
    for step in steps {
        let size = vec2(ui.available_width(), ROW);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let (mark, colour, side) = match step.state {
            StepState::Done => (Sign::Tick, tokens.text_secondary, ""),
            StepState::Now => (Sign::Full, tokens.text_primary, words::NOW),
            StepState::Next => (Sign::Hollow, tokens.text_primary, ""),
        };
        if row(ui, rect, (mark, colour), &step.text, side, tokens) {
            response.on_hover_text(&step.text);
        }
    }
}

/// How many tasks show: all where there is room for them.
pub(super) fn fits(tasks: usize, room: Option<f32>, head: f32) -> usize {
    let all = room.is_some_and(|room| head + tasks as f32 * ROW <= room);
    if all || tasks <= FEW {
        tasks
    } else {
        FEW
    }
}

fn your_tasks(
    ui: &mut Ui,
    tasks: &Tasks,
    room: Option<f32>,
    tokens: &Tokens,
    page: &mut PageUi,
    controls: &mut Vec<Control>,
) -> Option<Act> {
    let top = ui.cursor().top();
    let heading = words::tasks(&tasks.project, &tasks.rows);
    section(ui, false, &heading, tokens.text_primary, tokens);
    if tasks.rows.is_empty() {
        let words = if tasks.reading {
            tasks::READING
        } else {
            words::NO_TASKS
        };
        said(ui, words, tokens);
        return None;
    }
    said(ui, &words::split(&tasks.rows), tokens);
    ui.add_space(4.0);
    let column = time_column(ui.painter(), &tasks.rows);
    let shown = fits(tasks.rows.len(), room, ui.cursor().top() - top);
    let mut act = None;
    for task in &tasks.rows[..shown] {
        controls.push(Control::Task(task.number));
        if task_row(ui, task, column, tokens, page) {
            act = Some(Act::Task(task.line));
        }
    }
    if shown < tasks.rows.len() {
        controls.push(Control::ShowAll);
        if show_all(ui, tokens, page) {
            act = Some(Act::ShowAll);
        }
    }
    act
}

/// The words of the time column: a dash where the task has no time.
fn time_words(task: &Task) -> String {
    task.minutes
        .map_or_else(|| words::NO_TIME.to_string(), words::minutes)
}

/// How wide the times at the right are; None when no task has one.
fn time_column(painter: &Painter, tasks: &[Task]) -> Option<f32> {
    tasks.iter().find(|task| task.minutes.is_some())?;
    let wide = |task: &Task| {
        let font = theme::regular(lines::SMALL);
        lines::cut(
            painter,
            &time_words(task),
            font,
            Color32::PLACEHOLDER,
            200.0,
        )
        .size()
        .x
    };
    Some(tasks.iter().map(wide).fold(TIME, f32::max))
}

fn task_row(
    ui: &mut Ui,
    task: &Task,
    column: Option<f32>,
    tokens: &Tokens,
    page: &mut PageUi,
) -> bool {
    let size = vec2(ui.available_width(), ROW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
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
        let at = pos2(
            rect.right() - time.size().x,
            rect.center().y - time.size().y / 2.0,
        );
        ui.painter().galley(at, time, Color32::PLACEHOLDER);
        room.max.x -= column + MARK_GAP;
    }
    let elided = row(ui, room, look, &task.words, &task.side, tokens);
    ring(ui, rect, &Control::Task(task.number), tokens, page);
    let clicked = response.clicked();
    if elided {
        response.on_hover_text(&task.words);
    }
    clicked
}

fn show_all(ui: &mut Ui, tokens: &Tokens, page: &mut PageUi) -> bool {
    let font = theme::regular(lines::SMALL);
    let words = lines::cut(ui.painter(), words::SHOW_ALL, font, tokens.accent, 400.0);
    ui.add_space(4.0);
    let (rect, response) = ui.allocate_exact_size(vec2(words.size().x, 20.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let at = pos2(rect.left(), rect.center().y - words.size().y / 2.0);
    let under = at.y + words.size().y;
    ui.painter().galley(at, words, Color32::PLACEHOLDER);
    if response.hovered() {
        let line = theme::line(ui.ctx(), tokens.accent);
        ui.painter().hline(rect.x_range(), under, line);
    }
    ring(ui, rect, &Control::ShowAll, tokens, page);
    response.clicked()
}
