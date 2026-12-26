//! The Claude app's projects in the list (a small beta): the group "Claude
//! Projects" with a row per project, and under it the threads that work or
//! wait for the user. Off until the user turns the setting on; while it is
//! off nothing of the app's copy is read. A row only says and opens: it is
//! in no count, on no other tab, and nothing pops up for it.
//!
//! - `read`: the thread that reads the copy while the setting is on.
//! - `rows`: the lines of the group, and where they go in the list.
//! - `draw`: a row, the icon and the "beta" mark.
//! - `page`: the right part while a row is picked.
//! - `words`: what they say.

pub(super) mod draw;
pub(super) mod page;
mod read;
pub(super) mod rows;
#[cfg(test)]
pub mod tests;
mod words;

use std::sync::Arc;

use deck_engine::claude::app_projects::Reader;
use deck_engine::claude::AGENT;
use deck_engine::list::spaces::SpaceLine;
use deck_engine::spaces::Spaces;
use windows_sys::Win32::Foundation::HWND;

use crate::core::{agents, claude_app};

use super::demo;
use super::edit;
use super::menu::{Choice, Item};
use super::open_app;
use super::window::{DeckUi, Pick};
use super::Settings;
use read::{Poller, Wake};

pub use deck_engine::list::spaces::{place, GROUP_ID};

pub const KEY: &str = "claude_projects";
pub const LABEL: &str = "Claude Projects (beta)";
pub const HELP: &str =
    "Lists the Claude app's projects and their active threads. Fleet only reads them.";
/// The name of the group.
pub const NAME: &str = "Claude Projects";

/// "2 projects", in the header of the folded group.
pub(super) use words::projects as projects_label;

/// The menu of a row.
pub(super) const ITEMS: [Item; 2] = [Item::OpenInApp, Item::Copy];

#[derive(Default)]
pub struct Projects {
    poller: Option<Poller>,
    /// What the last read found; None before it.
    pub(super) found: Option<Arc<Spaces>>,
    /// The row the right part is about: the one picked last.
    page: Option<String>,
}

impl Projects {
    /// Starts and stops the reading with the setting, and takes what was
    /// read. It never waits for the disk.
    pub(super) fn tick(&mut self, on: bool, wake: Wake) {
        if demo::on() {
            let now = crate::core::clock::now_ms();
            let made = || Arc::new(demo::spaces(now));
            self.found = on.then(|| self.found.take().unwrap_or_else(made));
            return;
        }
        self.tick_with(on, || {
            let mut reader = Reader::new(agents::app_folder()?);
            Poller::start(move || reader.read(), wake)
        });
    }

    fn tick_with(&mut self, on: bool, start: impl FnOnce() -> Option<Poller>) {
        if !on {
            self.poller = None;
            self.found = None;
            return;
        }
        if self.poller.is_none() {
            self.poller = start();
        }
        if let Some(latest) = self.poller.as_ref().and_then(Poller::latest) {
            self.found = Some(latest);
        }
    }
}

/// What the list shows of the projects: nothing while the setting is off,
/// before the first read, in mini mode, or while the list shows another
/// agent's chats only.
pub(super) fn shown(state: &DeckUi, settings: &Settings) -> Option<Arc<Spaces>> {
    let other_agent = state.agents.only(settings.mini).is_some_and(|a| a != AGENT);
    if !settings.projects || settings.mini || other_agent {
        return None;
    }
    state.projects.found.clone()
}

pub(super) fn pick_of(line: &SpaceLine) -> Option<Pick> {
    line.key().map(Pick::Space)
}

/// The row picked by `key`, also while its group is folded.
pub(super) fn find(state: &DeckUi, key: &str) -> Option<SpaceLine> {
    let Some(Spaces::Found(spaces)) = state.projects.found.as_deref() else {
        return None;
    };
    rows::all(spaces).find(|line| line.key().as_deref() == Some(key))
}

/// Opens the project or the thread in the Claude app through its link.
pub(super) fn open(line: &SpaceLine) {
    let Some(link) = line.link() else {
        return;
    };
    #[cfg(test)]
    tests::OPENED.with_borrow_mut(|opened| opened.push(link.to_string()));
    open_app::open_once(line.name(), open_app::show_failed_notice, |finished| {
        claude_app::show_page_then(link, finished)
    });
}

fn copy(state: &DeckUi, line: &SpaceLine) {
    // A test never touches the user's clipboard.
    #[cfg(test)]
    tests::COPIED.with_borrow_mut(|copied| copied.push(line.name().to_string()));
    if !cfg!(test) {
        crate::core::clipboard::put_text(state.window as HWND, line.name());
    }
}

/// The list's keys on a picked row.
pub(super) fn pressed(state: &DeckUi, key: &str, (enter, copies): (bool, bool)) {
    let Some(line) = find(state, key).filter(|_| enter || copies) else {
        return;
    };
    if enter {
        open(&line);
    }
    if copies {
        copy(state, &line);
    }
}

/// A pick in a row's menu.
pub(super) fn chosen(state: &DeckUi, line: &SpaceLine, choice: &Choice) {
    match choice {
        Choice::Open => open(line),
        Choice::Copy => copy(state, line),
        _ => {}
    }
}

/// The menu of the group's header: folding and moving. Its name is fixed,
/// and it has no colour and no icon of the user's.
pub(super) fn group_items(folded: bool) -> Vec<Item> {
    let mut items = super::menu::favorites_items(folded);
    items.extend([Item::Separator, Item::MoveUp, Item::MoveDown]);
    items
}

/// Moves a group one place up or down. The place of the projects does not
/// count while they do not show, or the key would seem to do nothing.
pub(super) fn step_group(state: &mut DeckUi, id: &str, up: bool) {
    let before = |state: &DeckUi| {
        let mut both = state.saved.groups.iter().map(|group| group.id.as_str());
        both.find(|at| *at == id || *at == GROUP_ID) == Some(GROUP_ID)
    };
    let first = before(state);
    edit::step_group(&mut state.saved, id, up);
    let passed = id != GROUP_ID && before(state) != first;
    if passed && state.projects.found.is_none() {
        edit::step_group(&mut state.saved, id, up);
    }
}
