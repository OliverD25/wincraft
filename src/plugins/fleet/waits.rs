//! The chats that wait for the user: those that need approval, ask, or have
//! a reply the user has not opened, in one flat list. F8 goes over them, and
//! the Inbox (`inbox`) is made of them and of the news. The PC chats come
//! from every part of the Chats tab (folded groups, folded forks), but not
//! the hidden ones; the server chats follow them. Needs approval first, then
//! Asks you, then Done; in each, the chat that waits longest first.

use std::collections::HashMap;
use std::sync::Arc;

pub use deck_engine::view::waits::flat;
use deck_engine::view::waits::{self, order};

use super::model::{Archived, Chat, ChatLine, Line, View};
use super::servers::aliases::group_name;
use super::servers::view::ServerLine;
use super::servers::Target;

/// The PC chats that wait, built with the Chats tab's lines.
#[derive(Debug, Default)]
pub struct Waits {
    pub lines: Arc<Vec<Line>>,
    /// The group of each listed chat that heads its family in a group, so
    /// its menu has Pin and Move to group as on the Chats tab.
    pub groups: HashMap<String, String>,
    /// Every line of the Chats tab with nothing folded.
    pub open: Vec<Line>,
    /// Where each chat stands in `open`.
    at: HashMap<String, usize>,
    /// The server chats that wait, in the tab's order, as looked at last
    /// (`handled_rows::track`).
    pub servers: Vec<(String, Target)>,
    /// The chats handled lately that are still listed, the newest first.
    pub handled: Vec<String>,
}

impl Waits {
    /// The PC chat's line among the Chats tab's open lines, when it is
    /// listed and not hidden.
    pub fn row(&self, id: &str) -> Option<&ChatLine> {
        match self.open.get(*self.at.get(id)?) {
            Some(Line::Chat(line)) => Some(line),
            _ => None,
        }
    }

    /// The listed PC chats.
    pub fn listed(&self) -> impl Iterator<Item = &str> {
        self.at.keys().map(String::as_str)
    }
}

/// The PC chats that wait, from the chats as the Chats tab lists them.
pub fn build(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Waits {
    waits::build(chats, archived, view, now).into()
}

impl From<waits::Waits> for Waits {
    fn from(waits: waits::Waits) -> Waits {
        let row = |(at, line): (usize, &Line)| match line {
            Line::Chat(c) if !c.hidden && !c.stand_in => Some((c.chat.id.to_string(), at)),
            _ => None,
        };
        Waits {
            at: waits.open.iter().enumerate().filter_map(row).collect(),
            lines: Arc::new(waits.lines),
            groups: waits.groups,
            open: waits.open,
            ..Waits::default()
        }
    }
}

/// The server chats of the Chats tab's server lines, without the server
/// lines, in the tab's order. With no server line above it, a row names its
/// server first in its grey tag: "home2".
pub fn server_chats(lines: Vec<ServerLine>) -> Vec<ServerLine> {
    let mut chats: Vec<ServerLine> = lines.into_iter().filter_map(tagged).collect();
    chats.sort_by_key(|line| match line {
        ServerLine::Chat { chat, .. } => order(chat),
        _ => (u8::MAX, u64::MAX),
    });
    chats
}

/// A server chat with its server named in its grey tag; None
/// for any other line.
pub fn tagged(line: ServerLine) -> Option<ServerLine> {
    let ServerLine::Chat {
        mut chat,
        server,
        greyed,
        pinned,
        hidden,
        kept,
    } = line
    else {
        return None;
    };
    chat.server = Some(group_name(&server));
    Some(ServerLine::Chat {
        chat,
        server,
        greyed,
        pinned,
        hidden,
        kept,
    })
}
