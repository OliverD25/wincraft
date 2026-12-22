//! What the engine read of the shown chats' transcripts
//! (`deck_engine::claude::transcripts`), for WindowDeck's cards: their
//! running jobs and last turns.

use crate::core::agents::claude;
use crate::core::claude_turns::Turn;

/// Names the chats whose windows are shown now (their `cliSessionId`s);
/// only these are read at the next refresh.
pub fn want(ids: Vec<String>) {
    claude().transcripts.want(ids);
}

/// How the last turn of ClaudeDeck's chat with this `cliSessionId` ended.
pub fn turn(cli_session_id: &str) -> Option<Turn> {
    claude().transcripts.turn(cli_session_id)
}

/// The running jobs of the chat: how many, and the start of the oldest.
pub fn running(cli_session_id: &str, now: u64) -> (usize, Option<u64>) {
    claude().transcripts.running(cli_session_id, now)
}
