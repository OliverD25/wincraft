//! When the file of the open tabs is read and written, and with it the file
//! of the notes that were begun.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::super::demo;
use super::super::window::{DeckUi, Pick};
use super::store;
use crate::core::clock;

/// The file is written when nothing changed for this long.
pub const RESTS: Duration = Duration::from_millis(500);

/// Reads the saved tabs, once. The one used last is picked when no chat is.
pub fn load(state: &mut DeckUi) {
    if state.chat_tabs.file.is_none() && !demo::on() {
        load_from(state, store::path(), clock::now_ms());
        state.page.walk.drafts.load();
    }
}

pub(super) fn load_from(state: &mut DeckUi, file: PathBuf, now: u64) {
    let saved = store::load(&file);
    let tabs = &mut state.chat_tabs;
    tabs.row.now_ms = now;
    store::restore(&mut tabs.row, &saved);
    tabs.told = saved.told;
    tabs.saved_rev = tabs.row.rev + state.page.walk.drafts.rev;
    if saved.tabs.iter().any(|tab| tab.used_ms == 0) {
        // Of an older version: the time their age counts from is saved now.
        tabs.row.rev += 1;
    }
    tabs.file = Some(file);
    if state.selected.is_none() {
        state.selected = saved.picked.clone().map(Pick::Chat);
    }
    state.chat_tabs.written = saved;
}

/// Saves the tabs and the notes a moment after they changed.
pub fn save_soon(ctx: &egui::Context, state: &mut DeckUi) {
    let tabs = &mut state.chat_tabs;
    let rev = tabs.row.rev + state.page.walk.drafts.rev;
    if tabs.file.is_none() || rev == tabs.saved_rev {
        return;
    }
    let since = match tabs.unsaved {
        Some((of, since)) if of == rev => since,
        _ => Instant::now(),
    };
    tabs.unsaved = Some((rev, since));
    let waited = since.elapsed();
    if waited < RESTS {
        ctx.request_repaint_after(RESTS - waited);
        return;
    }
    save_now(state);
}

/// Saves the tabs and the notes when they changed.
pub fn save_now(state: &mut DeckUi) {
    let drafts = &mut state.page.walk.drafts;
    drafts.save();
    let tabs = &mut state.chat_tabs;
    let Some(file) = tabs.file.as_ref() else {
        return;
    };
    let saved = store::of(&tabs.row, tabs.told);
    if !saved.is_like(&tabs.written) {
        store::save(file, &saved);
        tabs.written = saved;
    }
    tabs.saved_rev = tabs.row.rev + drafts.rev;
    tabs.unsaved = None;
}
