//! What ClaudeDeck lists (`deck_engine::list::model`), and the one part that
//! knows a session of the Claude app and its window.

pub use deck_engine::claude::sessions::project_folder;
pub use deck_engine::list::model::*;

use deck_engine::chats::WindowRef;

use crate::core::claude_sessions::{self, Session};
use crate::core::claude_windows::ChatWindow;

/// `chat_after` without a transcript.
#[cfg(test)]
pub fn chat(
    session: &Session,
    window: Option<&ChatWindow>,
    jobs: (usize, Option<u64>),
    times: (u64, u64),
) -> Chat {
    chat_after(session, window, jobs, times, Default::default())
}

/// The chat for a session, with its window (if open), its running
/// background jobs (how many, and the start of the oldest) and what the
/// transcript tells about the last turn.
pub fn chat_after(
    session: &Session,
    window: Option<&ChatWindow>,
    jobs: (usize, Option<u64>),
    (now, cold_ms): (u64, u64),
    transcript: claude_sessions::Transcript,
) -> Chat {
    let activity = claude_sessions::activity(session, jobs, transcript.at(now));
    let wait = window.and_then(ChatWindow::wait);
    Chat {
        window: window.map(|w| WindowRef::from(w.hwnd)),
        fork: session.fork(),
        ..Chat::new(&session.record(), &activity, wait.as_ref(), (now, cold_ms))
    }
}
