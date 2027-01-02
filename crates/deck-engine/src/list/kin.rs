//! The family of one chat (the page Sessions, design section 32): the
//! sub-sessions of its main chat that are not in the list and those that
//! are, the archived ones, those hidden from the list, and the other chats
//! of the same project folder, which may belong to it. The main chat is the
//! one at the top: a sub-session shows the family of its main chat.

use std::collections::{BTreeSet, HashSet};

use super::chat::{stand_in, Archived, Away, Chat};
use super::listed::{in_list, not_hidden};
use super::model::{View, DAY_MS};
use super::outside::{climb, is_sub, newest, Attic};
use super::subs::is_hidden;
use crate::chats::{Activity, ChatRecord, Doing};

/// Of the same project folder: chats of the last 30 days, and no more than
/// this many.
pub const FOLDER_MS: u64 = 30 * DAY_MS;
pub const FOLDER_MOST: usize = 20;

/// Where a chat came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    Started,
    Forked,
    /// The user opened it: it came from no other chat.
    Opened,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub chat: Chat,
    pub came: Came,
    /// It came from the main chat itself, not from another sub-session.
    pub direct: bool,
    pub in_list: bool,
    /// Hidden from the list by the user.
    pub unneeded: bool,
}

/// Each part is sorted, newest activity first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kin {
    /// The main chat, when the chat asked about is not the main chat.
    pub main: Option<Member>,
    pub outside: Vec<Member>,
    pub inside: Vec<Member>,
    pub folder: Vec<Member>,
    /// The chats of the folder left out of `folder`.
    pub older: usize,
    pub archived: Vec<Member>,
    pub unneeded: Vec<Member>,
}

impl Kin {
    /// The chat has no family, and nobody else is in its folder.
    pub fn is_empty(&self) -> bool {
        self.main.is_none()
            && self.older == 0
            && [
                &self.outside,
                &self.inside,
                &self.folder,
                &self.archived,
                &self.unneeded,
            ]
            .iter()
            .all(|part| part.is_empty())
    }

    /// How many of the family are not in the list and not marked.
    pub fn missing(&self) -> usize {
        self.outside.iter().filter(|one| !one.unneeded).count()
    }
}

/// What a family is worked out from.
#[derive(Clone, Copy)]
pub struct Given<'a> {
    pub chats: &'a [Chat],
    pub archived: &'a Archived,
    /// The chats another chat started; a sub-session not here is a fork.
    pub started: &'a HashSet<String>,
    /// How the list shows the chats: what is in it, and the marks.
    pub view: &'a View,
    /// Now and the cold time, in ms.
    pub times: (u64, u64),
    /// The chat hidden from the list a moment ago. It stays in its part, so
    /// the mark can be taken back at once.
    pub stays: Option<&'a str>,
}

/// The chat at the top of the family of `id`. In a loop of parents it is
/// the same one for every chat of the loop.
fn top<'a>(id: &'a str, parent_of: &dyn Fn(&str) -> Option<&'a str>) -> &'a str {
    let (seen, turns) = climb(id, parent_of);
    let first = turns.unwrap_or(seen.len() - 1);
    seen[first..].iter().copied().min().unwrap_or(id)
}

fn lower(folder: Option<&str>) -> Option<String> {
    folder.map(str::to_lowercase)
}

/// The row of an archived chat: only its record is known.
pub(crate) fn archived_chat(record: &ChatRecord, times: (u64, u64)) -> Chat {
    let rests = Activity {
        doing: Some(Doing::Idle),
        ..Activity::default()
    };
    Chat {
        away: Some(Away::Archived),
        ..Chat::new(record, &rests, None, times)
    }
}

fn sort(members: &mut [Member]) {
    members.sort_by(|a, b| {
        let (a, b) = (&a.chat, &b.chat);
        newest(b).cmp(&newest(a)).then_with(|| a.id.cmp(&b.id))
    });
}

/// The family of the chat `id`; empty for one that is not there.
pub fn kin(id: &str, given: &Given) -> Kin {
    let Given { chats, view, .. } = *given;
    let attic: &Attic = &view.attic;
    let mut out = Kin::default();
    let Some(asked) = chats.iter().find(|chat| chat.id == *id) else {
        return out;
    };
    let by_id: std::collections::HashMap<&str, &Chat> =
        chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    let parent_of = |id: &str| match by_id.get(id) {
        Some(chat) => chat.parent.as_deref(),
        None => attic.get(id).and_then(|record| record.parent.as_deref()),
    };
    let main = top(id, &parent_of);
    let listed = in_list(chats, view);
    let marked: &BTreeSet<String> = &view.saved.not_needed;
    let member = |chat: Chat| {
        let in_list = listed.contains(chat.id.key()) && !is_hidden(&view.saved, &chat);
        Member {
            came: match is_sub(&chat) {
                false => Came::Opened,
                true if given.started.contains(chat.id.key()) => Came::Started,
                true => Came::Forked,
            },
            direct: chat.parent.as_deref() == Some(main),
            unneeded: !in_list && marked.contains(chat.id.key()),
            in_list,
            chat,
        }
    };
    if main != asked.id.key() {
        out.main = Some(match by_id.get(main) {
            Some(chat) => member((*chat).clone()),
            None => {
                let mut chat = stand_in(given.archived, main, None, 0);
                let known = attic.contains_key(main) || given.archived.contains_key(main);
                chat.away = Some(if known {
                    Away::Archived
                } else {
                    Away::NotFound
                });
                member(chat)
            }
        });
    }
    let folder = lower(asked.folder.as_deref());
    let now = given.times.0;
    // A chat that was hidden has a line of its own at the end of the list.
    for chat in not_hidden(chats, view) {
        if chat.id == main || chat.terminal.is_some() && !listed.contains(chat.id.key()) {
            continue;
        }
        let related = top(
            by_id.get(chat.id.key()).map_or(main, |chat| chat.id.key()),
            &parent_of,
        ) == main;
        let beside = folder.is_some() && lower(chat.folder.as_deref()) == folder;
        if !related && !beside {
            continue;
        }
        let stays = given.stays == Some(chat.id.key());
        let one = member(chat);
        let part = if one.unneeded && !stays {
            &mut out.unneeded
        } else if !related {
            &mut out.folder
        } else if one.in_list {
            &mut out.inside
        } else {
            &mut out.outside
        };
        part.push(one);
    }
    for record in attic.values() {
        let gone = record.id.key();
        if by_id.contains_key(gone) || gone == main || top(gone, &parent_of) != main {
            continue;
        }
        let mut one = member(archived_chat(record, given.times));
        if record.started {
            one.came = Came::Started;
        }
        out.archived.push(one);
    }
    let whole = out.folder.len();
    sort(&mut out.folder);
    let recent = |one: &Member| now.saturating_sub(newest(&one.chat)) < FOLDER_MS;
    out.folder.retain(recent);
    out.folder.truncate(FOLDER_MOST);
    out.older = whole - out.folder.len();
    for part in [
        &mut out.outside,
        &mut out.inside,
        &mut out.archived,
        &mut out.unneeded,
    ] {
        sort(part);
    }
    out
}
