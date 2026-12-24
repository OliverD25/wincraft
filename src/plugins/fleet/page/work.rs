//! The wide column of the page: the question or the state, the steps the
//! session keeps for itself, and the user's open tasks in its project.
//! Nothing is answered from here: it opens the chat.

use std::sync::Arc;

use deck_engine::agent::session::StepState;
use egui::{pos2, vec2, Color32, CursorIcon, Galley, Rect, Sense, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};

use super::super::marks;
use super::super::model::Mark;
use super::super::rows::Look;
use super::super::scale::Tips;
use super::super::sizes;
use super::super::tasks;
use super::buttons::{self, Button, Kind};
use super::lines::{self, section};
use super::rows::{self, Sign, ROW};
use super::select;
use super::view::{done, Plan, Tasks, View};
use super::{walk, words, Act, Control, PageUi};

/// The line with the branch, the branch mark before it, its copy icon, and
/// the least room of the branch before the model is left out.
const PLACE: f32 = 20.0;
const MARK: f32 = 14.0;
const MARK_GAP: f32 = 5.0;
const COPY: f32 = 12.0;
const COPY_GAP: f32 = 6.0;
const LEAST_BRANCH: f32 = 90.0;
const BIG: f32 = 18.0;
const TEXT: f32 = 14.0;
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
    (look, reading): (&Look, bool),
    page: &mut PageUi,
) -> Option<Act> {
    let tokens = look.tokens;
    let top = ui.cursor().top();
    let mut controls = Vec::new();
    let mut act = state(ui, view, tokens, page, &mut controls);
    plan(ui, &view.plan, tokens);
    let used = ui.cursor().top() - top;
    let room = height.map(|height| height - used - FOOT);
    act = your_tasks(ui, &view.tasks, room, (look, reading), page, &mut controls).or(act);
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
    let act = place(ui, view, tokens, page, controls);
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
    let open = open_button(ui, view.asks, tokens, page);
    open.then_some(Act::Open).or(act)
}

/// What stands after the branch: the model and the link to the project's
/// Notion desk.
struct After {
    model: Option<Arc<Galley>>,
    link: Option<Arc<Galley>>,
    dot: f32,
}

impl After {
    fn width(&self) -> f32 {
        let model = self.model.as_ref().map(|model| model.size().x);
        let link = self.link.as_ref().map(|link| lines::link_width(link));
        let parts = model.into_iter().chain(link);
        parts.map(|width| self.dot + width).sum()
    }
}

/// "feat/stripe \u{b7} Opus 5.6 \u{b7} Notion: Open the desk" under the state.
/// A click on the branch copies it. With less room the link gets shorter,
/// then the branch is cut, then the model goes; the link stays whole.
fn place(
    ui: &mut Ui,
    view: &View,
    tokens: &Tokens,
    page: &mut PageUi,
    controls: &mut Vec<Control>,
) -> Option<Act> {
    if view.branch.is_none() && view.model.is_none() && view.desk.is_none() {
        return None;
    }
    let size = vec2(ui.available_width(), PLACE);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.add_space(8.0);
    let middle = rect.center().y;
    let lay = |words: &str, colour: Color32, width: f32| {
        let font = theme::regular(lines::SIZE);
        lines::cut(ui.painter(), words, font, colour, width)
    };
    let grey = tokens.text_secondary;
    let dot = lay(" \u{b7} ", grey, rect.width());
    let copied = page.copied.as_ref();
    let copied = copied.filter(|(copied, _)| Some(copied) == view.branch.as_ref());
    let copied = walk::still_copied(ui, copied.map(|(_, at)| *at), page.at);
    let said = copied.then(|| lay(walk::words::COPIED, tokens.success, rect.width()));
    let around = MARK + MARK_GAP + COPY_GAP + COPY;
    let around = around + said.as_ref().map_or(0.0, |said| 4.0 + said.size().x);
    let whole = view.branch.as_ref().map_or(0.0, |branch| {
        around + lay(branch, grey, f32::INFINITY).size().x
    });
    let least = whole.min(around + LEAST_BRANCH);
    let after = |link: &str, model: bool| After {
        model: view
            .model
            .as_ref()
            .filter(|_| model)
            .map(|model| lay(model, grey, rect.width())),
        link: view
            .desk
            .as_ref()
            .map(|_| lines::link_words(ui.painter(), link, tokens)),
        dot: dot.size().x,
    };
    let fits = |after: &After, branch: f32| branch + after.width() <= rect.width();
    let after = [words::NOTION_DESK, words::NOTION]
        .into_iter()
        .map(|link| after(link, true))
        .find(|after| fits(after, whole))
        .or_else(|| Some(after(words::NOTION, true)).filter(|after| fits(after, least)))
        .unwrap_or_else(|| after(words::NOTION, false));

    let mut x = rect.left();
    let mut act = None;
    if let Some(branch) = &view.branch {
        controls.push(Control::Branch);
        let room = rect.width() - around - after.width();
        let wide = lay(branch, grey, room).size().x + around;
        let whole = Rect::from_min_size(rect.min, vec2(wide, PLACE));
        let id = ui.id().with("fleet-page-branch");
        let response = ui
            .interact(whole.expand2(vec2(6.0, 0.0)), id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        select::control(&response);
        let colour = if response.hovered() {
            ui.painter()
                .rect_filled(response.rect, 4.0, tokens.hover_bg);
            tokens.text_primary
        } else {
            grey
        };
        let mark = Rect::from_min_size(pos2(x, middle - MARK / 2.0), vec2(MARK, MARK));
        icons::paint(ui.painter(), mark, Icon::GitBranch, colour);
        x += MARK + MARK_GAP;
        let name = lay(branch, colour, room);
        let at = pos2(x, middle - name.size().y / 2.0);
        x += name.size().x + COPY_GAP;
        ui.painter().galley(at, name, Color32::PLACEHOLDER);
        let icon = Rect::from_min_size(pos2(x, middle - COPY / 2.0), vec2(COPY, COPY));
        x += COPY;
        if let Some(said) = said {
            icons::paint(ui.painter(), icon, Icon::Check, tokens.success);
            let at = pos2(x + 4.0, middle - said.size().y / 2.0);
            x = at.x + said.size().x;
            ui.painter().galley(at, said, Color32::PLACEHOLDER);
        } else {
            icons::paint(ui.painter(), icon, Icon::Copy, colour);
        }
        ring(ui, response.rect, &Control::Branch, tokens, page);
        act = response.clicked().then_some(Act::CopyBranch);
        response.tip(words::branch_tip(branch));
    }
    let mut first = view.branch.is_none();
    let text = |ui: &Ui, x: f32, words: Arc<Galley>| {
        let at = pos2(x, middle - words.size().y / 2.0);
        let wide = words.size().x;
        select::text(ui.painter(), at, words);
        x + wide
    };
    if let Some(model) = after.model {
        if !std::mem::take(&mut first) {
            x = text(ui, x, Arc::clone(&dot));
        }
        x = text(ui, x, model);
    }
    if let (Some(link), Some(address)) = (after.link, &view.desk) {
        controls.push(Control::Desk);
        if !first {
            x = text(ui, x, dot);
        }
        let response = lines::link(ui, pos2(x, middle), link, tokens);
        ring(ui, response.rect, &Control::Desk, tokens, page);
        act = response.tip(address).clicked().then_some(Act::Desk).or(act);
    }
    act
}

/// "Open the chat  Enter", filled while the chat waits for the user.
fn open_button(ui: &mut Ui, asks: bool, tokens: &Tokens, page: &mut PageUi) -> bool {
    let kind = if asks { Kind::Main } else { Kind::Plain };
    let button = Button {
        strong: true,
        ..Button::new(words::OPEN, words::OPEN_KEY, kind)
    };
    let response = button.add(ui, tokens);
    ring(ui, response.rect, &Control::Open, tokens, page);
    response.clicked()
}

/// The keyboard's mark on a control, and the scroll that brings it in view.
pub(super) fn ring(ui: &Ui, rect: Rect, control: &Control, tokens: &Tokens, page: &mut PageUi) {
    if page.control.as_ref() != Some(control) {
        return;
    }
    sizes::picked(ui, rect.expand(8.0), true, &mut page.scroll_to_control);
    if page.focused {
        buttons::ring(ui, rect, tokens);
    }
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
        let text = (step.text.as_str(), None, side);
        if rows::row(ui, rect, (mark, colour), text, 0.0, tokens).0 {
            response.tip(&step.text);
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
    (look, reading): (&Look, bool),
    page: &mut PageUi,
    controls: &mut Vec<Control>,
) -> Option<Act> {
    let tokens = look.tokens;
    let top = ui.cursor().top();
    let heading = words::tasks(&tasks.project, &tasks.rows);
    let age = tasks.changed.as_deref().unwrap_or_default();
    let side = buttons::link_width(ui.painter(), age) + 8.0 + buttons::SMALL_HEIGHT;
    let line = lines::section_beside(ui, false, &heading, tokens.text_primary, tokens, side);
    let icon = pos2(
        line.right() - buttons::SMALL_HEIGHT,
        line.top() + 8.5 - buttons::SMALL_HEIGHT / 2.0,
    );
    let mut act = None;
    if buttons::refresh(ui, icon, (reading, look.clock), tokens).clicked() {
        act = Some(Act::Read);
    }
    let font = theme::regular(lines::SMALL);
    let age = lines::cut(ui.painter(), age, font, tokens.text_secondary, side);
    let at = pos2(
        icon.x - 8.0 - age.size().x,
        line.top() + 8.5 - age.size().y / 2.0,
    );
    ui.painter().galley(at, age, Color32::PLACEHOLDER);
    if tasks.rows.is_empty() {
        let words = if tasks.reading {
            tasks::READING
        } else {
            words::NO_TASKS
        };
        said(ui, words, tokens);
        return act;
    }
    said(ui, &words::split(&tasks.rows), tokens);
    ui.add_space(4.0);
    let column = rows::time_column(ui.painter(), &tasks.rows);
    let shown = fits(tasks.rows.len(), room, ui.cursor().top() - top);
    for task in &tasks.rows[..shown] {
        let control = Control::Task(task.number);
        let (response, _) = rows::task(ui, task, column, 0.0, tokens);
        ring(ui, response.rect, &control, tokens, page);
        controls.push(control);
        if response.clicked() {
            act = Some(Act::Task(task.number));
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

fn show_all(ui: &mut Ui, tokens: &Tokens, page: &mut PageUi) -> bool {
    let font = theme::regular(lines::SMALL);
    let words = lines::cut(ui.painter(), words::SHOW_ALL, font, tokens.accent, 400.0);
    ui.add_space(4.0);
    let (rect, response) = ui.allocate_exact_size(vec2(words.size().x, 20.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    select::control(&response);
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
