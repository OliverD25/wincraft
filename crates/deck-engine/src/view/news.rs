//! The replies of the chats: every one a chat finished in the last 24 hours,
//! each chat's latest older one, and the questions of the chats that wait
//! for the user. The Inbox (`view::inbox`) says where a chat stands. An
//! unfolded chat lists its unseen replies, or its newest when all are seen;
//! the rest fold until the user asks for them.
//!
//! A reply is unseen when it finished after the chat was last opened (its
//! agent's app tells it, or its window was seen in front) and it was not
//! read here. Reading an item here marks it seen; the marks are kept in a
//! small file for 7 days. A chat on a server has no such time, so only the
//! marks count for it.

pub mod collect;
pub mod lines;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use collect::News;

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

/// The news as the user left it: what is read and open.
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
    /// The chats with an unseen reply.
    pub unseen_chats: HashSet<String>,
    /// How many replies are unseen.
    pub count: usize,
    /// Goes up with each change of the items or of what is read.
    pub changes: u64,
    /// The marks changed since the app wrote them.
    unsaved: bool,
}

impl Board {
    /// What a closed window keeps: the marks.
    pub fn carry(&mut self) -> Board {
        Board {
            marks: self.marks.take(),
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

    /// Marks every reply read ("Mark all seen"), and the `more` ones that no
    /// item stands for.
    pub fn mark_all(&mut self, more: Vec<(String, u64)>) {
        let all: Vec<(String, u64)> = self
            .news
            .replies()
            .map(|item| (item.key.clone(), item.at))
            .chain(more)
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
        self.changes += 1;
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
        self.recount();
    }
}

#[cfg(test)]
mod tests;
