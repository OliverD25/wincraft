//! Where the user's arrangement of the list is kept, and writing it. What
//! the file holds and how it is read is `deck_engine::list::store`.

use std::path::{Path, PathBuf};

pub use deck_engine::list::store::*;

use crate::core::config;

pub fn path() -> PathBuf {
    config::plugins_dir().join("claude_deck.list.json")
}

pub fn save(path: &Path, saved: &Saved) {
    let Some(text) = text(saved) else {
        return;
    };
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("Fleet: could not save the list's order: {err}");
    }
}
