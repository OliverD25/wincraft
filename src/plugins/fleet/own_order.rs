//! The first start with the user's own order in the groups (2027-01-02):
//! the order on the screen, the newest message first, is written into every
//! group once (`deck_engine::list::own_order`). After that only the user
//! moves a chat in a group.
//!
//! The steps: a copy of the list's file (only for safety, it proves
//! nothing), the sorted list with its mark, and a small file that says the
//! move is done. A stop after any of them is safe: a list with no mark and
//! no such file was not moved. The small file is there for an older version,
//! which drops the mark when it writes the list. While a step fails the list
//! stays as it was, in the file and on the screen.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use deck_engine::agent::AgentChat;
use deck_engine::files::strip_bom;
use deck_engine::list::own_order;

use crate::core::app::app;
use crate::core::config;

use super::open_app;
use super::store::{self, Saved};
use super::window::DeckUi;

/// The last turn of some chats is never read. This long after the first
/// chats came the order is written with the times there are.
const READ_FOR: Duration = Duration::from_secs(20);
/// After a failure: the next try by itself, and when the user moves a chat.
const AGAIN: Duration = Duration::from_secs(60);
const AGAIN_BY_HAND: Duration = Duration::from_secs(5);

/// What this run of the app knows of the move.
#[derive(Default)]
pub(super) struct Once {
    /// When the first chats were listed.
    pub(super) listed: Option<Instant>,
    pub(super) tried: Option<Instant>,
    told: bool,
}

impl Once {
    fn may_try(&self, after: Duration) -> bool {
        self.tried.is_none_or(|at| at.elapsed() >= after)
    }
}

/// Right after the list was read from its file at `path`: the mark and the
/// small file each bring back the other.
pub(super) fn begin(state: &mut DeckUi, path: &Path) {
    let done = done_of(path);
    match (state.saved.own_order, done.exists()) {
        (true, false) if state.writable => mark(&done),
        (false, true) => state.saved.own_order = true,
        _ => {}
    }
}

/// Writes the order as soon as the chats and their times are read. Called
/// after each read; it does nothing once it is done.
pub(super) fn step(state: &mut DeckUi, known: &[AgentChat], now: u64) {
    if let Some(words) = step_at(state, known, now, &store::path()) {
        open_app::say(app().list_words(&words));
    }
}

/// The step with the list's file at `path`. What to tell the user, if
/// anything: the list looks as before, so only a failure is told.
pub(super) fn step_at(
    state: &mut DeckUi,
    known: &[AgentChat],
    now: u64,
    path: &Path,
) -> Option<String> {
    if state.written.is_none() || !own_order::wanted(&state.saved) {
        return None;
    }
    if !state.chats.is_empty() {
        state.own_order.listed.get_or_insert_with(Instant::now);
    }
    if !state.own_order.may_try(AGAIN) {
        return None;
    }
    let listed = state.own_order.listed;
    let long = listed.is_some_and(|at| at.elapsed() >= READ_FOR);
    let read = listed.is_some() && (long || own_order::is_read(known, &state.saved, now));
    if read || !own_order::has_chats(&state.saved) {
        return run(state, path);
    }
    None
}

/// Writes the order now, before the user or an agent moves a chat: a place
/// among the others means nothing in the old order. False while that cannot
/// be done yet.
pub(super) fn settle(state: &mut DeckUi) -> bool {
    let can = state.written.is_some() && !state.chats.is_empty();
    if can && own_order::wanted(&state.saved) && state.own_order.may_try(AGAIN_BY_HAND) {
        if let Some(words) = run(state, &store::path()) {
            open_app::say(app().list_words(&words));
        }
    }
    state.saved.own_order
}

/// A list was copied over this one from the other app, whose file is
/// `source`. It has its own state of the move.
pub(super) fn copied(state: &mut DeckUi, path: &Path, source: &Path) {
    state.own_order = Once::default();
    if !state.saved.own_order && done_of(source).exists() {
        state.saved.own_order = true;
    }
    if state.saved.own_order {
        return;
    }
    let done = done_of(path);
    if done.exists() {
        if let Err(err) = std::fs::remove_file(&done) {
            log::warn!("Fleet: could not remove {}: {err}", done.display());
        }
    }
    if !state.chats.is_empty() {
        run(state, path);
    }
}

/// The move. The list changes only when its file did; a file that may not be
/// written (from a newer version, or one that could not be copied for
/// `one_list`) stays, and then the order holds for this run.
fn run(state: &mut DeckUi, path: &Path) -> Option<String> {
    let mut sorted = state.saved.clone();
    own_order::apply(&mut sorted, &state.chats);
    if state.writable {
        state.own_order.tried = Some(Instant::now());
        if let Err(err) = write(path, &sorted) {
            log::warn!("Fleet: the order of the groups is not written yet: {err}");
            let told = std::mem::replace(&mut state.own_order.told, true);
            return (!told).then(|| failed(&err));
        }
        state.written = Some(sorted.clone());
    }
    state.saved = sorted;
    None
}

fn write(path: &Path, sorted: &Saved) -> Result<(), String> {
    keep(path)?;
    let text = store::text(sorted).ok_or("the list has no text")?;
    write_sure(path, &text)?;
    mark(&done_of(path));
    Ok(())
}

/// Copies the list's file, in place of a copy from a try before. A file that
/// has the mark was written by a try that only looked like a failure, and
/// the copy from before it stays.
fn keep(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let old = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
    let read = serde_json::from_str::<Saved>(strip_bom(&old));
    if read.is_ok_and(|saved| saved.own_order) {
        return Ok(());
    }
    write_sure(&copy_of(path), &old)
}

fn write_sure(path: &Path, text: &str) -> Result<(), String> {
    config::write_atomic(path, text)?;
    match std::fs::read_to_string(path) {
        Ok(read) if read == text => Ok(()),
        Ok(_) => Err(format!("{} has another text", path.display())),
        Err(err) => Err(err.to_string()),
    }
}

/// Without the small file the next start makes it, from the list's mark.
fn mark(done: &Path) {
    if let Err(err) = write_sure(done, "{ \"own_order\": \"written\" }\n") {
        log::warn!("Fleet: could not write {}: {err}", done.display());
    }
}

pub(super) fn copy_of(path: &Path) -> PathBuf {
    path.with_extension("before-own-order.json")
}

pub(super) fn done_of(path: &Path) -> PathBuf {
    path.with_extension("own-order-done.json")
}

fn failed(err: &str) -> String {
    format!(
        "Fleet could not save the order of the chats in your groups. Nothing in your list changed, and Fleet tries again by itself. Until then a chat cannot be moved inside a group. ({err})"
    )
}
