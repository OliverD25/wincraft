//! The Tasks tab's hide buttons and the folded group at the bottom: the
//! group's title, a project's "Hide project" and "Show hidden tasks", and
//! a hidden task with its "Show this task".

use egui::{pos2, vec2, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::button::{self, Kind};

use super::super::news::draw::chevron;
use super::super::window::DeckUi;
use super::draw::{
    back, button_row, clickable, put, ring, scroll, selected, words, Act, GAP, INDENT, NAME, PAD,
    PROJECT, PROJECT_TOP, SMALL,
};
use super::hide::Group;
use super::{Pick, View, CLOSE_HIDDEN, GROUP, HIDE_PROJECT, SHOW_HIDDEN, SHOW_PROJECT, SHOW_TASK};

const ARROW: f32 = 10.0;
const HIDDEN_TASK: f32 = 32.0;

/// "Old and hidden projects (3)": closed until clicked.
pub(super) fn group(
    ui: &mut Ui,
    count: usize,
    first: bool,
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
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
    let pick = Pick::Group;
    let response = clickable(ui, rect, &pick, state);
    let painter = ui.painter_at(rect);
    back(
        &painter,
        rect,
        tokens,
        response.hovered(),
        selected(state, &pick),
    );
    let middle = rect.center().y;
    let x = rect.left() + PAD;
    chevron(
        &painter,
        pos2(x, middle - ARROW / 2.0),
        !state.tasks.group_open,
        tokens.text_secondary,
    );
    let title = words(
        &painter,
        &format!("{GROUP} ({count})"),
        theme::semibold(NAME),
        tokens.text_secondary,
        rect.width() - PAD - (x + ARROW + GAP),
    );
    put(&painter, x + ARROW + GAP, middle, title);
    response.clicked().then_some(Act::ToggleGroup)
}

/// "Hide project" ("Show project" in the group) and, when the project has
/// hidden tasks, "Show hidden tasks".
pub(super) fn project_buttons(
    ui: &mut Ui,
    view: &View,
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
    let path = &view.project.path;
    let mut act = None;
    button_row(ui, width, |row| {
        let in_group = view.group != Group::Normal;
        let pick = Pick::ProjectButton(path.clone());
        let label = if in_group { SHOW_PROJECT } else { HIDE_PROJECT };
        let response = button::small(row, label, Kind::Secondary);
        ring(row, &response, selected(state, &pick), tokens);
        scroll(row, &response, &pick, state);
        if response.clicked() {
            state.tasks.selected = None;
            act = Some(if in_group {
                Act::ShowProject(path.clone(), view.old)
            } else {
                Act::HideProject(path.clone())
            });
        }
        if !view.hidden_tasks.is_empty() {
            let pick = Pick::HiddenToggle(path.clone());
            let open = state.tasks.hidden_open.contains(path);
            let label = if open { CLOSE_HIDDEN } else { SHOW_HIDDEN };
            let response = button::small(row, label, Kind::Secondary);
            ring(row, &response, selected(state, &pick), tokens);
            scroll(row, &response, &pick, state);
            if response.clicked() {
                state.tasks.selected = Some(pick);
                act = Some(Act::ToggleHidden(path.clone()));
            }
        }
    });
    act
}

/// A hidden task: a grey ring, "N. Title" and "Show this task" at the
/// right.
pub(super) fn hidden_task(
    ui: &mut Ui,
    view: &View,
    task_at: usize,
    width: f32,
    tokens: &Tokens,
    state: &mut DeckUi,
) -> Option<Act> {
    let task = &view.hidden_tasks[task_at];
    let (rect, _) = ui.allocate_exact_size(vec2(width, HIDDEN_TASK), Sense::hover());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(rect.left() + INDENT, rect.top()),
                pos2(rect.right() - PAD, rect.bottom()),
            ))
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    let pick = Pick::ShowTask(view.project.path.clone(), task.number);
    let response = button::small(&mut row, SHOW_TASK, Kind::Secondary);
    ring(&row, &response, selected(state, &pick), tokens);
    scroll(&row, &response, &pick, state);
    let painter = ui.painter_at(rect);
    let middle = rect.center().y;
    let x = rect.left() + INDENT;
    let mark = 7.0;
    painter.circle_stroke(
        pos2(x + mark / 2.0, middle),
        mark / 2.0 - 0.5,
        Stroke::new(1.0, tokens.text_secondary),
    );
    let left = x + mark + GAP;
    let title = words(
        &painter,
        &format!("{}. {}", task.number, task.title),
        theme::regular(SMALL),
        tokens.text_secondary,
        response.rect.left() - GAP - left,
    );
    put(&painter, left, middle, title);
    response.clicked().then(|| {
        state.tasks.selected = Some(pick);
        Act::ShowTask(view.project.path.clone(), task.number)
    })
}
