//! The order of the chats in the user's own groups. Since 2027-01-02 it is
//! the user's: only the user moves a chat there. Before that the newest
//! message was on top, and the saved order of `group.chats` was never what
//! the user saw. So the order on the screen is written into every group
//! once (`apply`).

use std::cmp::Reverse;
use std::collections::HashMap;

use super::arrange::family_key;
use super::chat::Chat;
use super::model::DAY_MS;
use super::order;
use super::store::Saved;
use super::tree::{families, Tree};
use crate::agent::AgentChat;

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
/// the last turn of a chat only a while after the chat itself.
pub fn is_read(known: &[AgentChat], saved: &Saved, now: u64) -> bool {
    let waits = |chat: &AgentChat| {
        let noted = saved.messages.get(chat.record.id.key());
        chat.told.last.is_none()
            && chat.told.turned_at.is_some_and(|at| {
                noted.is_none_or(|noted| at > *noted) && now.saturating_sub(at) < DAY_MS
            })
    };
    !known.is_empty() && !known.iter().any(waits)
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
        // entry of its own must not pull the main chat into this group later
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

/// A chat in a group can get a main chat it did not have before: one that
/// was missing, or a stand-in for it. The family has another key then, and
/// it takes the place the chat had, unless it stands in a group already.
pub(super) fn follow(saved: &mut Saved, chats: &[Chat], tree: &Tree) {
    if !saved.own_order {
        return;
    }
    let mut key_of: HashMap<&str, String> = HashMap::new();
    for family in families(tree) {
        let key = family_key(tree, &family);
        for at in &family.members {
            let id = chats[*at].id.key();
            if id != key {
                key_of.insert(id, key.clone());
            }
        }
    }
    for at in 0..saved.groups.len() {
        let mut slot = 0;
        while let Some(key) = saved.groups[at].chats.get(slot) {
            let Some(now) = key_of.get(key.as_str()) else {
                slot += 1;
                continue;
            };
            if saved.groups.iter().any(|group| group.chats.contains(now)) {
                saved.groups[at].chats.remove(slot);
            } else {
                saved.groups[at].chats[slot] = now.clone();
                slot += 1;
            }
        }
    }
}
