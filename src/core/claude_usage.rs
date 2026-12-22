//! How many tokens each Claude Code chat used, as the engine counts them
//! (`deck_engine::claude::usage::reader`), and what only this PC can tell:
//! the local day and where the book is kept.

use std::path::PathBuf;

pub use deck_engine::claude::usage::parse::Tokens;
pub use deck_engine::claude::usage::reader::{Reader, Snapshot};
pub use deck_engine::claude::usage::tally::{ChatUse, Span};
pub use deck_engine::time::{day_number, weekday, Slot};

#[cfg(test)]
pub use deck_engine::claude::usage::{reader::Progress, tally};

use crate::core::{clock, config};

pub const FILE: &str = "claude_deck.usage.json";
const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// The local day and hour of a moment in Unix ms.
pub fn local_slot(at_ms: u64) -> Slot {
    match clock::local((at_ms / 1000) as i64) {
        Some(t) => (
            day_number(i32::from(t.year), u32::from(t.month), u32::from(t.day)),
            t.hour.min(23) as u8,
        ),
        None => ((at_ms / DAY_MS) as i32, ((at_ms / 3_600_000) % 24) as u8),
    }
}

pub fn book_path() -> PathBuf {
    config::plugins_dir().join(FILE)
}

#[cfg(test)]
mod tests;
