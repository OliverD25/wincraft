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

use serde::Deserialize;

mod age;
mod lineage;
mod matching;
mod read;
#[cfg(test)]
mod tests;

pub use age::*;
pub use lineage::Lineage;
pub use matching::*;
pub use read::{read_now, read_soon, sessions, sessions_where};

use lineage::SpawnedFrom;

/// The files are read again at most this often.
pub const READ_EVERY: Duration = Duration::from_secs(3);

/// One chat, as far as its session file says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    /// The Claude Code session id; names the chat's transcript file.
    pub cli_session_id: String,
    pub title: String,
    pub previous_titles: Vec<String>,
    /// The chat's last activity, in Unix milliseconds.
    pub last_activity: Option<u64>,
    /// The last time a turn started or ended.
    pub last_turn_edge: Option<u64>,
    /// The last message the user sent.
    pub latest_user: Option<u64>,
    /// When the open turn started, while the app marks one as open
    /// (`turnOpenAt`). The app removes the mark when the turn ends.
    pub turn_open: Option<u64>,
    pub archived: bool,
    /// Where the chat runs and where it came from, for ClaudeDeck.
    pub lineage: Lineage,
}

/// The fields of a session file this module reads. Everything else is
/// skipped without being kept.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionFile {
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    cli_session_id: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    previous_titles: Option<Vec<Option<String>>>,
    #[serde(default)]
    last_activity_at: Option<f64>,
    #[serde(default)]
    last_turn_edge_at: Option<f64>,
    #[serde(default)]
    latest_user_frame_at: Option<f64>,
    #[serde(default)]
    turn_open_at: Option<f64>,
    #[serde(default)]
    is_archived: Option<bool>,
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    origin_cwd: Option<String>,
    #[serde(default)]
    worktree_name: Option<String>,
    #[serde(default)]
    branch: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    forked_from_session_id: Option<String>,
    #[serde(default)]
    spawned_from: Option<SpawnedFrom>,
    #[serde(default)]
    created_at: Option<f64>,
    #[serde(default)]
    last_focused_at: Option<f64>,
    // Only null has been seen (2026-11-12), so any other value counts.
    #[serde(default)]
    interrupted_awaiting_person: Option<serde_json::Value>,
}

fn millis(value: Option<f64>) -> Option<u64> {
    value
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| v as u64)
}

/// Reads one session file's text. None for text that is not a JSON object
/// of the expected shape; a field of the wrong type counts as missing.
pub fn parse(text: &str) -> Option<Session> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    if !value.is_object() {
        return None;
    }
    let field = |key: &str| value.get(key).cloned().unwrap_or(serde_json::Value::Null);
    let number = |key: &str| field(key).as_f64();
    let file = SessionFile {
        session_id: field("sessionId").as_str().map(str::to_string),
        cli_session_id: field("cliSessionId").as_str().map(str::to_string),
        title: field("title").as_str().map(str::to_string),
        previous_titles: field("previousTitles").as_array().map(|list| {
            list.iter()
                .map(|title| title.as_str().map(str::to_string))
                .collect()
        }),
        last_activity_at: number("lastActivityAt"),
        last_turn_edge_at: number("lastTurnEdgeAt"),
        latest_user_frame_at: number("latestUserFrameAt"),
        turn_open_at: number("turnOpenAt"),
        is_archived: field("isArchived").as_bool(),
        cwd: field("cwd").as_str().map(str::to_string),
        origin_cwd: field("originCwd").as_str().map(str::to_string),
        worktree_name: field("worktreeName").as_str().map(str::to_string),
        branch: field("branch").as_str().map(str::to_string),
        model: field("model").as_str().map(str::to_string),
        forked_from_session_id: field("forkedFromSessionId").as_str().map(str::to_string),
        spawned_from: lineage::spawned_from(&field("spawnedFrom")),
        created_at: number("createdAt"),
        last_focused_at: number("lastFocusedAt"),
        interrupted_awaiting_person: value.get("interruptedAwaitingPerson").cloned(),
    };
    Some(from_file(file))
}

/// The same as `parse`, but faster on a big file: fields are read straight
/// into their places and the rest is skipped. Falls back to `parse` when a
/// field has an unexpected type.
pub(super) fn parse_fast(text: &str) -> Option<Session> {
    match serde_json::from_str::<SessionFile>(text) {
        Ok(file) => Some(from_file(file)),
        Err(_) => parse(text),
    }
}

fn from_file(file: SessionFile) -> Session {
    let lineage = Lineage {
        cwd: lineage::text(file.cwd),
        origin_cwd: lineage::text(file.origin_cwd),
        worktree_name: lineage::text(file.worktree_name),
        branch: lineage::text(file.branch),
        model: lineage::text(file.model),
        forked_from: lineage::text(file.forked_from_session_id),
        spawned_from: lineage::text(file.spawned_from.and_then(|from| from.session_id)),
        created: millis(file.created_at),
        last_focused: millis(file.last_focused_at),
        interrupted: file
            .interrupted_awaiting_person
            .is_some_and(|value| !value.is_null() && value != serde_json::Value::Bool(false)),
    };
    Session {
        id: file.session_id.unwrap_or_default(),
        cli_session_id: file.cli_session_id.unwrap_or_default(),
        title: file.title.unwrap_or_default().trim().to_string(),
        previous_titles: file
            .previous_titles
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .map(|title| title.trim().to_string())
            .filter(|title| !title.is_empty())
            .collect(),
        last_activity: millis(file.last_activity_at),
        last_turn_edge: millis(file.last_turn_edge_at),
        latest_user: millis(file.latest_user_frame_at),
        turn_open: millis(file.turn_open_at),
        archived: file.is_archived.unwrap_or(false),
        lineage,
    }
}

/// A popped-out chat window, as `session-popouts.json` lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Popout {
    pub session_id: String,
    /// The title the window had when it opened; may be empty.
    pub title: String,
    /// The window's saved size in pixels; 0 when not known.
    pub width: i32,
    pub height: i32,
}

/// The popped-out windows. Empty for text of another shape.
pub fn parse_popouts(text: &str) -> Vec<Popout> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    value
        .get("popouts")
        .and_then(|list| list.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|popout| {
                    let id = popout.get("sessionId")?.as_str()?.trim();
                    let title = popout.get("title").and_then(|t| t.as_str()).unwrap_or("");
                    let size = |key: &str| {
                        popout
                            .get("bounds")
                            .and_then(|b| b.get(key))
                            .and_then(|v| v.as_f64())
                            .filter(|v| v.is_finite() && *v > 0.0)
                            .map_or(0, |v| v.round() as i32)
                    };
                    (!id.is_empty()).then(|| Popout {
                        session_id: id.to_string(),
                        title: title.trim().to_string(),
                        width: size("width"),
                        height: size("height"),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What a chat is doing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The chat asked the user something (the attention hook said so).
    Waiting,
    /// Claude works on the user's last message.
    Working,
    /// The turn ended, but a background job (a command or a subagent) still runs.
    Background,
    /// Idle here, but a job it started runs on a server (`core::server_jobs`).
    ServerJob,
    /// The turn ended and nothing waits.
    Idle,
}

/// How much later than the user's message the edge that starts its turn
/// may be written. Seen on 2026-11-11: the start edge comes 0 to 1.1 s after
/// the message, the end edge 5 s or more after it (the shortest turn seen
/// took 5.6 s).
pub const START_EDGE_MS: u64 = 3000;

/// The status from the session file. A turn the app marks as open
/// (`turnOpenAt`, seen on 2026-12-14 only in the files of working chats) is
/// working. Otherwise the two times decide: `lastTurnEdgeAt` is written
/// when a turn starts and again when it ends, so the chat is working while
/// the last edge is the one that started the turn for the user's last
/// message: not more than `START_EDGE_MS` after it. None when a time is
/// missing.
pub fn status(session: &Session) -> Option<Status> {
    if session.turn_open.is_some() {
        return Some(Status::Working);
    }
    let user = session.latest_user?;
    let edge = session.last_turn_edge?;
    Some(if user + START_EDGE_MS > edge {
        Status::Working
    } else {
        Status::Idle
    })
}

/// What a Claude window's card shows: status, since when (Unix ms), activity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub status: Option<Status>,
    /// When the status began (the wait, the user's message, a job); None for idle.
    pub since: Option<u64>,
    pub last_activity: Option<u64>,
    /// Running jobs; only a Background or a ServerJob card has any.
    pub jobs: usize,
    pub server_job: Option<crate::core::server_jobs::OnServer>,
}

/// The card for a window that shows `session` (None when no match), with
/// `waiting_since` when the attention hook marked it as waiting, and
/// `jobs`, its running background jobs (how many, the oldest's start).
/// Priority: Waiting, Working, Background, Idle.
#[cfg(test)]
pub fn card(
    session: Option<&Session>,
    waiting_since: Option<u64>,
    jobs: (usize, Option<u64>),
) -> Card {
    card_after(session, waiting_since, jobs, Transcript::default())
}

/// What the chat's transcript tells about its last turn
/// (`claude_turns::Turn::transcript`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Transcript {
    /// When the last turn ended; None while it is open.
    pub ended: Option<u64>,
    /// When the app took a prompt that has written no record yet.
    pub taken: Option<u64>,
    /// When the chat's newest record was written.
    pub newest: Option<u64>,
    /// The time of this check; None skips the `STALE_MS` limit.
    pub now: Option<u64>,
}

impl Transcript {
    /// This transcript, checked at `now`.
    pub fn at(self, now: u64) -> Self {
        Self {
            now: Some(now),
            ..self
        }
    }
}

/// A chat that wrote nothing for this long is not working, even when the
/// app still marks its turn as open. Claude Code leaves the mark after a
/// crash or a power cut, so the chat showed Working for ever (seen on
/// 2026-12-15; the user chose 30 minutes, task 77).
pub const STALE_MS: u64 = 30 * 60 * 1000;

/// `status`, corrected by the transcript.
///
/// A prompt the app took that has written nothing yet is working: `/compact`
/// writes its records only when it ends, and does not move the user's last
/// message, so it showed Idle while it ran (seen on 2026-12-14).
///
/// A turn shorter than `START_EDGE_MS` leaves an end edge that reads as a
/// start, so the chat showed Working for ever (seen on 2026-12-14: a
/// 3-second answer to another session's note, and the end of `/compact`).
/// A turn that ended at or after the user's last message is over.
///
/// A Working chat whose newest sign of life is older than `STALE_MS` is
/// Idle (see `STALE_MS`).
pub fn status_after(session: &Session, transcript: Transcript) -> Option<Status> {
    let status = if session.turn_open.is_some() || transcript.taken.is_some() {
        Status::Working
    } else {
        match (status(session)?, session.latest_user, transcript.ended) {
            (Status::Working, Some(user), Some(end)) if end >= user => Status::Idle,
            (status, ..) => status,
        }
    };
    Some(if status == Status::Working && stale(session, transcript) {
        Status::Idle
    } else {
        status
    })
}

/// Nothing in the chat moved for `STALE_MS` before `transcript.now`.
fn stale(session: &Session, transcript: Transcript) -> bool {
    let newest = [
        session.last_activity,
        session.latest_user,
        session.turn_open,
        transcript.taken,
        transcript.newest,
    ]
    .into_iter()
    .flatten()
    .max();
    matches!((transcript.now, newest), (Some(now), Some(newest)) if now > newest + STALE_MS)
}

/// `card`, corrected by the transcript (see `status_after`).
pub fn card_after(
    session: Option<&Session>,
    waiting_since: Option<u64>,
    jobs: (usize, Option<u64>),
    transcript: Transcript,
) -> Card {
    let last_activity = session.and_then(|s| s.last_activity);
    if let Some(since) = waiting_since {
        return Card {
            status: Some(Status::Waiting),
            since: Some(since),
            last_activity,
            ..Card::default()
        };
    }
    let mut status = session.and_then(|s| status_after(s, transcript));
    let mut since = match status {
        Some(Status::Working) => session
            .and_then(|s| s.turn_open)
            .or(transcript.taken)
            .or_else(|| session.and_then(|s| s.latest_user)),
        _ => None,
    };
    let mut running = 0;
    if let (Some(Status::Idle), (count @ 1.., oldest)) = (status, jobs) {
        status = Some(Status::Background);
        since = oldest;
        running = count;
    }
    Card {
        status,
        since,
        last_activity,
        jobs: running,
        server_job: None,
    }
}
