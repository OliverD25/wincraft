//! The order of "All chats": the newest message on top. The sub-sessions of
//! each chat have it too; the chats in a group of the user's keep the user's
//! order (`own_order`). A message is what the
//! user sent, a finished reply, a question or a request for approval, in
//! the chat itself or in one of its sub-sessions. A step of its work,
//! opening it and a new title are none. The times are kept with the
//! arrangement, because an agent forgets a question once it was answered
//! and some agents' files are read only a while after the start.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use super::arrange::{family_key, hidden_chats};
use super::chat::Chat;
use super::outside::newest;
use super::store::Saved;
use super::tree::{families, Family, Tree};
use crate::agent::{AgentChat, End, Told};
use crate::chats::Doing;
use crate::snapshot::Shown;

/// The id of the part "All chats": every chat that is in no group of the
/// user's. No saved group has it.
pub const ALL_ID: &str = "all";
pub const ALL_NAME: &str = "All chats";

/// The time of a chat that is not listed is kept this long after its last
/// message.
const KEEP_MS: u64 = super::store::KEEP_GONE_MS;
/// The last turn of a chat quiet for longer than this may never be read.
const READ_WITHIN_MS: u64 = super::model::DAY_MS;

/// When the newest message of each family came, by the family's key, and
/// that of each sub-session by its own id.
pub type Times = HashMap<String, u64>;

/// When the agent finished its last reply, as far as its files say. A turn
/// that the user stopped or that failed gave none.
fn replied_at(told: &Told, known_before: bool, now: u64) -> Option<u64> {
    let at = told.turned_at?;
    if !matches!(told.activity.doing, Some(Doing::Idle | Doing::Background)) {
        return None;
    }
    let replied = match told.last.as_ref().map(|last| last.end) {
        Some(End::Replied | End::Unknown) => true,
        Some(_) => false,
        // Not read yet: a time from before is better than a guess.
        None => !known_before || now.saturating_sub(at) > READ_WITHIN_MS,
    };
    replied.then_some(at)
}

/// Notes the newest message of each chat. A time never goes back.
pub fn note(saved: &mut Saved, known: &[AgentChat], shown: &[Shown], now: u64) {
    let waits: HashMap<&str, u64> = shown
        .iter()
        .filter_map(|shown| Some((shown.chat.key(), shown.wait.as_ref()?.since)))
        .collect();
    for chat in known {
        let id = chat.record.id.key();
        let before = saved.messages.get(id).copied();
        let told = &chat.told;
        let newest = [
            told.asked_at,
            replied_at(told, before.is_some(), now),
            waits.get(id).copied(),
        ]
        .into_iter()
        .flatten()
        .max()
        .map(|at| at.min(now));
        if let Some(at) = newest.filter(|at| before.is_none_or(|before| *at > before)) {
            saved.messages.insert(id.to_string(), at);
        }
    }
    let listed: HashSet<&str> = known.iter().map(|chat| chat.record.id.key()).collect();
    saved
        .messages
        .retain(|id, at| listed.contains(id.as_str()) || now.saturating_sub(*at) < KEEP_MS);
}

/// The newest message of one chat; the best guess while none is known.
fn message_at(chat: &Chat, saved: &Saved) -> u64 {
    match saved.messages.get(chat.id.key()) {
        Some(at) => *at,
        // A chat with no time at all has the largest number.
        None => Some(newest(chat)).filter(|at| *at != u64::MAX).unwrap_or(0),
    }
}

/// The time of each family. Its sub-sessions count, listed or not, but not
/// those the user hid, whole or from the list.
pub fn times(chats: &[Chat], saved: &Saved) -> Times {
    let hidden = hidden_chats(chats, &saved.hidden);
    let tree = Tree::whole(chats);
    let mut times = Times::new();
    for family in families(&tree) {
        for at in family.members.iter().filter(|at| Some(**at) != family.top) {
            let chat = &chats[*at];
            times.insert(chat.id.to_string(), message_at(chat, saved));
        }
        let newest = {
            let counts = |at: &&usize| {
                Some(**at) == family.top
                    || !hidden.contains(*at) && !saved.not_needed.contains(chats[**at].id.key())
            };
            let members = family.members.iter().filter(counts);
            members.map(|at| message_at(&chats[*at], saved)).max()
        };
        times.insert(family_key(&tree, &family), newest.unwrap_or(0));
    }
    times
}

/// The sub-sessions of one chat, the newest message on top: the thin lines
/// and the block at the right have this one order.
pub(super) fn sort_subs(ids: &mut [String], times: &Times) {
    ids.sort_by_cached_key(|id| Reverse(times.get(id).copied().unwrap_or(0)));
}

/// The newest message on top. Families of the same time stay as they were.
pub(super) fn sort(families: &mut [Family], tree: &Tree, times: &Times) {
    families.sort_by_cached_key(|family| {
        let at = times.get(&family_key(tree, family)).copied();
        Reverse(at.unwrap_or(0))
    });
}
