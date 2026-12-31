//! The Inbox: every chat that needs the user, once. On top the chats that
//! ask (`Part::Asks`), then those with a new reply, the newest first, then
//! what was handled and the older replies, folded at first.
//!
//! `count` is the one number of the Inbox: the tab, mini mode and the agents
//! show it. Fleet's icons show one half of it (`Counts`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::news::collect::{key_of, Item, News};
use super::news::Marks;

/// The three parts of the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    Asks,
    Replies,
    Older,
}

impl Part {
    pub const ALL: [Part; 3] = [Part::Asks, Part::Replies, Part::Older];

    pub fn name(self) -> &'static str {
        match self {
            Part::Asks => "Asks you",
            Part::Replies => "New replies",
            Part::Older => "Handled and older replies",
        }
    }

    /// Its name in the saved file and for agents.
    pub fn key(self) -> &'static str {
        match self {
            Part::Asks => "asks",
            Part::Replies => "new-replies",
            Part::Older => "older",
        }
    }

    /// Whether it is folded, with the parts the user turned to the other
    /// way than they are at first.
    pub fn is_folded(self, turned: &std::collections::BTreeSet<String>) -> bool {
        (self == Part::Older) != turned.contains(self.key())
    }
}

/// The news by chat, so a row finds its replies without a search.
#[derive(Clone, Debug, Default)]
pub struct Replies {
    news: Arc<News>,
    /// The places of each chat's items among `News::all`: the question of a
    /// chat that waits, then its replies, the newest first.
    by_chat: HashMap<String, Vec<usize>>,
}

impl Replies {
    pub fn new(news: &Arc<News>) -> Replies {
        let mut by_chat: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, item) in news.all().enumerate() {
            by_chat.entry(item.chat.clone()).or_default().push(at);
        }
        Replies {
            news: Arc::clone(news),
            by_chat,
        }
    }

    fn at(&self, at: usize) -> Option<&Item> {
        let news = &self.news;
        let recent = news.pinned.len();
        let older = recent + news.recent.len();
        match at {
            at if at < recent => news.pinned.get(at),
            at if at < older => news.recent.get(at - recent),
            at => news.older.get(at - older),
        }
    }

    pub fn of(&self, chat: &str) -> Vec<&Item> {
        let places = self.by_chat.get(chat).map_or(&[][..], Vec::as_slice);
        places.iter().filter_map(|at| self.at(*at)).collect()
    }

    pub fn has(&self, chat: &str) -> bool {
        self.by_chat.contains_key(chat)
    }

    /// The chat's newest reply; its question is none.
    pub fn newest(&self, chat: &str) -> Option<&Item> {
        self.of(chat).into_iter().find(|item| item.mark.is_none())
    }

    /// How many of its replies are new.
    pub fn unseen(&self, chat: &str) -> usize {
        unseen(&self.of(chat))
    }
}

/// How many of the items are new replies; a question is none.
pub fn unseen(items: &[&Item]) -> usize {
    let new = |item: &&&Item| item.unseen && item.mark.is_none();
    items.iter().filter(new).count()
}

/// What the parts are made of besides the replies.
pub struct Given<'a> {
    /// The chats that need approval or ask, in their order.
    pub asks: &'a [String],
    /// The chats whose last answer was not opened, with its time. One whose
    /// replies are known counts by them.
    pub done: &'a [(String, u64)],
    /// The chats that stopped waiting, the newest first.
    pub handled: &'a [String],
    /// The chats taken out of the last part by hand, with the time of their
    /// newest reply then: a newer one brings them back.
    pub gone: &'a HashMap<String, u64>,
    pub marks: &'a Marks,
    /// The chat being read: it keeps its place among the new ones.
    pub stays: Option<&'a str>,
}

/// The chats of each part, top to bottom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub asks: Vec<String>,
    pub replies: Vec<String>,
    pub older: Vec<String>,
    /// The chats that ask and those with a new reply, each once.
    pub count: usize,
}

/// `Parts::count` by its two halves; a chat that asks is not among the
/// replies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub asks: usize,
    pub replies: usize,
}

impl Parts {
    pub fn counts(&self) -> Counts {
        Counts {
            asks: self.asks.len(),
            replies: self.count.saturating_sub(self.asks.len()),
        }
    }

    pub fn of(&self, part: Part) -> &[String] {
        match part {
            Part::Asks => &self.asks,
            Part::Replies => &self.replies,
            Part::Older => &self.older,
        }
    }
}

/// Sorts the chats into the parts. `listed`: the chat has a row.
pub fn arrange(replies: &Replies, given: &Given, listed: impl Fn(&str) -> bool) -> Parts {
    let mut asks: Vec<String> = Vec::new();
    for id in given.asks.iter().filter(|id| listed(id)) {
        if !asks.contains(id) {
            asks.push(id.clone());
        }
    }
    let mut taken: HashSet<&str> = asks.iter().map(String::as_str).collect();
    let mut new: Vec<(&str, u64)> = Vec::new();
    let mut seen: Vec<(&str, u64)> = Vec::new();
    for id in replies.by_chat.keys().map(String::as_str) {
        if let Some(newest) = replies.newest(id).filter(|_| !taken.contains(id)) {
            let part = if replies.unseen(id) > 0 {
                &mut new
            } else {
                &mut seen
            };
            part.push((id, newest.at));
        }
    }
    for (id, at) in given.done {
        if replies.newest(id).is_none() && !taken.contains(id.as_str()) {
            let read = given.marks.has(&key_of(id, *at));
            let part = if read { &mut seen } else { &mut new };
            part.push((id, *at));
        }
    }
    for part in [&mut new, &mut seen] {
        part.retain(|(id, _)| listed(id));
        part.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        part.dedup_by(|a, b| a.0 == b.0);
    }
    let count = asks.len() + new.len();
    if let Some(at) = seen.iter().position(|(id, _)| Some(*id) == given.stays) {
        let stays = seen.remove(at);
        let place = new.partition_point(|(id, at)| (stays.1, *id) < (*at, stays.0));
        new.insert(place, stays);
    }
    taken.extend(new.iter().map(|(id, _)| *id));
    let handled = given.handled.iter().map(String::as_str);
    let mut older: Vec<&str> = handled
        .filter(|id| !taken.contains(id) && listed(id))
        .collect();
    let left = |id: &str, at: u64| given.gone.get(id).is_some_and(|gone| at <= *gone);
    for (id, at) in seen {
        if !older.contains(&id) && !left(id, at) {
            older.push(id);
        }
    }
    let owned = |ids: Vec<&str>| ids.into_iter().map(str::to_string).collect();
    Parts {
        replies: new.iter().map(|(id, _)| id.to_string()).collect(),
        older: owned(older),
        asks,
        count,
    }
}

#[cfg(test)]
mod tests;
