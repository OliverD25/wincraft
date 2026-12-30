//! The tabs at the top of the list, and the replies the tab Inbox shows
//! (`inbox`). What counts as unseen is `deck_engine::view::news`; server
//! chats are in it too.
//!
//! - `draw`: the tabs strip, the tab that is on, the mini mode count.
//! - `keys`: the keyboard on the tab that is on.

pub mod draw;
pub mod keys;

use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use deck_engine::agent::AgentChat;
use deck_engine::engine::Engine;
use deck_engine::view::news::collect::{Given, Source};
pub use deck_engine::view::news::{collect, lines as view, Board, Marks};

use crate::core::{config, renamed};

use super::parts;
use super::window::DeckUi;

/// The window's tabs. Projects shows only while its setting is on, and
/// Servers only while a server is listed.
/// Stats is always last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Chats,
    /// The chats that need the user, and the replies (`inbox`).
    Inbox,
    /// The tasks on the user in the projects' task lists (`tasks`).
    Tasks,
    /// The Claude app's projects (`projects::tab`).
    Projects,
    Servers,
    Stats,
}

/// Turns to a tab, whichever way the user asked for it: the keyboard goes to its list, also
/// from the right part.
pub(super) fn turn_to(state: &mut DeckUi, tab: Tab) {
    state.news.tab = tab;
    state.keyboard = true;
    parts::to_list(state);
}

pub fn path() -> PathBuf {
    renamed::file("news")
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

/// The tab that is on, and the replies as the user left them. Every way to read an item here also writes the marks file.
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
    /// What a closed window keeps: the marks.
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

    /// Marks every reply read ("Mark all seen"), and the `more` ones that no
    /// item stands for.
    pub fn mark_all(&mut self, more: Vec<(String, u64)>, now: u64) {
        self.board.mark_all(more);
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

    /// Marks an answer seen that no item stands for.
    pub fn read_more(&mut self, key: &str, now: u64) {
        self.board.mark_read([(key, now)]);
        self.save_marks(now);
    }
}

/// Builds the replies again from what was read last, and marks the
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
            left_out: &state.family.left_out,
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
