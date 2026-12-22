//! The chats ClaudeDeck lists, built from what the readers read last: the
//! session files, the open windows, the background jobs and the last turn
//! of each transcript; and which of them wait on a listed server.

use std::collections::HashSet;

use crate::core::claude_jobs;
use crate::core::claude_sessions::{self, Session};
use crate::core::claude_turns::{context::compact_setting, Turn};
use crate::core::claude_windows::{self, ChatWindow};

use super::context;
use super::model::{self, Archived, Chat, Mark};
use super::servers::{self, Aliases, Wait};
use super::status::{self, Seen};

/// What the chats are built from besides their sessions and windows: the
/// readers' caches, passed in so a test can give its own.
pub struct Sources<'a> {
    /// The running background jobs of a `cliSessionId`.
    pub jobs: &'a dyn Fn(&str) -> (usize, Option<u64>),
    /// The last turn of a `cliSessionId`.
    pub turn: &'a dyn Fn(&str) -> Option<Turn>,
    /// Chats that wait but have no window of their own.
    pub windowless: Vec<ChatWindow>,
    /// The user's compaction setting.
    pub setting: Option<u64>,
}

/// The chats, and the waits on servers among them. An idle chat's age
/// follows the cold time `cold_ms`.
pub fn chats(
    sessions: &[Session],
    windows: &[ChatWindow],
    seen: &Seen,
    aliases: &Aliases,
    times: (u64, u64),
) -> (Vec<Chat>, Vec<Wait>) {
    let sources = Sources {
        jobs: &|id| claude_jobs::running(id, times.0),
        turn: &claude_jobs::turn,
        windowless: claude_windows::waits(),
        setting: compact_setting(),
    };
    chats_from(sessions, windows, seen, aliases, times, &sources)
}

/// `chats`, from the given sources.
pub fn chats_from(
    sessions: &[Session],
    windows: &[ChatWindow],
    seen: &Seen,
    aliases: &Aliases,
    (now, cold_ms): (u64, u64),
    sources: &Sources,
) -> (Vec<Chat>, Vec<Wait>) {
    let mut waits = Vec::new();
    let chats = sessions
        .iter()
        .map(|session| {
            let window = claude_windows::of(windows, &session.id);
            let jobs = (sources.jobs)(&session.cli_session_id);
            let turn = (sources.turn)(&session.cli_session_id);
            let wait = window.or_else(|| claude_windows::of(&sources.windowless, &session.id));
            let transcript = turn.as_ref().map(Turn::transcript).unwrap_or_default();
            let mut chat = model::chat_after(session, wait, jobs, (now, cold_ms), transcript);
            chat.window = window.map(|w| w.hwnd.into());
            chat.context = turn.as_ref().and_then(|turn| {
                context::fill(
                    &turn.context,
                    sources.setting,
                    session.lineage.model.as_deref(),
                )
            });
            let chat = status::refine(chat, session, &seen.evidence(&session.id, turn.as_ref()));
            waits_on_server(chat, turn.as_ref(), aliases, &mut waits)
        })
        .collect();
    (chats, waits)
}

/// A working chat whose open tool call is a foreground ssh command to a
/// listed server waits on that server. A chat that needs approval for it
/// still needs approval: that is more urgent.
pub fn waits_on_server(
    mut chat: Chat,
    turn: Option<&Turn>,
    aliases: &Aliases,
    waits: &mut Vec<Wait>,
) -> Chat {
    if chat.mark != Mark::Working {
        return chat;
    }
    let Some(server) = servers::waits_on(turn, aliases) else {
        return chat;
    };
    let Some(ssh) = turn.and_then(|turn| turn.ssh.as_ref()) else {
        return chat;
    };
    chat.mark = Mark::WaitsOnServer;
    chat.since = ssh.at.or(chat.since);
    chat.text = Some(servers::wait_line(server, &ssh.command));
    chat.full = Some(servers::wait_full(&ssh.command));
    waits.push(Wait {
        chat: chat.id.to_string(),
        server: server.to_string(),
        since: chat.since,
        title: chat.title.clone(),
    });
    chat
}

/// The titles of archived chats that forks hang under. Read only when a
/// fork's chat is not in the list.
pub fn archived(chats: &[Chat]) -> Archived {
    let listed: HashSet<&str> = chats.iter().map(|chat| chat.id.key()).collect();
    let missing: HashSet<&str> = chats
        .iter()
        .filter_map(|chat| chat.parent.as_deref())
        .filter(|parent| !listed.contains(parent))
        .collect();
    if missing.is_empty() {
        return Archived::new();
    }
    claude_sessions::sessions_where(|session| missing.contains(session.id.as_str()))
        .into_iter()
        .map(|session| (session.id, session.title))
        .collect()
}
