//! The keyboard on the tabs (design sections 13 and 14). In a window without
//! the right part Ctrl+Tab and Ctrl+Shift+Tab go round the tabs that show;
//! with it they go round the open chats (`chat_tabs`). The Inbox has the
//! keys of the Chats tab and a few of its own (`inbox::keys`), Projects has
//! those of the Chats tab; on Stats, Left and Right pick
//! Today or 7 days; the Servers tab's own keys are in `servers::tab`.

use egui::{Key, Ui};

use crate::core::ui_bridge::HostChannel;

use super::super::find;
use super::super::inbox;
use super::super::keys::{self, Asked};
use super::super::model::Line as ChatLine;
use super::super::page::walk;
use super::super::projects;
use super::super::window::DeckUi;
use super::Tab;

/// The keys of one frame, on whichever tab is on.
pub(in crate::plugins::fleet) fn keys(
    ui: &Ui,
    lines: &[ChatLine],
    state: &mut DeckUi,
    to_host: &HostChannel,
    menu_was_open: bool,
    (now, mini): (u64, bool),
) -> Asked {
    let busy = menu_was_open
        || egui::Popup::is_any_open(ui.ctx())
        || state.renaming.is_some()
        || state.noting.is_some()
        || state.answer_typing
        || state.drag.is_some();
    if !busy && ui.ctx().input(|i| keys::hide_pressed(&i.events)) {
        return Asked {
            hide: true,
            ..Asked::default()
        };
    }
    let right_part = state.page.shown && !mini;
    if let Some(back) = switch_pressed(ui).filter(|_| !busy && !right_part) {
        let tabs = tabs(state);
        state.news.tab = keys::step_round(&tabs, state.news.tab, back).unwrap_or_default();
        state.keyboard = true;
        return Asked::default();
    }
    if let Some(asked) = find::keys(ui, state, busy, mini) {
        return asked;
    }
    match state.news.tab {
        Tab::Chats => keys::keys(ui, lines, state, to_host, menu_was_open, mini),
        Tab::Inbox => {
            if !busy {
                inbox::keys::keys(ui, state, now);
            }
            let lines = state.inbox.lines();
            if !inbox::keys::on_a_part(state) {
                return keys::keys(ui, &lines, state, to_host, menu_was_open, mini);
            }
            let picked = state.selected.take();
            let asked = keys::keys(ui, &lines, state, to_host, menu_was_open, mini);
            state.selected = state.selected.take().or(picked);
            asked
        }
        Tab::Tasks if walk::over(state) => {
            if !busy {
                walk::keys::keys(ui, state, to_host, now, true);
            }
            Asked::default()
        }
        Tab::Tasks => crate::plugins::fleet::tasks::keys(ui, state, to_host, busy),
        Tab::Projects => {
            let lines = projects::tab::lines(state);
            keys::keys(ui, &lines, state, to_host, menu_was_open, mini)
        }
        Tab::Servers => crate::plugins::fleet::servers::tab::keys::keys(ui, state, busy),
        Tab::Stats => {
            if !busy {
                crate::plugins::fleet::stats::keys(ui, &mut state.stats);
            }
            Asked::default()
        }
    }
}

/// The tabs in their order: Projects only while its setting is on, Servers
/// only while a server is listed.
pub fn tabs(state: &DeckUi) -> Vec<Tab> {
    let all = [
        (Tab::Chats, true),
        (Tab::Inbox, true),
        (Tab::Tasks, true),
        (Tab::Projects, state.projects.on),
        (Tab::Servers, state.servers.is_on()),
        (Tab::Stats, true),
    ];
    let shown = all.into_iter().filter(|(_, shows)| *shows);
    shown.map(|(tab, _)| tab).collect()
}

/// The digit that opens a tab with Alt. Servers and Stats keep theirs with
/// and without Projects.
pub fn digit_of(tab: Tab, state: &DeckUi) -> usize {
    match tab {
        Tab::Chats => 1,
        Tab::Inbox => 2,
        Tab::Tasks => 3,
        Tab::Projects => 4,
        Tab::Servers => 5,
        Tab::Stats if state.servers.is_on() => 6,
        Tab::Stats => 5,
    }
}

/// Ctrl+Tab (Some(false)) or Ctrl+Shift+Tab (Some(true)).
fn switch_pressed(ui: &Ui) -> Option<bool> {
    ui.ctx().input(|i| {
        i.events.iter().find_map(|event| match event {
            egui::Event::Key {
                key: Key::Tab,
                pressed: true,
                modifiers,
                ..
            } if modifiers.ctrl => Some(modifiers.shift),
            _ => None,
        })
    })
}
