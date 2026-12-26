//! The order of the projects on the Tasks tab: five choices, saved as the
//! Fleet setting "Sort tasks by", picked with the "Sort:" button at
//! the top of the tab. The order applies inside the normal projects and
//! inside the bottom group, which stays at the bottom. Pure: the sort
//! function needs no window.

use std::cmp::Reverse;

use egui::text::LayoutJob;
use egui::{vec2, Align, Layout, Ui};
use serde_json::Value;

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::{HostChannel, HostRequest};
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::text;

use super::super::scale::{self, Tips};
use super::order::{self, Order};
use super::read::key;
use super::View;

pub const KEY: &str = "tasks_sort";
pub const LABEL: &str = "Sort tasks by";
pub const HELP: &str = "The order of the projects on the Tasks tab. You can also pick it with the Sort button at the top of the tab.";
pub const LATEST: &str = "Latest chat";
pub const READY: &str = "Most ready tasks";
pub const CHANGED: &str = "Recently changed list";
pub const OLDEST: &str = "Oldest task first";
pub const NAME: &str = "Name A-Z";
pub const PREFIX: &str = "Sort:";
const ROW: f32 = 30.0;
const PAD: f32 = 10.0;
const SMALL: f32 = 12.0;

/// How the projects are ordered. Every order ends with the project's name,
/// then its folder, so the order never jumps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    LatestChat,
    MostReady,
    RecentlyChanged,
    OldestTask,
    Name,
}

impl Sort {
    pub const ALL: [Sort; 5] = [
        Sort::LatestChat,
        Sort::MostReady,
        Sort::RecentlyChanged,
        Sort::OldestTask,
        Sort::Name,
    ];

    /// The label on the button and in the setting.
    pub fn label(self) -> &'static str {
        match self {
            Sort::LatestChat => LATEST,
            Sort::MostReady => READY,
            Sort::RecentlyChanged => CHANGED,
            Sort::OldestTask => OLDEST,
            Sort::Name => NAME,
        }
    }

    /// What the order does, for the user.
    pub fn explain(self) -> &'static str {
        match self {
            Sort::LatestChat => "Projects whose chat was active most recently come first.",
            Sort::MostReady => "Projects with the most tasks you can do now come first.",
            Sort::RecentlyChanged => "Projects whose task list changed most recently come first.",
            Sort::OldestTask => "Projects with the task that has waited longest come first.",
            Sort::Name => "Projects in alphabetical order.",
        }
    }

    /// The word of `wincraft tasks list --sort`.
    pub fn word(self) -> &'static str {
        match self {
            Sort::LatestChat => "latest-chat",
            Sort::MostReady => "ready",
            Sort::RecentlyChanged => "changed",
            Sort::OldestTask => "oldest",
            Sort::Name => "name",
        }
    }

    pub fn from_word(word: &str) -> Option<Sort> {
        let word = word.trim();
        Sort::ALL
            .into_iter()
            .find(|sort| sort.word().eq_ignore_ascii_case(word))
    }

    pub fn from_label(label: &str) -> Option<Sort> {
        let label = label.trim();
        Sort::ALL
            .into_iter()
            .find(|sort| sort.label().eq_ignore_ascii_case(label))
    }

    /// The saved setting; the default for a missing or unknown value.
    pub fn read(settings: &Value) -> Sort {
        settings
            .get(KEY)
            .and_then(Value::as_str)
            .and_then(Sort::from_label)
            .unwrap_or_default()
    }
}

/// The day of an Added text such as `2026-11-08` or `2026-11-08 (PC)` as
/// (year, month, day); None when it does not fit.
pub fn added_day(added: &str) -> Option<(u32, u32, u32)> {
    let mut parts = added.split_whitespace().next()?.split('-');
    let year: u32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some((year, month, day))
}

/// The oldest dated visible open task of a view.
fn oldest(view: &View) -> Option<(u32, u32, u32)> {
    view.project
        .tasks
        .iter()
        .filter_map(|task| task.added.as_deref().and_then(added_day))
        .min()
}

/// Puts the views in the order. The views' tasks are the visible ones, so
/// hidden tasks count for nothing. Stable and complete: equal projects are
/// split by name, then folder.
pub fn order(views: &mut [View], sort: Sort) {
    let tie = |view: &View| (view.project.name.to_lowercase(), key(&view.project.path));
    match sort {
        Sort::LatestChat => {
            views.sort_by_cached_key(|v| (Reverse(v.project.chat_at), tie(v)));
        }
        Sort::MostReady => views.sort_by_cached_key(|v| {
            (
                Reverse(v.project.ready()),
                Reverse(v.project.waiting()),
                tie(v),
            )
        }),
        Sort::RecentlyChanged => {
            views.sort_by_cached_key(|v| (Reverse(v.project.modified), tie(v)));
        }
        Sort::OldestTask => {
            views.sort_by_cached_key(|v| {
                let day = oldest(v);
                (day.is_none(), day, tie(v))
            });
        }
        Sort::Name => views.sort_by_cached_key(tie),
    }
}

/// The "Sort:" row at the top of the tab, on the right. Picking an order
/// changes it now and saves the setting. Its menu also has the order of
/// the tasks inside a project.
pub(super) fn row(
    ui: &mut Ui,
    tokens: &Tokens,
    (current, tasks): (&mut Sort, &mut Order),
    to_host: &HostChannel,
) {
    let width = ui.available_width();
    let mut picked = None;
    let mut picked_tasks = None;
    ui.allocate_ui_with_layout(
        vec2(width, ROW),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.add_space(PAD);
            let button = button::small(ui, current.label(), Kind::Secondary).tip(current.explain());
            text::caption(ui, PREFIX, tokens.text_secondary);
            scale::menu(
                egui::Popup::menu(&button),
                button.layer_id,
                button.rect,
                |ui| {
                    for sort in Sort::ALL {
                        let words = (sort.label(), sort.explain());
                        if item(ui, tokens, words, sort == *current) {
                            picked = Some(sort);
                        }
                    }
                    ui.separator();
                    text::caption(ui, order::HEADING, tokens.text_secondary);
                    for order in Order::ALL {
                        let words = (order.label(), order.explain());
                        if item(ui, tokens, words, order == *tasks) {
                            picked_tasks = Some(order);
                        }
                    }
                },
            );
        },
    );
    if let Some(sort) = picked.filter(|sort| sort != current) {
        *current = sort;
        to_host.send(HostRequest::SetSetting {
            plugin: super::super::ID.to_string(),
            key: KEY.to_string(),
            value: Value::String(sort.label().to_string()),
        });
    }
    if let Some(order) = picked_tasks.filter(|order| order != tasks) {
        *tasks = order;
        save_order(order, to_host);
    }
}

/// Saves the order of the tasks inside a project.
pub fn save_order(order: Order, to_host: &HostChannel) {
    to_host.send(HostRequest::SetSetting {
        plugin: super::super::ID.to_string(),
        key: order::KEY.to_string(),
        value: Value::String(order.label().to_string()),
    });
}

/// One order in the menu, with what it does under its name; whether it was
/// clicked.
fn item(ui: &mut Ui, tokens: &Tokens, (label, explain): (&str, &str), selected: bool) -> bool {
    let mut job = LayoutJob::default();
    let first = text::format(theme::regular(13.0), tokens.text_primary, None);
    let second = text::format(theme::regular(SMALL), tokens.text_secondary, None);
    job.append(label, 0.0, first);
    job.append(&format!("\n{explain}"), 0.0, second);
    let item = ui.add(egui::Button::new(job).selected(selected));
    let clicked = item.tip(explain).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

#[cfg(test)]
mod tests;
