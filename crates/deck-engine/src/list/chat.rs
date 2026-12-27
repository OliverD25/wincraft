//! One chat of the list: what its row and its hover panel say.

use std::collections::HashMap;

use super::mark::Mark;
use crate::age::Age;
use crate::chats::{Activity, Ask, ChatId, ChatRecord, Doing, Fork, Wait, WindowRef};
use crate::terminal;

/// One chat, as the deck needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: ChatId,
    pub title: String,
    /// The project folder; None puts the chat in "New".
    pub folder: Option<String>,
    pub branch: Option<String>,
    /// The short name of the server it runs on, for a row with no server
    /// line above it.
    pub server: Option<String>,
    pub model: Option<String>,
    /// The chat it was forked from or started by.
    pub parent: Option<ChatId>,
    pub created: u64,
    pub mark: Mark,
    /// When the status began, in Unix ms; None shows no time.
    pub since: Option<u64>,
    pub jobs: usize,
    /// The window that shows the chat, if one is open.
    pub window: Option<WindowRef>,
    /// The line under the name: the question, what it does, or the last
    /// result.
    pub text: Option<String>,
    /// The hover panel's text: the full question or the last result.
    pub full: Option<String>,
    /// What "Fork in a terminal" needs; None when the chat cannot be forked.
    pub fork: Option<Fork>,
    /// Set for a chat that runs in a terminal: where it runs.
    pub terminal: Option<String>,
    /// The chat has a reply the user has not seen (the News tab): its row
    /// gets an amber dot after the name.
    pub news: bool,
    /// For Server job: the servers its jobs run on, for the hover panel's
    /// "job on home2".
    pub job_on: Option<String>,
    /// When the agent's own app last had the chat in front, as it told.
    pub focused_at: Option<u64>,
    /// How full its context is, for the context ring; None when not known.
    pub context: Option<Fill>,
    /// A kept chat its app archived or no longer has.
    pub away: Option<Away>,
}

/// A chat's context, when its size is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fill {
    /// The context of the last request, in tokens.
    pub tokens: u64,
    /// Where the chat is compacted, in tokens.
    pub limit: u64,
    /// How many times the chat was compacted.
    pub compactions: u32,
}

/// Why a kept chat is not in its app's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Away {
    /// The app archived it.
    Archived,
    /// The app has no such chat any more.
    NotFound,
}

const QUIET_MEANS_IDLE_MS: u64 = 60 * 60 * 1000;

impl Chat {
    /// A terminal window the app lists itself (a fork it started), with no
    /// session its agent tells about: it can be brought forward, and nothing
    /// is saved for it.
    pub fn only_a_window(&self) -> bool {
        self.terminal.is_some() && self.id.id().starts_with(terminal::WINDOW_PREFIX)
    }

    /// The chat an agent's files and its wait give: its status and how long
    /// it has it. The age of an idle chat follows the cold time `cold_ms`.
    /// What only the app knows (the window, the last words, the context)
    /// is set by the caller.
    pub fn new(
        record: &ChatRecord,
        activity: &Activity,
        wait: Option<&Wait>,
        (now, cold_ms): (u64, u64),
    ) -> Chat {
        let (mark, since) = match (wait, activity.doing) {
            (Some(wait), _) if wait.ask == Ask::Approval => (Mark::NeedsApproval, Some(wait.since)),
            (Some(wait), _) => (Mark::AsksYou, Some(wait.since)),
            (None, Some(Doing::Working)) => (Mark::Working, activity.since),
            (None, Some(Doing::Background)) => (Mark::Background, activity.since),
            (None, Some(Doing::Idle)) => {
                let age = record.last_activity.map_or(Age::Fresh, |at| {
                    Age::of_with(now.saturating_sub(at), cold_ms)
                });
                (Mark::Idle(age), record.last_activity)
            }
            (None, None) => match record.last_activity {
                // The app has not loaded this chat since it started, so the
                // turn times are missing. A running chat keeps its activity
                // time fresh, so a quiet hour means it is idle.
                Some(at) if now.saturating_sub(at) >= QUIET_MEANS_IDLE_MS => {
                    (Mark::Idle(Age::of_with(now - at, cold_ms)), Some(at))
                }
                _ => (Mark::Unknown, None),
            },
        };
        Chat {
            id: record.id.clone(),
            title: record.title.clone(),
            folder: record.folder.clone(),
            branch: record.branch.clone(),
            model: record.model.clone(),
            parent: record.parent.clone(),
            created: record.created.or(record.last_activity).unwrap_or(u64::MAX),
            mark,
            since,
            jobs: if wait.is_some() { 0 } else { activity.jobs },
            window: None,
            text: wait.and_then(|wait| wait.text.clone()),
            full: None,
            fork: None,
            terminal: None,
            news: false,
            job_on: None,
            focused_at: None,
            context: None,
            away: None,
            server: None,
        }
    }
}

/// The titles of archived chats, by id, to name the stand-ins.
pub type Archived = HashMap<String, String>;

/// The title a stand-in shows.
pub fn stand_in_title(archived: &Archived, id: &str) -> String {
    match archived.get(id).filter(|title| !title.is_empty()) {
        Some(title) => format!("{title} \u{b7} archived"),
        None => "Chat not found".to_string(),
    }
}

/// The grey chat a stand-in row shows for a missing chat.
pub fn stand_in(archived: &Archived, id: &str, folder: Option<String>, created: u64) -> Chat {
    Chat {
        id: id.into(),
        title: stand_in_title(archived, id),
        folder,
        branch: None,
        model: None,
        parent: None,
        created,
        mark: Mark::Unknown,
        since: None,
        jobs: 0,
        window: None,
        text: None,
        full: None,
        fork: None,
        terminal: None,
        news: false,
        job_on: None,
        focused_at: None,
        context: None,
        away: None,
        server: None,
    }
}
