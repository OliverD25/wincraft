//! The order of the chats in the user's own groups. Since 2027-01-02 it is
//! the user's: only the user moves a chat there. Before that the newest
//! message was on top, and the saved order of `group.chats` was never what
//! the user saw. So the order on the screen is written into every group
//! once (`apply`).

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use super::arrange::family_key;
use super::chat::Chat;
use super::model::DAY_MS;
use super::order;
use super::store::Saved;
use super::tree::{families, Tree};
use crate::agent::AgentChat;
use crate::chats::ChatId;

/// Whether the order still has to be written. The groups must be the user's
/// own first (`one_list`).
pub fn wanted(saved: &Saved) -> bool {
    saved.one_list && !saved.own_order
}

/// Whether there is an order to write.
pub fn has_chats(saved: &Saved) -> bool {
    saved.groups.iter().any(|group| !group.chats.is_empty())
}

/// Whether the time of each chat's newest message is known. An agent reads
/// the last turn of a chat only a while after the chat itself, and some tell
/// nothing but the chat's last change until then. An agent with chats in the
/// groups and none listed was not read at all yet.
pub fn is_read(known: &[AgentChat], saved: &Saved, now: u64) -> bool {
    let waits = |chat: &AgentChat| {
        let noted = saved.messages.get(chat.record.id.key());
        let changed = chat.told.turned_at.or(chat.record.last_activity);
        chat.told.last.is_none()
            && changed.is_some_and(|at| {
                noted.is_none_or(|noted| at > *noted) && now.saturating_sub(at) < DAY_MS
            })
    };
    let agents: HashSet<&str> = known.iter().map(|chat| chat.record.id.agent()).collect();
    let mut keys = saved.groups.iter().flat_map(|group| &group.chats);
    let all_listed = keys.all(|key| agents.contains(ChatId::from(key.as_str()).agent()));
    !known.is_empty() && all_listed && !known.iter().any(waits)
}

/// Writes the order the user sees into every group: the newest message
/// first, and chats of the same time as the list had them. Folded groups and
/// chats that do not show are sorted too; of a chat that is not listed now
/// the time of its last message may still be known.
pub fn apply(saved: &mut Saved, chats: &[Chat]) {
    let times = order::times(chats, saved);
    let tree = Tree::whole(chats);
    let keys = families(&tree);
    let keys: Vec<String> = keys.iter().map(|one| family_key(&tree, one)).collect();
    let place: HashMap<&str, usize> = keys
        .iter()
        .enumerate()
        .map(|(at, key)| (key.as_str(), at))
        .collect();
    let messages = &saved.messages;
    for group in &mut saved.groups {
        // A sub-session stands under its main chat, wherever that is. An old
        // entry of its own must not pull a stand-in into this group later
        // (`follow`).
        group
            .chats
            .retain(|key| place.contains_key(key.as_str()) || !tree.by_id.contains_key(&**key));
        group.chats.sort_by_cached_key(|key| {
            let at = times.get(key).or_else(|| messages.get(key));
            let place = place.get(key.as_str()).copied();
            (
                Reverse(at.copied().unwrap_or(0)),
                place.unwrap_or(usize::MAX),
            )
        });
    }
    saved.own_order = true;
}

/// A chat in a group can turn out to be a sub-session of a chat that is
/// missing. A stand-in is the top of its family then. It takes the place the
/// chat had, and so the main chat has it when it comes back. A main chat that
/// was in the list on its own before stays where the user knows it.
pub(super) fn follow(saved: &mut Saved, chats: &[Chat], tree: &Tree) {
    if !saved.own_order {
        return;
    }
    for family in families(tree) {
        let key = family_key(tree, &family);
        let placed = |saved: &Saved| saved.groups.iter().any(|own| own.chats.contains(&key));
        if family.top.is_some() || saved.messages.contains_key(&key) || placed(saved) {
            continue;
        }
        let members: HashSet<&str> = family
            .members
            .iter()
            .map(|at| chats[*at].id.key())
            .collect();
        let mut entries = saved.groups.iter_mut().flat_map(|own| &mut own.chats);
        if let Some(entry) = entries.find(|entry| members.contains(entry.as_str())) {
            *entry = key;
        }
    }
}
