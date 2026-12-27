//! The chats in the app's own search, next to everything else it finds:
//! which chats match, and how well. Only names, notes, projects, groups and
//! emoji are matched, never the text of a chat.

use std::collections::HashSet;

use crate::agent::AgentChat;
use crate::chats::{Activity, Doing, WindowRef};
use crate::engine::Engine;
use crate::fuzzy;
use crate::list::arrange::hidden_chats;
use crate::list::icons;
use crate::list::keep;
use crate::list::kin::archived_chat;
use crate::list::model::{self, stand_in, Archived, Away, Chat, Line, Mark, View};
use crate::list::outside::Attic;
use crate::list::store::Saved;
use crate::snapshot::with_window;

use super::find::{everything, hits, needle, parts, project_of, Head};

/// The name of the cold area's chats, as the group of each.
pub const COLD_GROUP: &str = "Cold chats";
/// A match outside the name ranks a little below one in it.
const NOT_IN_NAME: i32 = 5;

/// One chat as the search sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Searched {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    /// The emoji the chat shows (`icons`).
    pub icon: Option<String>,
    pub project: Option<String>,
    /// The group's name, or "Cold chats".
    pub group: String,
    pub mark: Mark,
    pub since: Option<u64>,
    pub window: Option<WindowRef>,
    /// A kept chat the app archived or no longer has.
    pub away: Option<Away>,
    /// Marked "Always keep".
    pub kept: bool,
    /// Can be kept: not a fork in a terminal.
    pub can_keep: bool,
    /// Set for a chat on a server; its folder is there.
    pub server: Option<ServerAt>,
}

/// Where a server chat runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerAt {
    /// The server's ssh name.
    pub name: String,
    pub folder: Option<String>,
}

/// The chats that can be searched, from lines built with nothing folded.
pub fn searched(lines: &[Line]) -> Vec<Searched> {
    let mut out = Vec::new();
    for (head, chats) in parts(lines) {
        let group = match head {
            Head::Group(group) => group.name.clone(),
            Head::Cold => COLD_GROUP.to_string(),
            Head::Loose => String::new(),
        };
        for line in chats.into_iter().filter(|line| !line.stand_in) {
            out.push(Searched {
                id: line.chat.id.to_string(),
                title: line.chat.title.clone(),
                note: line.note.clone(),
                icon: line.icon.emoji().map(str::to_string),
                project: project_of(line),
                group: group.clone(),
                mark: line.chat.mark,
                since: line.chat.since,
                window: line.chat.window,
                away: line.chat.away,
                kept: line.kept,
                can_keep: keep::can_keep(line),
                server: None,
            });
        }
    }
    out
}

/// The chats as the list would show them with nothing folded.
pub fn from_chats(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Vec<Searched> {
    searched(&model::lines(chats, archived, &everything(view), now))
}

/// A chat that has no line, or whose line is not known here.
fn without_line(chat: &Chat, saved: &Saved) -> Searched {
    let id = chat.id.key();
    Searched {
        id: chat.id.to_string(),
        title: chat.title.clone(),
        note: saved.notes.get(id).cloned(),
        icon: saved.icons.get(id).cloned(),
        project: chat.folder.as_deref().map(model::group_name),
        group: String::new(),
        mark: chat.mark,
        since: chat.since,
        window: chat.window,
        away: chat.away,
        kept: saved.kept.contains_key(id),
        can_keep: chat.terminal.is_none(),
        server: None,
    }
}

/// The chats that `from_chats` leaves out because the user hid them, or a
/// chat above them.
pub fn from_hidden(chats: &[Chat], saved: &Saved) -> Vec<Searched> {
    let hidden = hidden_chats(chats, &saved.hidden);
    let chats = chats.iter().enumerate();
    chats
        .filter(|(at, _)| hidden.contains(at))
        .map(|(_, chat)| without_line(chat, saved))
        .collect()
}

/// The archived chats that are still known and not among `chats`: those that
/// came from another chat, and those that a chat came from.
pub fn from_archived(
    chats: &[Chat],
    (attic, archived): (&Attic, &Archived),
    saved: &Saved,
    times: (u64, u64),
) -> Vec<Searched> {
    let there: HashSet<&str> = chats.iter().map(|chat| chat.id.key()).collect();
    let subs = attic.values().map(|record| archived_chat(record, times));
    let parents = archived.iter().filter(|(id, _)| !attic.contains_key(*id));
    let parents = parents.map(|(id, title)| Chat {
        title: title.clone(),
        away: Some(Away::Archived),
        ..stand_in(archived, id, None, 0)
    });
    subs.chain(parents)
        .filter(|chat| !chat.title.is_empty() && !there.contains(chat.id.key()))
        .map(|chat| without_line(&chat, saved))
        .collect()
}

/// The chats on one server that are not hidden. `group` is the name the
/// list gives the server.
pub fn from_server(chats: &[Chat], (server, group): (&str, &str), saved: &Saved) -> Vec<Searched> {
    chats
        .iter()
        .filter(|chat| !saved.hidden.contains(chat.id.key()))
        .map(|chat| Searched {
            group: group.to_string(),
            window: None,
            away: None,
            can_keep: true,
            server: Some(ServerAt {
                name: server.to_string(),
                folder: chat.folder.clone(),
            }),
            ..without_line(chat, saved)
        })
        .collect()
}

/// How well a chat matches, or None when it does not.
pub fn score(chat: &Searched, text: &str, needle: &str) -> Option<i32> {
    if hits(&chat.title, needle) {
        return Some(fuzzy::score(text.trim(), &chat.title).unwrap_or(1));
    }
    if icon_hits(chat, text) {
        return Some(1 - NOT_IN_NAME);
    }
    let other = [
        chat.note.as_deref(),
        chat.project.as_deref(),
        Some(&chat.group),
    ];
    other
        .into_iter()
        .flatten()
        .find(|words| hits(words, needle))
        .map(|words| fuzzy::score(text.trim(), words).unwrap_or(1) - NOT_IN_NAME)
}

/// The `cc` scope's match: the letters of each typed word in order in one
/// field, the words in any order, as the rest of the palette matches
/// ("wcr" and "rust win" find "WinCraft Rust"; asked 2026-12-16). A match
/// in the name ranks above one in the note, project or group. Only the
/// scope uses it: a few scattered letters would flood the blended list.
pub fn fuzzy_score(chat: &Searched, text: &str) -> Option<i32> {
    if let Some(score) = fuzzy::words_score(text, &chat.title) {
        return Some(score);
    }
    if icon_hits(chat, text) {
        return Some(1 - NOT_IN_NAME);
    }
    [
        chat.note.as_deref(),
        chat.project.as_deref(),
        Some(chat.group.as_str()),
    ]
    .into_iter()
    .flatten()
    .filter_map(|field| fuzzy::words_score(text, field))
    .max()
    .map(|score| score - NOT_IN_NAME)
}

/// The chat's emoji is the typed text: an emoji has no letters to match.
fn icon_hits(chat: &Searched, text: &str) -> bool {
    let text = text.trim();
    icons::clean(text).as_deref() == Some(text)
        && chat
            .icon
            .as_deref()
            .is_some_and(|icon| icons::hits(icon, text))
}

/// The best matches first, each with its score.
fn best(mut found: Vec<(i32, &Searched)>, limit: usize) -> Vec<(i32, &Searched)> {
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found.truncate(limit);
    found
}

/// The chats that hold what is typed, best first; none for an empty text.
pub fn found<'a>(chats: &'a [Searched], text: &str, limit: usize) -> Vec<(i32, &'a Searched)> {
    let needle = needle(text);
    if needle.is_empty() {
        return Vec::new();
    }
    let found = chats
        .iter()
        .filter_map(|chat| score(chat, text, &needle).map(|score| (score, chat)))
        .collect();
    best(found, limit)
}

/// The chats a search for chats only finds, best first; with nothing typed,
/// all of them, newest first.
pub fn found_in_scope<'a>(
    chats: &[&'a Searched],
    text: &str,
    limit: usize,
) -> Vec<(i32, &'a Searched)> {
    if needle(text).is_empty() {
        let mut all = chats.to_vec();
        all.sort_by_key(|chat| std::cmp::Reverse(chat.since));
        return all.into_iter().take(limit).map(|chat| (0, chat)).collect();
    }
    let found = chats
        .iter()
        .filter_map(|chat| fuzzy_score(chat, text).map(|score| (score, *chat)))
        .collect();
    best(found, limit)
}

/// A chat while the deck is closed. Its running jobs are not followed then,
/// so a chat whose turn is over counts as idle.
fn while_closed(known: &AgentChat, times: (u64, u64)) -> Chat {
    let mut known = known.clone();
    let activity = &mut known.told.activity;
    if activity.doing == Some(Doing::Background) {
        *activity = Activity {
            doing: Some(Doing::Idle),
            ..Activity::default()
        };
    }
    with_window(&known, None, times)
}

impl Engine {
    /// The chats from what was read last while the deck is closed, the kept
    /// ones too, each without its window.
    pub fn chats_while_closed(&self, saved: &Saved, times: (u64, u64)) -> Vec<Chat> {
        let known = self.chats(times.0);
        let row = |known: &AgentChat| while_closed(known, times);
        let mut chats: Vec<Chat> = known.iter().map(row).collect();
        let missing = keep::missing(self, &chats, &saved.kept);
        if !known.is_empty() && !missing.is_empty() {
            let archived = keep::archived_chats(self, &missing, times.0);
            let archived = archived.iter().map(row).collect();
            keep::add_rows(&mut chats, archived, &missing, &saved.kept);
        }
        chats
    }
}
