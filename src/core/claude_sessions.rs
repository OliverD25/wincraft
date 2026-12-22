//! What each Claude Code chat in the Claude desktop app is doing, and how
//! old it is, for Custom WindowDeck's Claude cards. Read only, from the
//! app's own session files:
//! `%APPDATA%\Claude\claude-code-sessions\*\*\local_*.json`, and
//! `%APPDATA%\Claude\session-popouts.json` for the titles of popped-out
//! windows. The app may change these files at any update: a missing field
//! means "no status" for that chat, never a crash or a wrong colour.
//!
//! The files are big (some hold hundreds of KB of tool lists), so they are
//! read on a thread of their own, at most every few seconds, and only when
//! WindowDeck asks (Principle 5). A file is parsed again only when its
//! modified time changed.

use std::time::Duration;

mod card;
mod matching;
mod read;
#[cfg(test)]
mod tests;

pub use card::{card_after, Card, OnServer, Status};
pub use deck_engine::age::*;
pub use deck_engine::claude::sessions::*;
pub use deck_engine::time::now_ms;
pub use matching::*;
pub use read::{read_now, read_soon, sessions, sessions_where};

/// The files are read again at most this often.
pub const READ_EVERY: Duration = Duration::from_secs(3);
