//! Drawing the Tasks tab, in the look of the Servers tab's cards: a 28 px
//! project line with the fold arrow, the name in 13 px semibold and the
//! counts in 12 px secondary text at the right; 24 px task lines under
//! the name with a small mark (a filled accent dot: ready; a grey ring:
//! waiting), "N. Title" and the kind at the right; the open task's text
//! in 12 px, wrapped, and its two small buttons.

use std::path::PathBuf;
use std::sync::Arc;

use egui::{pos2, vec2, Color32, CursorIcon, Galley, Painter, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::text;

use super::super::news::draw::chevron;
use super::super::rows::Look;
use super::super::window::{empty_words, DeckUi};
use super::read::Project;
use super::{counts_text, lines, open, picks, Line, Pick, EMPTY, OPEN_CHAT, OPEN_FILE, READING};

const PROJECT: f32 = 28.0;
const PROJECT_TOP: f32 = 6.0;
const TASK: f32 = 24.0;
const BUTTONS: f32 = 34.0;
const PAD: f32 = 10.0;
const ARROW: f32 = 10.0;
const GAP: f32 = 7.0;
/// Tasks sit under the project's name.
const INDENT: f32 = PAD + ARROW + GAP;
const MARK: f32 = 7.0;
const NAME: f32 = 13.0;
const SMALL: f32 = 12.0;
const TEXT_LINE: f32 = 16.0;
const TEXT_PAD: f32 = 4.0;
const BOTTOM: f32 = 6.0;

/// What a click asked for, done after the drawing.
enum Act {
    Fold(PathBuf),
    Task(PathBuf, u32),
    File(PathBuf, usize),
    Chat((String, String)),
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
    let listed: Vec<Project> = tasks.listed().into_iter().cloned().collect();
    if listed.is_empty() {
        tasks_empty(ui, state, tokens, EMPTY);
        return;
    }
    let refs: Vec<&Project> = listed.iter().collect();
    let shown = lines(&refs, &tasks.unfolded, tasks.open.as_ref());
    state.tasks.picks = picks(&refs, &shown);
    let mut act = None;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let width = ui.available_width();
            for (at, line) in shown.iter().enumerate() {
                if let Some(asked) = draw_line(ui, *line, at == 0, &refs, width, tokens, state) {
                    act = Some(asked);
                }
            }
            ui.add_space(BOTTOM);
        });
    match act {
        Some(Act::Fold(path)) => {
            let folded = !state.tasks.unfolded.contains(&path);
            state.tasks.fold(&path, !folded);
        }
        Some(Act::Task(path, number)) => state.tasks.toggle_task(&path, number),
        Some(Act::File(file, line)) => open::file(&file, line),
        Some(Act::Chat(chat)) => open::chat(state, &chat, to_host),
        None => {}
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
    projects: &[&Project],
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
    match line {
        Line::Project(at) => {
            let project = projects[at];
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
            project_line(&painter, rect, project, folded, tokens);
            response
                .on_hover_text(project.file.display().to_string())
                .clicked()
                .then(|| Act::Fold(project.path.clone()))
        }
        Line::Task(at, task_at) => {
            let project = projects[at];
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
            let task = &projects[at].tasks[task_at];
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
        Line::Buttons(at, task_at) => buttons(ui, projects[at], task_at, width, tokens, state),
    }
}

fn clickable(ui: &mut Ui, rect: Rect, pick: &Pick, state: &mut DeckUi) -> egui::Response {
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

fn selected(state: &DeckUi, pick: &Pick) -> bool {
    state.tasks.selected.as_ref() == Some(pick)
}

fn back(painter: &Painter, rect: Rect, tokens: &Tokens, hovered: bool, selected: bool) {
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

fn words(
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

fn put(painter: &Painter, left: f32, middle: f32, galley: Arc<Galley>) -> f32 {
    let size = galley.size();
    painter.galley(
        pos2(left, middle - size.y / 2.0),
        galley,
        Color32::PLACEHOLDER,
    );
    size.x
}

/// The fold arrow, the name, and "3 ready · 6 waiting" at the right.
fn project_line(painter: &Painter, rect: Rect, project: &Project, folded: bool, tokens: &Tokens) {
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
        &counts_text(project),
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

/// Open the file, and Open the project's chat (off when the project has
/// no chat).
fn buttons(
    ui: &mut Ui,
    project: &Project,
    task_at: usize,
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
    let task = &project.tasks[task_at];
    let (rect, _) = ui.allocate_exact_size(vec2(width, BUTTONS), Sense::hover());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(rect.left() + INDENT, rect.top() + 2.0),
                rect.max,
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    row.spacing_mut().item_spacing = vec2(GAP, 0.0);
    let mut act = None;
    let file_pick = Pick::OpenFile(project.path.clone(), task.number);
    let file = button::small(&mut row, OPEN_FILE, Kind::Secondary);
    ring(&row, &file, selected(state, &file_pick), tokens);
    scroll(&row, &file, &file_pick, state);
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
    ring(&row, &chat, selected(state, &chat_pick), tokens);
    scroll(&row, &chat, &chat_pick, state);
    if chat.clicked() {
        if let Some(found) = &project.chat {
            state.tasks.selected = Some(chat_pick);
            act = Some(Act::Chat(found.clone()));
        }
    }
    act
}

/// The keyboard's mark on a button.
fn ring(ui: &Ui, response: &egui::Response, on: bool, tokens: &Tokens) {
    if on {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            6.0,
            Stroke::new(1.5, tokens.accent),
            egui::StrokeKind::Outside,
        );
    }
}

fn scroll(ui: &Ui, response: &egui::Response, pick: &Pick, state: &mut DeckUi) {
    if selected(state, pick) && std::mem::take(&mut state.tasks.scroll_to_selected) {
        ui.scroll_to_rect(response.rect, None);
    }
}

/// What Enter or Space does on a pick, for the keys.
pub(super) fn press(state: &mut DeckUi, pick: &Pick, to_host: &HostChannel) {
    let listed: Vec<Project> = state.tasks.listed().into_iter().cloned().collect();
    let Some(project) = listed.iter().find(|p| match pick {
        Pick::Project(path)
        | Pick::Task(path, _)
        | Pick::OpenFile(path, _)
        | Pick::OpenChat(path, _) => p.path == *path,
    }) else {
        return;
    };
    match pick {
        Pick::Project(path) => {
            let folded = !state.tasks.unfolded.contains(path);
            state.tasks.fold(path, !folded);
        }
        Pick::Task(path, number) => state.tasks.toggle_task(path, *number),
        Pick::OpenFile(_, number) => {
            if let Some(task) = project.tasks.iter().find(|t| t.number == *number) {
                open::file(&project.file, task.line);
            }
        }
        Pick::OpenChat(..) => {
            if let Some(chat) = &project.chat {
                open::chat(state, chat, to_host);
            }
        }
    }
}
