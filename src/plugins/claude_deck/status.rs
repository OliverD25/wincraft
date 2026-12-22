//! The statuses ClaudeDeck tells beyond WindowDeck's (Done, not seen;
//! Stopped; Failed) and the words of a row's text line and hover panel.
//! Pure code: the evidence comes from `data.rs`.
//!
//! The rules, and why (real files read on 2026-11-12):
//! - **Stopped**: the chat is idle and its transcript's last record is the
//!   user's stop (`End::Interrupted`).
//! - **Failed**: the chat is idle and its last record is a failed request.
//! - Both only while the chat is under a day old (fresh or cooling): an old
//!   stop matters less than how old the chat is, so it stays Idle.
//! - **Done, not seen**: the chat is idle, its last record is a reply (or
//!   the transcript was not read), its turn ended while ClaudeDeck was open
//!   and watching, and since then neither was its window seen in front nor
//!   does the session's `lastFocusedAt` come after the end. `lastFocusedAt`
//!   alone cannot say "not seen": the app writes it when a window opens (11
//!   chats got the same second at the app's start) and not while the user
//!   types in a window already in front. So a turn that ended while
//!   ClaudeDeck was closed stays Idle.
//! - **Working, by the transcript**: the session file says idle, the chat
//!   was active in the last hour, and the transcript's last record is a
//!   message or a tool. The session file is wrong after a message sent in
//!   the middle of a turn.
//! - `interruptedAwaitingPerson` was null in all 40 newest session files, so
//!   it is not used.

use std::collections::HashMap;

use deck_engine::agent::{AgentChat, End, Last, Told};

use crate::core::claude_sessions::Age;
use crate::core::claude_turns::{first_sentence, last_question};
use crate::core::claude_windows::ChatWindow;

use super::labels::{approval_line, FAILED_LINE, LAST, STOPPED_LINE, THINKING, UNKNOWN_LINE};
use super::model::{Chat, Mark};

/// What ClaudeDeck itself saw of a chat's window.
#[derive(Clone, Copy, Debug, Default)]
pub struct Evidence {
    /// Since when ClaudeDeck has watched which window is in front.
    pub watching_since: Option<u64>,
    /// When the chat's window was last seen in front.
    pub looked_at: Option<u64>,
}

/// Which chat windows the user had in front, while ClaudeDeck is open.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    since: Option<u64>,
    looked: HashMap<String, u64>,
}

impl Seen {
    /// Notes the window in front now.
    pub fn note(&mut self, windows: &[ChatWindow], front: isize, now: u64) {
        self.since.get_or_insert(now);
        if front == 0 {
            return;
        }
        for window in windows.iter().filter(|window| window.hwnd == front) {
            self.looked.insert(window.session_id.clone(), now);
        }
    }

    pub fn evidence(&self, session_id: &str) -> Evidence {
        Evidence {
            watching_since: self.since,
            looked_at: self.looked.get(session_id).copied(),
        }
    }
}

/// The chat with its full status and its words.
pub fn refine(mut chat: Chat, known: &AgentChat, evidence: &Evidence) -> Chat {
    let told = &known.told;
    let last = told.last.as_ref();
    // The session file can say "idle" in the middle of a turn: the app
    // writes a turn edge when a message sent during the turn is handed to
    // Claude (seen on 2026-11-12). The transcript knows better: a turn whose
    // last record is a message or a tool is still open. Only while the chat
    // was active in the last hour, so a turn cut off by a crash does not
    // show Working for ever.
    if chat.mark == Mark::Idle(Age::Fresh) && last.is_some_and(|last| open(last.end)) {
        chat.mark = Mark::Working;
        chat.since = told.asked_at;
    }
    if let Mark::Idle(age) = chat.mark {
        let recent = matches!(age, Age::Fresh | Age::Cooling);
        let ended = told.turned_at.or(known.record.last_activity);
        match last.map(|last| last.end) {
            Some(End::Interrupted) if recent => {
                chat.mark = Mark::Stopped;
                chat.since = ended;
            }
            Some(End::Failed) if recent => {
                chat.mark = Mark::Failed;
                chat.since = ended;
            }
            Some(End::Replied) | None if not_seen(told, evidence) => {
                chat.mark = Mark::DoneNotSeen;
                chat.since = told.turned_at;
            }
            _ => {}
        }
    }
    chat.text = line_text(chat.mark, last);
    chat.full = full_text(chat.mark, last);
    chat
}

/// Whether the transcript's last record means Claude is still at work.
fn open(end: End) -> bool {
    matches!(end, End::UserMessage | End::ToolCalled | End::ToolDone)
}

/// The turn ended while ClaudeDeck watched, and the user has not had the
/// chat in front since.
fn not_seen(told: &Told, evidence: &Evidence) -> bool {
    let (Some(end), Some(watching)) = (told.turned_at, evidence.watching_since) else {
        return false;
    };
    end >= watching
        && told.focused_at.is_none_or(|focused| focused < end)
        && evidence.looked_at.is_none_or(|looked| looked < end)
}

fn text(turn: Option<&Last>) -> Option<&str> {
    turn.and_then(|turn| turn.text.as_deref())
}

fn last(turn: Option<&Last>) -> Option<String> {
    text(turn)
        .map(first_sentence)
        .filter(|sentence| !sentence.is_empty())
}

/// The one line under the name.
pub fn line_text(mark: Mark, turn: Option<&Last>) -> Option<String> {
    match mark {
        Mark::NeedsApproval => Some(approval_line(turn.and_then(|t| t.tool.as_ref()))),
        Mark::AsksYou => turn
            .and_then(|t| t.question.clone())
            .or_else(|| text(turn).and_then(last_question))
            .or_else(|| last(turn)),
        Mark::Working => turn.map(|turn| match (turn.end, &turn.tool) {
            (End::ToolCalled, Some(tool)) => tool.doing.clone(),
            _ => THINKING.to_string(),
        }),
        Mark::DoneNotSeen => last(turn),
        Mark::Background | Mark::Idle(_) | Mark::ServerJob(_) => {
            last(turn).map(|sentence| format!("{LAST}{sentence}"))
        }
        // Set with the server's name where the wait is found (`data`).
        Mark::WaitsOnServer => None,
        Mark::Stopped => Some(STOPPED_LINE.to_string()),
        Mark::Failed => Some(last(turn).unwrap_or_else(|| FAILED_LINE.to_string())),
        Mark::Unknown => Some(UNKNOWN_LINE.to_string()),
    }
}

/// The hover panel's text: the full question, else the last result.
pub fn full_text(mark: Mark, turn: Option<&Last>) -> Option<String> {
    match mark {
        Mark::Unknown => None,
        Mark::AsksYou | Mark::NeedsApproval => turn
            .and_then(|t| t.question.clone())
            .or_else(|| text(turn).map(str::to_string)),
        _ => text(turn).map(str::to_string),
    }
}

#[cfg(test)]
mod tests;
