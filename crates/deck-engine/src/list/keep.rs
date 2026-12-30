//! The "Always keep" mark. Nothing saved
//! about a kept chat (note, group, pin, hidden) is dropped by the 30-day clean-up.
//! When the agent's app archives it or no longer has it, its row stays
//! until the user stops keeping it.

use std::collections::{BTreeMap, HashSet};

use super::chat::{stand_in, Archived, Away, Chat};
use super::model::ChatLine;
use super::store::Saved;
use crate::agent::AgentChat;
use crate::engine::Engine;

/// Keeps a chat (saving its name, for when the app no longer has it) or
/// stops keeping it. A chat that is kept is needed.
pub fn set(saved: &mut Saved, id: &str, title: &str, on: bool) {
    if on {
        saved.kept.insert(id.to_string(), title.to_string());
        saved.not_needed.remove(id);
    } else {
        saved.kept.remove(id);
    }
}

/// K: keeps the chat, or stops keeping a kept one.
pub fn toggle(saved: &mut Saved, id: &str, title: &str) {
    let on = !saved.kept.contains_key(id);
    set(saved, id, title, on);
}

/// Saves the newest name of each kept chat that is listed, so a chat the
/// app deletes later shows the name it had last.
pub fn note_names(saved: &mut Saved, chats: &[Chat]) {
    for chat in chats
        .iter()
        .filter(|chat| chat.away != Some(Away::NotFound))
    {
        if let Some(name) = saved.kept.get_mut(chat.id.key()) {
            if *name != chat.title && !chat.title.is_empty() {
                name.clone_from(&chat.title);
            }
        }
    }
}

/// A chat row that can be kept: not a grey stand-in and not a chat in a
/// terminal, which live only while their forks or their terminal are there.
pub fn can_keep(line: &ChatLine) -> bool {
    !line.stand_in && line.chat.terminal.is_none()
}

/// The kept chats of the agents on this machine that are not listed now.
/// Server chats come from their servers, and forks in a terminal are
/// never kept, and a sub-session the user hid gets no row of its own.
pub fn missing(engine: &Engine, chats: &[Chat], saved: &Saved) -> HashSet<String> {
    let listed: HashSet<&str> = chats.iter().map(|chat| chat.id.key()).collect();
    let kept = saved.kept.keys();
    kept.filter(|id| !saved.not_needed.contains(*id))
        .filter(|id| !listed.contains(id.as_str()) && engine.is_here(&id.as_str().into()))
        .cloned()
        .collect()
}

/// The chats their app archived among these missing kept chats.
pub fn archived_chats(engine: &Engine, missing: &HashSet<String>, now: u64) -> Vec<AgentChat> {
    let mut found = engine.find(|id| missing.contains(id), now);
    found.retain(|known| known.record.archived);
    found
}

/// Adds the rows of the missing kept chats: `archived` are the rows the
/// app's archived sessions gave (they get the archived tag); every other
/// missing chat gets a "not found" row with its last known name.
pub fn add_rows(
    chats: &mut Vec<Chat>,
    archived: Vec<Chat>,
    missing: &HashSet<String>,
    kept: &BTreeMap<String, String>,
) {
    let mut found = HashSet::new();
    for mut chat in archived
        .into_iter()
        .filter(|chat| missing.contains(chat.id.key()))
    {
        found.insert(chat.id.to_string());
        chat.away = Some(Away::Archived);
        chats.push(chat);
    }
    let mut gone: Vec<&String> = missing.iter().filter(|id| !found.contains(*id)).collect();
    gone.sort();
    for id in gone {
        chats.push(not_found(id, kept.get(id).map_or("", String::as_str)));
    }
}

/// The row of a kept chat the app no longer has.
pub fn not_found(id: &str, name: &str) -> Chat {
    let mut chat = stand_in(&Archived::new(), id, None, 0);
    chat.title = name.to_string();
    chat.away = Some(Away::NotFound);
    chat
}
