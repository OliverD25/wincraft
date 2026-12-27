//! The quick jump (stage D14): Ctrl+P opens a box with all sessions Fleet
//! knows, as VS Code's Ctrl+P does for files. Enter shows the marked one in
//! Fleet, Ctrl+Enter opens its chat, a middle click opens it in a tab that
//! stays. A session that has no page in Fleet (on a server, or archived)
//! opens at once.
//!
//! With nothing typed the sessions used last come first, and the mark stands
//! on the one before the one that shows, so Ctrl+P and Enter go back to it.
//! What is typed is matched as in the palette behind `cc`
//! (`deck_engine::view::search::found_in_scope`).
//!
//! The box is built when it opens, and again when the chats changed while it
//! is open. The sessions keep their order then, so none moves away from under
//! the mouse. The box's frame is in `overlay`.
//!
//! - `sessions`: what can be found, and in what order.
//! - `draw`: the rows.

pub mod draw;
mod sessions;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use deck_engine::view::search::{found_in_scope, Searched};
use egui::{Key, Ui, Vec2};

use crate::core::ui_bridge::HostChannel;

use super::chat_tabs;
use super::keep::{self, Away};
use super::model::Line;
use super::open_app;
use super::overlay::{lit, Act, Content};
use super::rows::Look;
use super::servers;
use super::window::DeckUi;
use sessions::{Kind, Session};

pub const HINT: &str = "Search all sessions";
pub const KEYS: &str = "Enter show \u{b7} Ctrl+Enter open the chat \u{b7} Esc close";
/// The same on a session with no page in Fleet.
pub const KEYS_OPEN: &str = "Enter open the chat \u{b7} Esc close";
pub const KEYS_SERVER: &str = "Enter open a terminal there \u{b7} Esc close";
const KEYS_NONE: &str = "Esc close";

const WIDTH: f32 = 640.0;
/// So many rows show; more scroll.
pub const ROWS: usize = 12;

pub struct Jump {
    /// In the order they are listed in while nothing is typed.
    sessions: Vec<Session>,
    /// The list's lines and the servers' answers they were made from.
    lines: Arc<Vec<Line>>,
    reads: u64,
    /// The places in `sessions` of what is listed now.
    found: Vec<usize>,
    text: String,
    /// The marked one, by its id: its place can change.
    marked: Option<String>,
    /// A chat shows in Fleet: it is the first session.
    shows: bool,
    /// How many rows show, and how far they are scrolled.
    fits: usize,
    scrolled: f32,
    /// The marked row is to come into view.
    reveal: bool,
}

impl Jump {
    pub fn new(look: &Look, state: &DeckUi) -> Self {
        let used = chat_tabs::used(state);
        let mut jump = Jump {
            sessions: sessions::all(look, state, &used),
            lines: Arc::clone(&state.cache.lines),
            reads: state.servers.reads(),
            found: Vec::new(),
            text: String::new(),
            marked: None,
            shows: false,
            fits: ROWS,
            scrolled: 0.0,
            reveal: true,
        };
        let first = jump.sessions.first().map(|one| one.chat.id.as_str());
        jump.shows = first.is_some() && first == chat_tabs::shown_now(state);
        jump.search();
        jump.mark_first();
        jump
    }

    /// Takes the chats as they are now, when something changed.
    pub fn follow(&mut self, look: &Look, state: &DeckUi) {
        let reads = state.servers.reads();
        if Arc::ptr_eq(&self.lines, &state.cache.lines) && self.reads == reads {
            return;
        }
        self.lines = Arc::clone(&state.cache.lines);
        self.reads = reads;
        let order: Vec<String> = self.sessions.iter().map(|s| s.chat.id.clone()).collect();
        self.sessions = sessions::all(look, state, &order);
        self.search();
        if self.at().is_none() {
            self.mark_first();
        }
    }

    fn search(&mut self) {
        if self.text.trim().is_empty() {
            self.found = (0..self.sessions.len()).collect();
            return;
        }
        let places = self.sessions.iter().enumerate();
        let places: HashMap<&str, usize> = places.map(|(at, s)| (s.chat.id.as_str(), at)).collect();
        // The usual ones first, whatever the others score.
        let (usual, others): (Vec<&Session>, Vec<&Session>) = self
            .sessions
            .iter()
            .partition(|one| one.kind == Kind::Usual);
        let found = |all: Vec<&Session>| -> Vec<usize> {
            let all: Vec<&Searched> = all.into_iter().map(|one| &one.chat).collect();
            found_in_scope(&all, &self.text, all.len())
                .into_iter()
                .filter_map(|(_, chat)| places.get(chat.id.as_str()).copied())
                .collect()
        };
        let mut all = found(usual);
        all.extend(found(others));
        // Letters scattered over a name are a weak match: those come last.
        all.sort_by_key(|at| !in_one_piece(&self.sessions[*at].chat, &self.text));
        self.found = all;
    }

    fn mark_first(&mut self) {
        let before = self.shows && self.text.trim().is_empty() && self.found.len() > 1;
        self.mark(usize::from(before));
    }

    fn mark(&mut self, at: usize) {
        let at = at.min(self.found.len().saturating_sub(1));
        let one = self.found.get(at).map(|at| &self.sessions[*at]);
        self.marked = one.map(|one| one.chat.id.clone());
        self.reveal = true;
    }

    /// The place of the marked one in what is listed.
    fn at(&self) -> Option<usize> {
        let marked = self.marked.as_ref()?;
        let mut found = self.found.iter();
        found.position(|at| self.sessions[*at].chat.id == *marked)
    }

    fn marked(&self) -> Option<&Session> {
        self.at().map(|at| &self.sessions[self.found[at]])
    }
}

/// Something typed stands in the name, the note, the project or the group.
fn in_one_piece(chat: &Searched, typed: &str) -> bool {
    let fields = [
        Some(&chat.title),
        chat.note.as_ref(),
        chat.project.as_ref(),
        Some(&chat.group),
    ];
    let mut fields = fields.into_iter().flatten();
    fields.any(|field| !lit(field, typed).is_empty())
}

impl Content for Jump {
    fn hint(&self) -> &'static str {
        HINT
    }

    fn width(&self) -> f32 {
        WIDTH
    }

    fn typed(&mut self, text: &str) {
        self.text = text.to_string();
        self.scrolled = 0.0;
        self.search();
        self.mark_first();
    }

    fn key(&mut self, key: Key, ctrl: bool) -> Option<Act> {
        let at = self.at().unwrap_or(0);
        let page = self.fits.saturating_sub(1).max(1);
        match key {
            Key::Enter => {
                let id = self.marked()?.chat.id.clone();
                return Some(if ctrl { Act::Open(id) } else { Act::Show(id) });
            }
            Key::ArrowUp => self.mark(at.saturating_sub(1)),
            Key::ArrowDown => self.mark(at + 1),
            Key::PageUp => self.mark(at.saturating_sub(page)),
            Key::PageDown => self.mark(at + page),
            Key::Home => self.mark(0),
            Key::End => self.mark(usize::MAX),
            _ => {}
        }
        None
    }

    fn height(&mut self, _ui: &Ui, _look: &Look, room: Vec2) -> f32 {
        let fits = ((room.y / draw::LINE).floor() as usize).clamp(1, ROWS);
        self.fits = fits.min(self.found.len()).max(1);
        self.fits as f32 * draw::LINE
    }

    fn show(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        draw::rows(ui, look, self)
    }

    fn foot(&self) -> &'static str {
        match self.marked().map(|one| (one.has_page, &one.kind)) {
            None => KEYS_NONE,
            Some((true, _)) => KEYS,
            Some((false, Kind::Server(_))) => KEYS_SERVER,
            Some((false, _)) => KEYS_OPEN,
        }
    }
}

/// Does what was asked in the box.
pub fn perform(act: Act, state: &mut DeckUi, to_host: &HostChannel) {
    match act {
        Act::Show(id) if chat_tabs::is_listed(state, &id) => {
            chat_tabs::show_chat(state, &id);
            if !state.page.shown {
                state.tab_keys.wants_right = true;
            }
        }
        Act::Stay(id) if state.page.shown && chat_tabs::is_listed(state, &id) => {
            chat_tabs::open_to_stay(state, &id);
        }
        Act::Stay(id) if chat_tabs::is_listed(state, &id) => {
            perform(Act::Show(id), state, to_host);
        }
        Act::Show(id) | Act::Open(id) | Act::Stay(id) => open(state, &id, to_host),
    }
}

/// Opens the chat as a click on its row does.
fn open(state: &DeckUi, id: &str, to_host: &HostChannel) {
    if let Some(chat) = state.chats.iter().find(|chat| chat.id == *id) {
        keep::open(chat, to_host);
    } else if let Some((server, folder)) = sessions::on_server(state, id) {
        servers::open_terminal(&server, folder.as_deref());
    } else if let Some(title) = sessions::archived_title(state, id) {
        open_app::open_away(Away::Archived, id, &title);
    }
}
