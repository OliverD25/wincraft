//! The news: every reply a chat finished in the last 24 hours, one block per
//! chat, the blocks in the order of their newest reply; the chats that wait
//! for the user on top; each chat's latest older reply in a folded "Older"
//! group. A chat's block lists its unseen replies, or its newest when all
//! are seen; the rest fold until the user unfolds the chat. A new reply puts
//! the chat back to the default.
//!
//! A reply is unseen when it finished after the chat was last opened (its
//! agent's app tells it, or its window was seen in front) and it was not
//! read here. Reading an item here marks it seen; the marks are kept in a
//! small file for 7 days. A chat on a server has no such time, so only the
//! marks count for it.

pub mod collect;
pub mod lines;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use collect::News;
use lines::{ChatFold, Folds, Head};

/// A read mark is kept this long, then dropped. A reply older than this
/// counts as seen.
pub const KEEP_MARKS_MS: u64 = 7 * 24 * 60 * 60 * 1000;
const VERSION: u32 = 1;

/// The items read here: each item's key and the time of its reply.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub read: HashMap<String, u64>,
}

impl Marks {
    pub fn has(&self, key: &str) -> bool {
        self.read.contains_key(key)
    }

    /// Marks an item read. True when it was not before.
    pub fn mark(&mut self, key: &str, at: u64) -> bool {
        self.read.insert(key.to_string(), at).is_none()
    }

    /// Drops the marks of replies older than `KEEP_MARKS_MS`.
    pub fn drop_old(&mut self, now: u64) {
        self.read
            .retain(|_, at| now.saturating_sub(*at) < KEEP_MARKS_MS);
    }

    /// The text of the marks file, without the old marks.
    pub fn text(&self, now: u64) -> Option<String> {
        let mut marks = self.clone();
        marks.version = VERSION;
        marks.drop_old(now);
        serde_json::to_string(&marks).ok()
    }

    /// The marks in the file; none when it is missing or broken (a broken
    /// file only means the replies show as unseen again).
    pub fn load(path: &Path, now: u64) -> Marks {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Marks::default(),
            Err(err) => {
                log::warn!("Fleet: could not read {}: {err}", path.display());
                return Marks::default();
            }
        };
        let mut marks = match serde_json::from_str::<Marks>(&text) {
            Ok(marks) => marks,
            Err(err) => {
                log::warn!("Fleet: the News marks file is broken, starting fresh: {err}");
                Marks::default()
            }
        };
        marks.drop_old(now);
        marks
    }
}

/// The news as the user left it: what is read, open and folded, and where
/// the keyboard is.
#[derive(Debug, Default)]
pub struct Board {
    /// The items, shared with the frame that draws them.
    pub news: Arc<News>,
    /// The read marks; None until the file was read.
    pub marks: Option<Marks>,
    /// The open item, by its key.
    pub open: Option<String>,
    /// The items whose whole reply shows ("Show all").
    pub whole: HashSet<String>,
    /// The folded groups. "Older" starts folded.
    pub folded: BTreeSet<Head>,
    /// The groups the user unfolded, so "Older" stays open.
    pub unfolded: BTreeSet<Head>,
    /// The chats the user unfolded or collapsed, with the time of their
    /// newest item then. A newer item puts the chat back to the default,
    /// so a new reply is never hidden.
    pub chat_folds: HashMap<String, (ChatFold, u64)>,
    pub only_unseen: bool,
    /// The item or group line the keyboard is on.
    pub selected: Option<String>,
    pub scroll_to_selected: bool,
    /// The keys of the items and group lines, top to bottom, as shown last.
    pub picks: Vec<String>,
    /// The chats with an unseen reply.
    pub unseen_chats: HashSet<String>,
    /// How many replies are unseen.
    pub count: usize,
    /// The marks changed since the app wrote them.
    unsaved: bool,
}

impl Board {
    /// What a closed window keeps: the marks and the switch.
    pub fn carry(&mut self) -> Board {
        Board {
            marks: self.marks.take(),
            only_unseen: self.only_unseen,
            ..Board::default()
        }
    }

    /// The marks when they changed since the last call: the app writes them
    /// to its file.
    pub fn to_save(&mut self) -> Option<&Marks> {
        std::mem::take(&mut self.unsaved)
            .then_some(self.marks.as_ref())
            .flatten()
    }

    pub fn is_folded(&self, head: Head) -> bool {
        self.folded.contains(&head) || (head == Head::Older && !self.unfolded.contains(&head))
    }

    /// Folds or unfolds a group line.
    pub fn fold(&mut self, head: Head, folded: bool) {
        if folded {
            self.folded.insert(head);
            self.unfolded.remove(&head);
        } else {
            self.folded.remove(&head);
            self.unfolded.insert(head);
        }
    }

    /// The time of a chat's newest item.
    fn newest(&self, chat: &str) -> Option<u64> {
        self.news
            .all()
            .filter(|item| item.chat == chat)
            .map(|item| item.at)
            .max()
    }

    /// Sets how a chat's block shows its replies. Collapsing it closes
    /// its open reply and moves the keyboard from its reply to its block
    /// line. Nothing counts as seen.
    pub fn fold_chat(&mut self, chat: &str, fold: ChatFold) {
        match (fold, self.newest(chat)) {
            (ChatFold::Default, _) | (_, None) => {
                self.chat_folds.remove(chat);
            }
            (fold, Some(at)) => {
                self.chat_folds.insert(chat.to_string(), (fold, at));
            }
        }
        if fold != ChatFold::Collapsed {
            return;
        }
        let of_chat = |key: &Option<String>| {
            key.as_deref()
                .and_then(|key| self.news.all().find(|item| item.key == key))
                .filter(|item| item.chat == chat)
                .map(|item| item.key.clone())
        };
        if of_chat(&self.open).is_some() {
            self.open = None;
        }
        if let Some(key) = of_chat(&self.selected) {
            if let Some(head) = lines::head_of(&self.news, &key) {
                self.selected = Some(lines::block_key(head, chat));
            }
        }
    }

    /// Marks these items read.
    pub fn mark_read<'a>(&mut self, items: impl IntoIterator<Item = (&'a str, u64)>) {
        let marks = self.marks.get_or_insert_with(Marks::default);
        let mut changed = false;
        for (key, at) in items {
            changed |= marks.mark(key, at);
        }
        if changed {
            self.unsaved = true;
            self.apply_marks();
        }
    }

    /// Marks every reply read ("Mark all seen").
    pub fn mark_all(&mut self) {
        let all: Vec<(String, u64)> = self
            .news
            .replies()
            .map(|item| (item.key.clone(), item.at))
            .collect();
        self.mark_read(all.iter().map(|(key, at)| (key.as_str(), *at)));
    }

    /// Marks every reply of one chat seen: its chat was opened.
    pub fn read_chat(&mut self, chat: &str) {
        let replies: Vec<(String, u64)> = self
            .news
            .replies()
            .filter(|item| item.chat == chat)
            .map(|item| (item.key.clone(), item.at))
            .collect();
        self.mark_read(replies.iter().map(|(key, at)| (key.as_str(), *at)));
    }

    /// Opens an item, or closes it when it is open. Opening marks it seen.
    pub fn toggle(&mut self, key: &str) {
        if self.open.as_deref() == Some(key) {
            self.open = None;
            return;
        }
        self.open = Some(key.to_string());
        self.read(key);
    }

    /// Marks one item seen.
    pub fn read(&mut self, key: &str) {
        let at = self
            .news
            .replies()
            .find(|item| item.key == key)
            .map(|i| i.at);
        if let Some(at) = at {
            self.mark_read([(key, at)]);
        }
    }

    /// The items' unseen state after the marks changed, without waiting
    /// for the next read.
    fn apply_marks(&mut self) {
        let Some(marks) = &self.marks else {
            return;
        };
        let news = Arc::make_mut(&mut self.news);
        for item in news.recent.iter_mut().chain(news.older.iter_mut()) {
            if marks.has(&item.key) {
                item.unseen = false;
            }
        }
        self.recount();
    }

    fn recount(&mut self) {
        self.count = self.news.replies().filter(|item| item.unseen).count();
        self.unseen_chats = self
            .news
            .replies()
            .filter(|item| item.unseen)
            .map(|item| item.chat.clone())
            .collect();
    }

    /// Takes the items worked out again.
    pub fn take(&mut self, news: News) {
        self.news = Arc::new(news);
        let folds: Vec<(String, (ChatFold, u64))> = self.chat_folds.drain().collect();
        for (chat, (fold, at)) in folds {
            if self.newest(&chat).is_some_and(|newest| newest <= at) {
                self.chat_folds.insert(chat, (fold, at));
            }
        }
        self.recount();
    }
}

impl Folds for Board {
    fn only_unseen(&self) -> bool {
        self.only_unseen
    }

    fn head_folded(&self, head: Head) -> bool {
        self.is_folded(head)
    }

    fn chat_fold(&self, chat: &str) -> ChatFold {
        self.chat_folds
            .get(chat)
            .map_or(ChatFold::Default, |(fold, _)| *fold)
    }

    fn keep(&self, key: &str) -> bool {
        self.open.as_deref() == Some(key) || self.selected.as_deref() == Some(key)
    }
}

#[cfg(test)]
mod tests;
