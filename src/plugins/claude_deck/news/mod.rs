//! ClaudeDeck's News tab (design sections 13 and 14). What it lists, what
//! counts as unseen and how a chat's block folds is
//! `deck_engine::view::news`; server chats are in it too.
//!
//! - `view`: the lines the tab shows, the counts and the words.
//! - `draw`: the tabs strip, the tab, the mini mode count.
//! - `groups`: drawing a chat's block line, its replies and the
//!   "earlier replies" line.
//! - `keys`: the keyboard on the tab.

pub mod draw;
mod groups;
mod head;
pub mod keys;
pub mod view;

use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use deck_engine::agent::AgentChat;
use deck_engine::engine::Engine;
use deck_engine::view::news::collect::{Given, Source};
pub use deck_engine::view::news::{collect, Board, Marks};

use crate::core::config;

use super::window::DeckUi;

const FILE: &str = "claude_deck.news.json";

/// The window's tabs. Servers shows only while a server is listed.
/// Stats is always last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Chats,
    /// The chats that wait for the user (`waits`).
    Waits,
    /// The tasks on the user in the projects' task lists (`tasks`).
    Tasks,
    News,
    Servers,
    Stats,
}

pub fn path() -> PathBuf {
    config::plugins_dir().join(FILE)
}

/// Writes the marks, without the old ones.
fn save(path: &Path, marks: &Marks, now: u64) {
    let Some(text) = marks.text(now) else {
        return;
    };
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("Fleet: could not save which replies were read: {err}");
    }
}

/// The News part of the window's state: the tab, and the news as the user
/// left it. Every way to read an item here also writes the marks file.
#[derive(Debug, Default)]
pub struct NewsUi {
    pub tab: Tab,
    /// Where the marks are kept; None is the real file.
    pub file: Option<PathBuf>,
    pub board: Board,
}

impl Deref for NewsUi {
    type Target = Board;

    fn deref(&self) -> &Board {
        &self.board
    }
}

impl DerefMut for NewsUi {
    fn deref_mut(&mut self) -> &mut Board {
        &mut self.board
    }
}

impl NewsUi {
    /// What a closed window keeps: the marks and the switch.
    pub fn carry(&mut self) -> NewsUi {
        NewsUi {
            tab: Tab::default(),
            file: self.file.take(),
            board: self.board.carry(),
        }
    }

    fn file(&self) -> PathBuf {
        self.file.clone().unwrap_or_else(path)
    }

    fn save_marks(&mut self, now: u64) {
        let file = self.file();
        if let Some(marks) = self.board.to_save() {
            save(&file, marks, now);
        }
    }

    /// Marks every reply in the tab read ("Mark all seen").
    pub fn mark_all(&mut self, now: u64) {
        self.board.mark_all();
        self.save_marks(now);
    }

    /// Marks every reply of one chat seen: its chat was opened.
    pub fn read_chat(&mut self, chat: &str, now: u64) {
        self.board.read_chat(chat);
        self.save_marks(now);
    }

    /// Opens an item, or closes it when it is open. Opening marks it seen.
    pub fn toggle(&mut self, key: &str, now: u64) {
        self.board.toggle(key);
        self.save_marks(now);
    }

    /// Marks one item seen.
    pub fn read(&mut self, key: &str, now: u64) {
        self.board.read(key);
        self.save_marks(now);
    }
}

/// Builds the News items again from what was read last, and marks the
/// chats that have an unseen reply. Called with each build of the chats.
pub fn refresh(state: &mut DeckUi, known: &[AgentChat], engine: &Engine, now: u64) {
    if state.news.marks.is_none() {
        state.news.marks = Some(Marks::load(&state.news.file(), now));
    }
    let views = state.servers.views();
    let hidden = &state.saved.hidden;
    let on_servers = views.iter().flat_map(|(server, view)| {
        view.chats
            .iter()
            .filter(|chat| !hidden.contains(chat.id.key()))
            .map(|chat| Source {
                chat,
                replies: view.replies.get(chat.id.key()).map_or(&[], Vec::as_slice),
                focused: None,
                server: Some(server),
            })
    });
    let news = engine.news(
        Given {
            known,
            chats: &state.chats,
            hidden,
            seen: &state.seen,
            more: on_servers.collect(),
            marks: state.news.marks.as_ref().unwrap_or(&Marks::default()),
        },
        now,
    );
    state.news.take(news);
    let unseen = &state.news.board.unseen_chats;
    for chat in &mut state.chats {
        chat.news = unseen.contains(chat.id.key());
    }
}

#[cfg(test)]
mod tests;
