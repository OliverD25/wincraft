//! The first start with the list of 2026-12-30: the groups that Fleet made
//! by itself go, and their chats stand in "All chats"
//! (`deck_engine::list::one_list`). The file of the old list is copied
//! before the first change. Without a copy nothing is written in this run.

use std::path::{Path, PathBuf};

use deck_engine::list::one_list;

use crate::core::app::app;
use crate::core::config;

use super::open_app;
use super::store;
use super::window::DeckUi;

/// Makes the move when the list still has the old form, and says so once.
/// Called on each frame; it does nothing after that.
pub(super) fn step(state: &mut DeckUi) {
    if state.written.is_none() || !one_list::wanted(&state.saved) {
        return;
    }
    if let Some(words) = step_at(state, &store::path()) {
        open_app::say(app().list_words(&words));
    }
}

/// The move with the list's file at `path`. What to tell the user, if
/// anything.
pub(super) fn step_at(state: &mut DeckUi, path: &Path) -> Option<String> {
    let had_groups = one_list::had_groups(&state.saved);
    one_list::apply(&mut state.saved);
    if !state.writable {
        return None;
    }
    let copy = copy_of(path);
    match keep_copy(path, &copy) {
        Ok(true) if had_groups => Some(done(&copy)),
        Ok(_) => None,
        Err(err) => {
            state.writable = false;
            log::error!("Fleet: no copy of the old list, so its file stays as it is: {err}");
            Some(failed(&err))
        }
    }
}

/// Where the old list is kept, beside the file at `path`.
fn copy_of(path: &Path) -> PathBuf {
    path.with_extension("before-one-list.json")
}

/// Copies the file, unless there is no file or a copy from before. Whether the copy was
/// made now; false when there was nothing to do.
pub(super) fn keep_copy(path: &Path, copy: &Path) -> Result<bool, String> {
    if copy.exists() || !path.exists() {
        return Ok(false);
    }
    let read = |path: &Path| std::fs::read_to_string(path).map_err(|err| err.to_string());
    let old = read(path)?;
    config::write_atomic(copy, &old)?;
    if read(copy)? != old {
        return Err("the copy is not the same as the list".to_string());
    }
    log::info!("Fleet: kept the old list as {}", copy.display());
    Ok(true)
}

fn done(copy: &Path) -> String {
    format!(
        "Your chats have a new order. Your own groups stay. All other chats are in All chats, with the newest message on top. Cold chats is gone, and no chat is lost. The old list is kept in {}.",
        copy.display()
    )
}

fn failed(err: &str) -> String {
    format!(
        "Fleet could not copy your old list, so it did not change the file. The list shows the new order, but what you change in it now is not saved. The next start of Fleet tries again. ({err})"
    )
}
