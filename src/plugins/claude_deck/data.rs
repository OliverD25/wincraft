//! The chats ClaudeDeck lists, built from what the agents tell (the
//! engine) and the open windows; and which of them wait on a listed server.

use std::collections::HashSet;

use deck_engine::agent::{AgentChat, Last};
use deck_engine::time::now_ms;

use crate::core::agents::engine;
use crate::core::claude_windows::{self, ChatWindow};

use super::model::{self, Archived, Chat, Mark};
use super::servers::{self, Aliases, Wait};
use super::status::{self, Seen};

/// The chats, and the waits on servers among them. An idle chat's age
/// follows the cold time, the second of `times`.
pub fn chats(
    known: &[AgentChat],
    windows: &[ChatWindow],
    seen: &Seen,
    aliases: &Aliases,
    times: (u64, u64),
) -> (Vec<Chat>, Vec<Wait>) {
    let windowless = claude_windows::waits();
    chats_from(known, (windows, &windowless), seen, aliases, times)
}

/// `chats`, with the chats that wait but have no window of their own given
/// after the open windows.
pub fn chats_from(
    known: &[AgentChat],
    (windows, windowless): (&[ChatWindow], &[ChatWindow]),
    seen: &Seen,
    aliases: &Aliases,
    times: (u64, u64),
) -> (Vec<Chat>, Vec<Wait>) {
    let mut waits = Vec::new();
    let chats = known
        .iter()
        .map(|known| {
            let id = known.record.id.key();
            let window = claude_windows::of(windows, id);
            let wait = window.or_else(|| claude_windows::of(windowless, id));
            let mut chat = model::chat_of(known, wait, times);
            chat.window = window.map(|w| w.hwnd.into());
            let chat = status::refine(chat, known, &seen.evidence(id));
            waits_on_server(chat, known.told.last.as_ref(), aliases, &mut waits)
        })
        .collect();
    (chats, waits)
}

/// A working chat whose open tool call is a foreground ssh command to a
/// listed server waits on that server. A chat that needs approval for it
/// still needs approval: that is more urgent.
pub fn waits_on_server(
    mut chat: Chat,
    last: Option<&Last>,
    aliases: &Aliases,
    waits: &mut Vec<Wait>,
) -> Chat {
    if chat.mark != Mark::Working {
        return chat;
    }
    let Some(server) = servers::waits_on(last, aliases) else {
        return chat;
    };
    let Some(ssh) = last.and_then(|last| last.ssh.as_ref()) else {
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
    engine()
        .find(|id| missing.contains(id), now_ms())
        .into_iter()
        .map(|known| (known.record.id.to_string(), known.record.title))
        .collect()
}
