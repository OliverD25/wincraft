//! The tab Projects: the projects with the newest message on top, each with
//! its active threads as thin lines. The rows rest while the user is at them,
//! as in the list (`list::hold`). The app's copy can be minutes old, so a
//! project says how old it is, and the tab has no count.

use std::cmp::Reverse;
use std::sync::Arc;

use deck_engine::spaces::{Space, Spaces};
use egui::Ui;

use crate::core::ui_bridge::HostChannel;

use super::super::list::{hold, rows_of, LIST_BOTTOM_PAD, LIST_TOP_PAD};
use super::super::model::Line;
use super::super::rows::Look;
use super::super::sizes;
use super::super::window::{empty_words, DeckUi};
use super::{rows, words};

#[derive(Default)]
pub struct Listed {
    lines: Arc<Vec<Line>>,
    /// What the lines were made from.
    of: Option<Arc<Spaces>>,
    /// The projects by id, as they stand.
    order: Vec<String>,
    /// How often the order changed.
    pub moved: u64,
    /// Another order waits until the rows may move.
    pub late: bool,
}

/// Makes the lines again when something new was read, or when rows that
/// waited may move.
pub fn track(state: &mut DeckUi) {
    let (projects, rests) = (&mut state.projects, state.rows_rest);
    let listed = &mut projects.listed;
    let same = match (&listed.of, &projects.found) {
        (Some(of), Some(found)) => Arc::ptr_eq(of, found),
        (of, found) => of.is_none() && found.is_none(),
    };
    if same && (!listed.late || rests) {
        return;
    }
    let mut spaces: Vec<&Space> = match projects.found.as_deref() {
        Some(Spaces::Found(spaces)) => spaces.iter().collect(),
        _ => Vec::new(),
    };
    spaces.sort_by_key(|space| Reverse(space.newest));
    let ids = |spaces: &[&Space]| -> Vec<String> {
        spaces.iter().map(|space| space.id.clone()).collect()
    };
    let wanted = ids(&spaces);
    if rests {
        let place = |id: &String| listed.order.iter().position(|one| one == id);
        spaces.sort_by_key(|space| place(&space.id).unwrap_or(usize::MAX));
    }
    let order = ids(&spaces);
    listed.late = order != wanted;
    if order != listed.order {
        listed.order = order;
        listed.moved += 1;
    }
    listed.lines = Arc::new(
        spaces
            .into_iter()
            .flat_map(rows::family)
            .map(Line::Space)
            .collect(),
    );
    listed.of.clone_from(&projects.found);
}

pub fn lines(state: &DeckUi) -> Arc<Vec<Line>> {
    Arc::clone(&state.projects.listed.lines)
}

/// One frame of the tab.
pub fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let says = match state.projects.found.as_deref() {
        // The first read takes a moment.
        None => return,
        Some(Spaces::Unreadable(_)) => Some(words::unreadable()),
        Some(Spaces::Found(spaces)) => spaces.is_empty().then(words::none),
    };
    if let Some(says) = says {
        empty_words(ui, look.tokens, &says);
        return;
    }
    let lines = lines(state);
    let shown = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let top = ui.max_rect().top();
            let pads = (LIST_TOP_PAD, LIST_BOTTOM_PAD);
            if !rows_of(ui, &lines, look, state, to_host, pads).0 {
                state.menu_for = None;
            }
            top
        });
    hold::put_back(ui, &shown, state);
    sizes::scrolled(ui, shown);
}
