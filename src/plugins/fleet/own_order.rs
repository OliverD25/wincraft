//! The first start with the user's own order in the groups (2027-01-02):
//! the order on the screen, the newest message first, is written into every
//! group once (`deck_engine::list::own_order`). After that only the user
//! moves a chat in a group.
//!
//! The list's file is copied first. The copy also says that the move was
//! made: an older version drops the mark in the list when it writes the
//! file, and then the chats stay as they are. So a list with nothing in its
//! groups gets its copy too.

use std::path::{Path, PathBuf};
use std::time::Duration;

use deck_engine::agent::AgentChat;
use deck_engine::list::own_order;

use crate::core::app::app;
use crate::core::config;

use super::one_list::keep_copy;
use super::open_app;
use super::store;
use super::window::DeckUi;

/// The last turn of some chats is never read. After this long the order is
/// written with the times there are.
const READ_FOR: Duration = Duration::from_secs(20);

/// Writes the order as soon as the chats and their times are read. Called
/// after each read; it does nothing once it is done.
pub(super) fn step(state: &mut DeckUi, known: &[AgentChat], now: u64) {
    if state.written.is_none() || !own_order::wanted(&state.saved) {
        return;
    }
    let long = state.started.is_some_and(|at| at.elapsed() >= READ_FOR);
    let read = !state.chats.is_empty() && (long || own_order::is_read(known, &state.saved, now));
    if read || !own_order::has_chats(&state.saved) {
        run(state);
    }
}

/// Writes the order now, before the user or an agent moves a chat: a place
/// among the others means nothing in the old order. False while that cannot
/// be done yet.
pub(super) fn settle(state: &mut DeckUi) -> bool {
    let can = state.written.is_some() && !state.chats.is_empty();
    if can && own_order::wanted(&state.saved) {
        run(state);
    }
    state.saved.own_order
}

fn run(state: &mut DeckUi) {
    if let Some(words) = step_at(state, &store::path()) {
        open_app::say(app().list_words(&words));
    }
}

/// The move with the list's file at `path`. What to tell the user, if
/// anything: the list looks as before, so only a failure is told.
pub(super) fn step_at(state: &mut DeckUi, path: &Path) -> Option<String> {
    let copy = copy_of(path);
    if copy.exists() {
        // An older version wrote the list since.
        state.saved.own_order = true;
        return None;
    }
    let kept = match state.writable {
        true => keep(path, &copy, state),
        false => Ok(()),
    };
    own_order::apply(&mut state.saved, &state.chats);
    let err = kept.err()?;
    state.writable = false;
    log::error!("Fleet: no copy of the list, so its file stays as it is: {err}");
    Some(failed(&err))
}

pub(super) fn copy_of(path: &Path) -> PathBuf {
    path.with_extension("before-own-order.json")
}

fn keep(path: &Path, copy: &Path, state: &DeckUi) -> Result<(), String> {
    if path.exists() {
        return keep_copy(path, copy).map(|_| ());
    }
    let text = store::text(&state.saved).ok_or("the list has no text")?;
    config::write_atomic(copy, &text)
}

fn failed(err: &str) -> String {
    format!(
        "Fleet could not copy your list, so it did not change the file. What you change in the list now is not saved. The next start of Fleet tries again. ({err})"
    )
}
