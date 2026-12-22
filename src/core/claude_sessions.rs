//! What each Claude Code chat in the Claude desktop app is doing, and how
//! old it is, for Custom WindowDeck's Claude cards. Read only, from the
//! app's own session files:
//! `%APPDATA%\Claude\claude-code-sessions\*\*\local_*.json`, and
//! `%APPDATA%\Claude\session-popouts.json` for the titles of popped-out
//! windows, or the same files in `%LOCALAPPDATA%\Claude-Data\<package>` with a
//! newer app. The app may change these files at any update: a missing field
//! means "no status" for that chat, never a crash or a wrong colour.
//!
//! The engine reads the files on a thread of its own, at most every few
//! seconds, and only when someone asks (Principle 5).

use std::sync::Arc;

use crate::core::agents::claude;

mod card;
mod matching;
#[cfg(test)]
mod tests;

pub use card::{card_after, Card, OnServer, Status};
pub use deck_engine::age::*;
pub use deck_engine::claude::sessions::files::READ_EVERY;
pub use deck_engine::claude::sessions::*;
pub use deck_engine::time::now_ms;
pub use matching::*;

/// The sessions read last, without archived ones, and the popped-out
/// windows. Empty until the first read has finished.
pub fn sessions() -> (Arc<Vec<Session>>, Arc<Vec<Popout>>) {
    claude().sessions()
}

/// The sessions read last, archived ones too, that `wanted` picks.
pub fn sessions_where(wanted: impl Fn(&Session) -> bool) -> Vec<Session> {
    claude().sessions_where(wanted)
}

/// Starts reading the files again on a thread of its own, unless a read
/// runs now or the last one is younger than `READ_EVERY`. Never waits.
pub fn read_soon() {
    claude().read_soon();
}

/// Reads the session files on this thread and waits for it: for a command
/// line that runs once (`wincraft tasks list`), never for the UI.
pub fn read_now() {
    claude().read_now();
}
