//! Drawing the Tasks tab, in the look of the Servers tab's cards: a 28 px
//! project line with the fold arrow, the name in 13 px semibold and the
//! counts in 12 px secondary text at the right; 24 px task lines under
//! the name with a small mark (a filled accent dot: ready; a grey ring:
//! waiting), "N. Title" and the kind at the right; the open task's text
//! in 12 px, wrapped, and its two small buttons.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use egui::{pos2, vec2, Color32, CursorIcon, Galley, Painter, Rect, Sense, Stroke, Ui};
use serde_json::Value;

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::{HostChannel, HostRequest};
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::text;

use super::super::news::draw::chevron;
use super::super::rows::Look;
use super::super::window::{empty_words, DeckUi};
use super::draw_old;
use super::hide::{Group, Hidden};
use super::read::Project;
use super::sort;
use super::{
    counts_text, lines, open, picks, Line, Pick, View, EMPTY, HIDE_TASK, OPEN_CHAT, OPEN_FILE,
    READING,
};

pub(super) const PROJECT: f32 = 28.0;
pub(super) const PROJECT_TOP: f32 = 6.0;
const TASK: f32 = 24.0;
/// The least height of a row of small buttons.
const BUTTON_MIN: f32 = 26.0;
pub(super) const PAD: f32 = 10.0;
const ARROW: f32 = 10.0;
pub(super) const GAP: f32 = 7.0;
/// Tasks sit under the project's name.
pub(super) const INDENT: f32 = PAD + ARROW + GAP;
const MARK: f32 = 7.0;
pub(super) const NAME: f32 = 13.0;
pub(super) const SMALL: f32 = 12.0;
const TEXT_LINE: f32 = 16.0;
const TEXT_PAD: f32 = 4.0;
const BOTTOM: f32 = 6.0;

/// What a click asked for, done after the drawing.
pub(super) enum Act {
    Fold(PathBuf),
    Task(PathBuf, u32),
    File(PathBuf, usize),
    Chat((String, String)),
    HideProject(PathBuf),
    /// The project, and whether it is old by the rule.
    ShowProject(PathBuf, bool),
    ToggleHidden(PathBuf),
    HideTask(PathBuf, u32),
    ShowTask(PathBuf, u32),
    ToggleGroup,
}

/// One frame of the tab.
pub(in crate::plugins::claude_deck) fn show(
    ui: &mut Ui,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let tokens = look.tokens;
    let tasks = &state.tasks;
    if tasks.projects.is_none() {
        tasks_empty(ui, state, tokens, READING);
        return;
    }
    let views = tasks.views(SystemTime::now());
    if views.is_empty() {
        tasks_empty(ui, state, tokens, EMPTY);
        return;
    }
    let shown = lines(
        &views,
        &tasks.unfolded,
        tasks.open.as_ref(),
        &tasks.hidden_open,
        tasks.group_open,
    );
    state.tasks.picks = picks(&views, &shown);
    sort::row(ui, tokens, &mut state.tasks.sort, to_host);
    let mut act = None;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let width = ui.available_width();
            for (at, line) in shown.iter().enumerate() {
                if let Some(asked) = draw_line(ui, *line, at == 0, &views, width, tokens, state) {
                    act = Some(asked);
                }
            }
            ui.add_space(BOTTOM);
        });
    if let Some(act) = act {
        perform(state, act, &views, to_host);
    }
}

/// Does what a click or a key asked for.
fn perform(state: &mut DeckUi, act: Act, views: &[View], to_host: &HostChannel) {
    let before = state.tasks.hidden.clone();
    let task_of = |path: &PathBuf, number: u32| {
        views
            .iter()
            .filter(|v| v.project.path == *path)
            .flat_map(|v| v.project.tasks.iter().chain(v.hidden_tasks.iter()))
            .find(|t| t.number == number)
    };
    match act {
        Act::Fold(path) => {
            let folded = !state.tasks.unfolded.contains(&path);
            state.tasks.fold(&path, !folded);
        }
        Act::Task(path, number) => state.tasks.toggle_task(&path, number),
        Act::File(file, line) => open::file(&file, line),
        Act::Chat(chat) => open::chat(state, &chat, to_host),
        Act::HideProject(path) => state.tasks.hidden.hide_project(&path),
        Act::ShowProject(path, old) => state.tasks.hidden.show_project(&path, old),
        Act::ToggleHidden(path) => {
            if !state.tasks.hidden_open.remove(&path) {
                state.tasks.hidden_open.insert(path);
            }
        }
        Act::HideTask(path, number) => {
            if let Some(task) = task_of(&path, number) {
                state.tasks.hidden.hide_task(&path, task);
            }
            if state.tasks.open == Some((path, number)) {
                state.tasks.open = None;
            }
        }
        Act::ShowTask(path, number) => {
            if let Some(task) = task_of(&path, number) {
                state.tasks.hidden.show_task(&path, task);
            }
        }
        Act::ToggleGroup => state.tasks.group_open = !state.tasks.group_open,
    }
    save(&state.tasks.hidden, &before, to_host);
}

/// Sends the hidden lists that changed to be saved as settings.
fn save(now: &Hidden, before: &Hidden, to_host: &HostChannel) {
    let lists = [
        (
            super::hide::PROJECTS_KEY,
            before.projects_text(),
            now.projects_text(),
        ),
        (
            super::hide::SHOWN_KEY,
            before.shown_text(),
            now.shown_text(),
        ),
        (
            super::hide::TASKS_KEY,
            before.tasks_text(),
            now.tasks_text(),
        ),
    ];
    for (key, was, is) in lists {
        if was != is {
            to_host.send(HostRequest::SetSetting {
                plugin: super::super::ID.to_string(),
                key: key.to_string(),
                value: Value::String(is),
            });
        }
    }
}

fn tasks_empty(ui: &mut Ui, state: &mut DeckUi, tokens: &Tokens, words: &str) {
    state.tasks.picks.clear();
    empty_words(ui, tokens, words);
}

/// Draws one line; what its click asks for.
fn draw_line(
    ui: &mut Ui,
    line: Line,
    first: bool,
    views: &[View],
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
    match line {
        Line::Group(count) => draw_old::group(ui, count, first, width, tokens, state),
        Line::ProjectButtons(at) => draw_old::project_buttons(ui, &views[at], width, tokens, state),
        Line::HiddenTask(at, task_at) => {
            draw_old::hidden_task(ui, &views[at], task_at, width, tokens, state)
        }
        Line::Project(at) => {
            let view = &views[at];
            let project = &view.project;
            let h = if first {
                PROJECT
            } else {
                PROJECT_TOP + PROJECT
            };
            let (whole, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
            let rect = Rect::from_min_max(pos2(whole.left(), whole.bottom() - PROJECT), whole.max);
            if !first {
                ui.painter().hline(
                    whole.x_range(),
                    whole.top() + 0.5,
                    Stroke::new(1.0, tokens.hover_bg),
                );
            }
            let pick = Pick::Project(project.path.clone());
            let response = clickable(ui, rect, &pick, state);
            let folded = !state.tasks.unfolded.contains(&project.path);
            let painter = ui.painter_at(rect);
            back(
                &painter,
                rect,
                tokens,
                response.hovered(),
                selected(state, &pick),
            );
            project_line(&painter, rect, view, folded, tokens);
            response
                .on_hover_text(project.file.display().to_string())
                .clicked()
                .then(|| Act::Fold(project.path.clone()))
        }
        Line::Task(at, task_at) => {
            let project = &views[at].project;
            let task = &project.tasks[task_at];
            let (rect, _) = ui.allocate_exact_size(vec2(width, TASK), Sense::hover());
            let pick = Pick::Task(project.path.clone(), task.number);
            let response = clickable(ui, rect, &pick, state);
            let painter = ui.painter_at(rect);
            back(
                &painter,
                rect,
                tokens,
                response.hovered(),
                selected(state, &pick),
            );
            task_line(&painter, rect, task, tokens);
            let response = match task.state.as_deref() {
                Some(words) => response.on_hover_text(format!("State: {words}")),
                None => response,
            };
            response
                .clicked()
                .then(|| Act::Task(project.path.clone(), task.number))
        }
        Line::Text(at, task_at) => {
            let task = &views[at].project.tasks[task_at];
            let room = width - INDENT - PAD;
            let galley = task_text(ui.painter(), &task.text, room, tokens);
            let h = galley.size().y + 2.0 * TEXT_PAD;
            let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
            ui.painter().galley(
                pos2(rect.left() + INDENT, rect.top() + TEXT_PAD),
                galley,
                Color32::PLACEHOLDER,
            );
            None
        }
        Line::Buttons(at, task_at) => {
            buttons(ui, &views[at].project, task_at, width, tokens, state)
        }
    }
}

pub(super) fn clickable(
    ui: &mut Ui,
    rect: Rect,
    pick: &Pick,
    state: &mut DeckUi,
) -> egui::Response {
    if selected(state, pick) && std::mem::take(&mut state.tasks.scroll_to_selected) {
        ui.scroll_to_rect(rect, None);
    }
    let response = ui
        .interact(
            rect,
            ui.id().with(("cd-tasks", pick_id(pick))),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        state.tasks.selected = Some(pick.clone());
    }
    response
}

fn pick_id(pick: &Pick) -> String {
    format!("{pick:?}")
}

pub(super) fn selected(state: &DeckUi, pick: &Pick) -> bool {
    state.tasks.selected.as_ref() == Some(pick)
}

pub(super) fn back(painter: &Painter, rect: Rect, tokens: &Tokens, hovered: bool, selected: bool) {
    if selected {
        painter.rect_filled(rect, 4.0, tokens.selection_bg);
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, tokens.accent),
            egui::StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(rect, 0.0, tokens.hover_bg);
    }
}

pub(super) fn words(
    painter: &Painter,
    words: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = text::job(words, font, colour, None);
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(1.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    painter.layout_job(job)
}

pub(super) fn put(painter: &Painter, left: f32, middle: f32, galley: Arc<Galley>) -> f32 {
    let size = galley.size();
    painter.galley(
        pos2(left, middle - size.y / 2.0),
        galley,
        Color32::PLACEHOLDER,
    );
    size.x
}

/// The fold arrow, the name, and "3 ready · 6 waiting" at the right.
fn project_line(painter: &Painter, rect: Rect, view: &View, folded: bool, tokens: &Tokens) {
    let project = &view.project;
    let middle = rect.center().y;
    let x = rect.left() + PAD;
    chevron(
        painter,
        pos2(x, middle - ARROW / 2.0),
        folded,
        tokens.text_secondary,
    );
    let counts = words(
        painter,
        &counts_text(project, view.hidden_tasks.len()),
        theme::regular(SMALL),
        tokens.text_secondary,
        rect.width() / 2.0,
    );
    let right = rect.right() - PAD - counts.size().x;
    put(painter, right, middle, counts);
    let name = words(
        painter,
        &project.name,
        theme::semibold(NAME),
        tokens.text_primary,
        right - GAP - (x + ARROW + GAP),
    );
    put(painter, x + ARROW + GAP, middle, name);
}

/// The mark, "N. Title" and the kind at the right.
fn task_line(painter: &Painter, rect: Rect, task: &super::parse::Task, tokens: &Tokens) {
    let middle = rect.center().y;
    let x = rect.left() + INDENT;
    let centre = pos2(x + MARK / 2.0, middle);
    if task.ready {
        painter.circle_filled(centre, MARK / 2.0, tokens.accent);
    } else {
        painter.circle_stroke(
            centre,
            MARK / 2.0 - 0.5,
            Stroke::new(1.0, tokens.text_secondary),
        );
    }
    let mut right = rect.right() - PAD;
    if let Some(kind) = &task.kind {
        let kind = words(
            painter,
            kind,
            theme::regular(SMALL),
            tokens.text_secondary,
            90.0,
        );
        right -= kind.size().x;
        put(painter, right, middle, kind);
        right -= GAP;
    }
    let colour = if task.ready {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let left = x + MARK + GAP;
    let title = words(
        painter,
        &format!("{}. {}", task.number, task.title),
        theme::regular(NAME),
        colour,
        right - left,
    );
    put(painter, left, middle, title);
}

/// The task's text, wrapped to `width`.
fn task_text(painter: &Painter, words: &str, width: f32, tokens: &Tokens) -> Arc<Galley> {
    let mut job = text::job(
        words,
        theme::regular(SMALL),
        tokens.text_primary,
        Some(TEXT_LINE),
    );
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(1.0),
        ..Default::default()
    };
    painter.layout_job(job)
}

/// A row of small buttons under the indent, wrapping to more rows when
/// the window is narrow. The row's height follows its buttons.
pub(super) fn button_row(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    const ROW_PAD: f32 = 4.0;
    let start = ui.cursor().min;
    let room = Rect::from_min_size(
        pos2(start.x + INDENT, start.y + ROW_PAD / 2.0),
        vec2((width - INDENT - PAD).max(1.0), 0.0),
    );
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)),
    );
    row.spacing_mut().item_spacing = vec2(GAP, 4.0);
    add(&mut row);
    let height = (row.min_rect().bottom() - start.y).max(BUTTON_MIN) + ROW_PAD;
    ui.allocate_exact_size(vec2(width, height), Sense::hover());
}

/// Open the file, Open the project's chat (off when the project has no
/// chat) and Hide this task.
fn buttons(
    ui: &mut Ui,
    project: &Project,
    task_at: usize,
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
    let task = &project.tasks[task_at];
    let mut act = None;
    button_row(ui, width, |row| {
        let file_pick = Pick::OpenFile(project.path.clone(), task.number);
        let file = button::small(row, OPEN_FILE, Kind::Secondary);
        ring(row, &file, selected(state, &file_pick), tokens);
        scroll(row, &file, &file_pick, state);
        if file.clicked() {
            state.tasks.selected = Some(file_pick);
            act = Some(Act::File(project.file.clone(), task.line));
        }
        let chat_pick = Pick::OpenChat(project.path.clone(), task.number);
        let chat = row
            .add_enabled_ui(project.chat.is_some(), |ui| {
                button::small(ui, OPEN_CHAT, Kind::Secondary)
            })
            .inner;
        ring(row, &chat, selected(state, &chat_pick), tokens);
        scroll(row, &chat, &chat_pick, state);
        if chat.clicked() {
            if let Some(found) = &project.chat {
                state.tasks.selected = Some(chat_pick);
                act = Some(Act::Chat(found.clone()));
            }
        }
        let hide_pick = Pick::HideTask(project.path.clone(), task.number);
        let hide = button::small(row, HIDE_TASK, Kind::Secondary);
        ring(row, &hide, selected(state, &hide_pick), tokens);
        scroll(row, &hide, &hide_pick, state);
        if hide.clicked() {
            state.tasks.selected = None;
            act = Some(Act::HideTask(project.path.clone(), task.number));
        }
    });
    act
}

/// The keyboard's mark on a button.
pub(super) fn ring(ui: &Ui, response: &egui::Response, on: bool, tokens: &Tokens) {
    if on {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            6.0,
            Stroke::new(1.5, tokens.accent),
            egui::StrokeKind::Outside,
        );
    }
}

pub(super) fn scroll(ui: &Ui, response: &egui::Response, pick: &Pick, state: &mut DeckUi) {
    if selected(state, pick) && std::mem::take(&mut state.tasks.scroll_to_selected) {
        ui.scroll_to_rect(response.rect, None);
    }
}

/// What Enter or Space does on a pick, for the keys.
pub(super) fn press(state: &mut DeckUi, pick: &Pick, to_host: &HostChannel) {
    let views = state.tasks.views(SystemTime::now());
    let view_of = |path: &PathBuf| views.iter().find(|v| v.project.path == *path);
    let act = match pick {
        Pick::Group => Act::ToggleGroup,
        Pick::Project(path) => Act::Fold(path.clone()),
        Pick::Task(path, number) => Act::Task(path.clone(), *number),
        Pick::OpenFile(path, number) => {
            let Some(view) = view_of(path) else { return };
            let Some(task) = view.project.tasks.iter().find(|t| t.number == *number) else {
                return;
            };
            Act::File(view.project.file.clone(), task.line)
        }
        Pick::OpenChat(path, _) => {
            let Some(chat) = view_of(path).and_then(|v| v.project.chat.clone()) else {
                return;
            };
            Act::Chat(chat)
        }
        Pick::HideTask(path, number) => Act::HideTask(path.clone(), *number),
        Pick::ShowTask(path, number) => Act::ShowTask(path.clone(), *number),
        Pick::HiddenToggle(path) => Act::ToggleHidden(path.clone()),
        Pick::ProjectButton(path) => {
            let Some(view) = view_of(path) else { return };
            if view.group == Group::Normal {
                Act::HideProject(path.clone())
            } else {
                Act::ShowProject(path.clone(), view.old)
            }
        }
    };
    perform(state, act, &views, to_host);
}
