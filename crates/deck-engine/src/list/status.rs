//! The statuses told beyond what an agent does (Done, not seen; Stopped;
//! Failed) and the words of a row's text line and hover panel.
//!
//! The rules, and why (real files read on 2026-11-12):
//! - **Stopped**: the chat is idle and its last record is the user's stop
//!   (`End::Interrupted`).
//! - **Failed**: the chat is idle and its last record is a failed request.
//! - Both only while the chat is under a day old (fresh or cooling): an old
//!   stop matters less than how old the chat is, so it stays Idle.
//! - **Done, not seen**: the chat is idle, its last record is a reply (or
//!   its turn was not read), its turn ended while the deck was open and
//!   watching, and since then neither was its window seen in front nor does
//!   the agent's app say it was. That app alone cannot say "not seen": it
//!   writes the time when a window opens (11 chats got the same second at
//!   its start) and not while the user types in a window already in front.
//!   So a turn that ended while the deck was closed stays Idle.
//! - **Working, by the last turn**: the agent says idle, the chat was active
//!   in the last hour, and its last record is a message or a tool. What the
//!   agent says is wrong after a message sent in the middle of a turn.

use std::collections::HashMap;

use super::chat::Chat;
use super::mark::Mark;
use crate::age::Age;
use crate::agent::words::{first_sentence, last_question};
use crate::agent::{AgentChat, End, Last, Told, Tool};
use crate::chats::WindowRef;
use crate::snapshot::Shown;

const THINKING: &str = "Thinking";
const STOPPED_LINE: &str = "You stopped it";
const FAILED_LINE: &str = "The last request failed";
/// Before the last sentence of a chat that rests.
pub const LAST: &str = "Last: ";

/// "Waits for your OK to run a command".
fn approval_line(tool: Option<&Tool>) -> String {
    match tool {
        Some(tool) => format!("Waits for your OK to {}", tool.to),
        None => "Waits for your OK".to_string(),
    }
}

/// What the deck itself saw of a chat's window.
#[derive(Clone, Copy, Debug, Default)]
pub struct Evidence {
    /// Since when the deck has watched which window is in front.
    pub watching_since: Option<u64>,
    /// When the chat's window was last seen in front.
    pub looked_at: Option<u64>,
}

/// Which chat windows the user had in front, while the deck is open.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    since: Option<u64>,
    looked: HashMap<String, u64>,
}

impl Seen {
    /// The deck has watched since `at`, and saw no chat in front yet.
    pub fn watching_since(at: u64) -> Seen {
        Seen {
            since: Some(at),
            ..Seen::default()
        }
    }

    /// Notes the window in front now, if the app could tell it.
    pub fn note(&mut self, shown: &[Shown], front: Option<WindowRef>, now: u64) {
        self.since.get_or_insert(now);
        if front.is_none() {
            return;
        }
        for seen in shown.iter().filter(|seen| seen.window == front) {
            self.looked.insert(seen.chat.to_string(), now);
        }
    }

    pub fn evidence(&self, chat: &str) -> Evidence {
        Evidence {
            watching_since: self.since,
            looked_at: self.looked.get(chat).copied(),
        }
    }
}

/// The chat with its full status and its words.
pub fn refine(mut chat: Chat, known: &AgentChat, evidence: &Evidence) -> Chat {
    let told = &known.told;
    let last = told.last.as_ref();
    // An agent can say "idle" in the middle of a turn: its app writes a turn
    // edge when a message sent during the turn is handed over (seen on
    // 2026-11-12). The last turn knows better: one whose last record is a
    // message or a tool is still open. Only while the chat was active in the
    // last hour, so a turn cut off by a crash does not show Working for ever.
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

/// Whether the last record means the agent is still at work.
fn open(end: End) -> bool {
    matches!(end, End::UserMessage | End::ToolCalled | End::ToolDone)
}

/// The turn ended while the deck watched, and the user has not had the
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

/// The one line under the name. None for an unknown chat: the app says that
/// in its own name.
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
        // Set where the app finds the wait on a server.
        Mark::WaitsOnServer => None,
        Mark::Stopped => Some(STOPPED_LINE.to_string()),
        Mark::Failed => Some(last(turn).unwrap_or_else(|| FAILED_LINE.to_string())),
        Mark::Unknown => None,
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
