//! Merges the user's saved arrangement with the chats listed now. A chat
//! that is in no group of the user's stands in "All chats"
//! (`order::ALL_ID`), and no chat goes into a group by itself. A saved chat
//! that is no longer listed keeps its place for 30 days, so it comes back
//! where it was.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::model::Chat;
use super::outside::is_sub;
use super::own_order;
use super::spaces::GROUP_ID as SPACES;
use super::store::{Saved, KEEP_GONE_MS, VERSION};
use super::subs;
use super::tree::{families, Family, Tree};

/// The key a family is saved under: its top chat, or the missing chat its
/// forks came from.
pub(super) fn family_key(tree: &Tree, family: &Family) -> String {
    match family.top {
        Some(at) => tree.chats[at].id.to_string(),
        None => family.missing.clone(),
    }
}

/// The saved arrangement with what is gone from it noted.
pub fn arrange(saved: &Saved, chats: &[Chat], now: u64) -> Saved {
    let tree = Tree::whole(chats);
    let keys: Vec<String> = families(&tree)
        .iter()
        .map(|family| family_key(&tree, family))
        .collect();
    let mut out = saved.clone();
    out.version = out.version.max(VERSION);
    out.groups.retain(|group| group.id != SPACES);
    let live: HashSet<&str> = chats
        .iter()
        .map(|chat| chat.id.key())
        .chain(keys.iter().map(String::as_str))
        .collect();
    hidden_subs(&mut out, chats);
    own_order::follow(&mut out, chats, &tree);
    forget_gone(&mut out, &live, now);
    out
}

/// A sub-session that was hidden as a whole chat (before 2026-12-30) is one
/// the user hid from the list, with all those below it.
fn hidden_subs(saved: &mut Saved, chats: &[Chat]) {
    let is_hidden = |chat: &&Chat| is_sub(chat) && saved.hidden.contains(chat.id.key());
    let roots: BTreeSet<String> = chats
        .iter()
        .filter(is_hidden)
        .map(|chat| chat.id.to_string())
        .collect();
    for at in hidden_chats(chats, &roots) {
        subs::hide(saved, chats[at].id.key());
    }
    saved.hidden.retain(|id| !roots.contains(id));
}

/// A group id no group has yet: "g1", "g2", ...
pub fn next_id(saved: &Saved) -> String {
    (1..)
        .map(|n| format!("g{n}"))
        .find(|id| saved.groups.iter().all(|group| group.id != *id))
        .unwrap_or_default()
}

/// Notes when saved chats went missing, and drops those missing for
/// longer than `KEEP_GONE_MS` from every part of the arrangement.
fn forget_gone(saved: &mut Saved, live: &HashSet<&str>, now: u64) {
    let tracked: BTreeSet<String> = saved
        .groups
        .iter()
        .flat_map(|group| group.chats.iter().cloned())
        .chain(saved.hidden.iter().cloned())
        .chain(saved.pinned.iter().cloned())
        .chain(saved.notes.keys().cloned())
        .chain(saved.icons.keys().cloned())
        .chain(saved.not_needed.iter().cloned())
        .chain(saved.shown_subs.iter().cloned())
        .chain(saved.folded_subs_list.iter().cloned())
        .chain(saved.folded_subs_right.iter().cloned())
        .collect();
    saved.gone.retain(|id, _| tracked.contains(id));
    for id in &tracked {
        if live.contains(id.as_str()) {
            saved.gone.remove(id);
        } else {
            saved.gone.entry(id.clone()).or_insert(now);
        }
    }
    let expired: HashSet<String> = saved
        .gone
        .iter()
        .filter(|(id, since)| {
            now.saturating_sub(**since) >= KEEP_GONE_MS && !saved.kept.contains_key(*id)
        })
        .map(|(id, _)| id.clone())
        .collect();
    if expired.is_empty() {
        return;
    }
    for group in &mut saved.groups {
        group.chats.retain(|key| !expired.contains(key));
    }
    saved.hidden.retain(|id| !expired.contains(id));
    saved.pinned.retain(|id| !expired.contains(id));
    saved.notes.retain(|id, _| !expired.contains(id));
    saved.icons.retain(|id, _| !expired.contains(id));
    saved.not_needed.retain(|id| !expired.contains(id));
    saved.shown_subs.retain(|id| !expired.contains(id));
    saved.folded_subs_list.retain(|id| !expired.contains(id));
    saved.folded_subs_right.retain(|id| !expired.contains(id));
    saved.gone.retain(|id, _| !expired.contains(id));
}

/// The chats left out of the list: each hidden chat and every chat below
/// it, by place in `chats`.
pub fn hidden_chats(chats: &[Chat], hidden: &BTreeSet<String>) -> HashSet<usize> {
    if hidden.is_empty() {
        return HashSet::new();
    }
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    (0..chats.len())
        .filter(|&at| {
            let mut id = chats[at].id.key();
            for _ in 0..=chats.len() {
                if hidden.contains(id) {
                    return true;
                }
                let Some(parent) = by_id.get(id).and_then(|chat| chat.parent.as_deref()) else {
                    return false;
                };
                if parent == id {
                    return false;
                }
                id = parent;
            }
            false
        })
        .collect()
}

/// The hidden chats the "hidden chats" line lists: those hidden by the user
/// that are still there, a chat or the missing chat forks came from.
pub fn hidden_roots(chats: &[Chat], hidden: &BTreeSet<String>) -> Vec<String> {
    hidden
        .iter()
        .filter(|id| {
            chats
                .iter()
                .any(|chat| chat.id == **id || chat.parent.as_deref() == Some(id.as_str()))
        })
        .cloned()
        .collect()
}
