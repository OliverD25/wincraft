//! What the engine read of the shown chats' transcripts
//! (`deck_engine::claude::transcripts`): their running jobs, last turns,
//! finished replies and ssh calls.

use std::sync::Arc;

use crate::core::agents::claude;
use crate::core::claude_launches::Launch;
use crate::core::claude_turns::{Reply, Turn};

#[cfg(test)]
pub use deck_engine::claude::jobs::Scan;

/// Names the chats whose windows are shown now (their `cliSessionId`s);
/// only these are read at the next refresh.
pub fn want(ids: Vec<String>) {
    claude().transcripts.want(ids);
}

/// The same as `want`, for ClaudeDeck's list. The two lists are kept
/// apart, so neither window drops the other's chats.
pub fn want_for_deck(ids: Vec<String>) {
    claude().transcripts.want_for_deck(ids);
}

/// How the last turn of ClaudeDeck's chat with this `cliSessionId` ended.
pub fn turn(cli_session_id: &str) -> Option<Turn> {
    claude().transcripts.turn(cli_session_id)
}

/// The finished replies of ClaudeDeck's chat, oldest first.
pub fn replies(cli_session_id: &str) -> Option<Arc<Vec<Reply>>> {
    claude().transcripts.replies(cli_session_id)
}

/// The ssh calls of the last week of ClaudeDeck's chat, oldest first.
pub fn launches(cli_session_id: &str) -> Option<Arc<Vec<Launch>>> {
    claude().transcripts.launches(cli_session_id)
}

/// The running jobs of the chat: how many, and the start of the oldest.
pub fn running(cli_session_id: &str, now: u64) -> (usize, Option<u64>) {
    claude().transcripts.running(cli_session_id, now)
}
