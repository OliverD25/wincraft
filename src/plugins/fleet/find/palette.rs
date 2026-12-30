//! The palette's group "Fleet chats" (design section 19): the same
//! search as the box, over chat names, notes, projects, groups and emoji. Enter
//! brings an open chat's window to the front, or opens a closed chat in
//! the Claude app. The row of an open chat stands for its window, so the
//! palette leaves that window out of "Windows" (`ResultItem::stands_for`).
//! The palette asks this provider while Fleet is on, and also while the list
//! is off in WinCraft: it needs no window. Kept chats
//! are listed also after the app archived them: "· archived" ends their
//! second line. Shift+Enter keeps a chat always listed, or stops keeping
//! it, as K does in the list; the palette stays open.
//!
//! Behind the scope word `cc` ("cc verdict") the same provider searches
//! only Fleet chats and adds the chats on the servers; an empty `cc `
//! lists them all, newest first. Only names, notes, projects and groups are
//! matched, never the text of a chat. Enter on a server chat opens a
//! terminal there, as a click on it in the window does.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use deck_engine::view::search;
pub use deck_engine::view::search::Searched;

use crate::core::agents::engine;
use crate::core::app::app;
use crate::core::claude_sessions;
use crate::search::{Action, Choice, Context, Glyph, IconRef, Query, ResultItem, SearchProvider};

use super::super::keep;
use super::super::labels::{status_words, time_label};
use super::super::model::{Archived, Chat, View};
use super::super::open_app;
use super::super::servers::draw::OPEN_TERMINAL;
use super::super::servers::{group_name, HostView};
use super::super::store::{self, Saved};
use super::super::window::DeckUi;
use super::super::{Handle, ID};

/// The heading over the chats the palette found.
pub fn group() -> &'static str {
    app().list_name
}
pub const BRING: &str = "Bring to front";
pub const OPENS: &str = "Opens the chat";
/// The word that, with a space after it, searches only Fleet chats.
pub const SCOPE: &str = "cc";
const OPEN_COMMAND: &str = "open:";
const TERMINAL_COMMAND: &str = "term:";
const KEEP_COMMAND: &str = "keep:";

/// The chats as the list would show them, unfolded.
pub fn from_chats(
    chats: &[Chat],
    archived: &Archived,
    saved: &Saved,
    settings: &super::super::Settings,
    now: u64,
) -> Vec<Searched> {
    let view = View {
        saved: saved.clone(),
        favorites: settings.favorites.clone(),
        ..View::default()
    };
    search::from_chats(chats, archived, &view, now)
}

/// The chats on the servers, as the window lists them (not the hidden ones).
pub fn from_servers(views: &[(String, HostView)], saved: &Saved) -> Vec<Searched> {
    views
        .iter()
        .flat_map(|(server, host)| {
            search::from_server(&host.chats, (server, &group_name(server)), saved)
        })
        .collect()
}

/// The palette's row for a chat.
pub fn row(chat: &Searched, score: i32, now: u64) -> ResultItem {
    let mut parts = Vec::new();
    let place = Some(&chat.group).filter(|group| !group.is_empty());
    if let Some(place) = place.or(chat.project.as_ref()) {
        parts.push(place.clone());
    }
    parts.push(status_words(chat.mark).to_string());
    parts.push(time_label(chat.since, now));
    parts.extend(chat.away.map(|away| keep::tag(away).to_string()));
    let (icon, choice) = match (&chat.server, chat.window.map(isize::from)) {
        (Some(_), _) => (
            IconRef::Glyph(Glyph::Deck),
            Choice {
                label: OPEN_TERMINAL.to_string(),
                action: Action::Provider {
                    provider: ID.to_string(),
                    command: format!("{TERMINAL_COMMAND}{}", chat.id),
                },
            },
        ),
        (None, Some(hwnd)) => (
            IconRef::Window {
                hwnd,
                exe: PathBuf::new(),
            },
            Choice {
                label: BRING.to_string(),
                action: Action::Activate(hwnd),
            },
        ),
        (None, None) => (
            IconRef::Glyph(Glyph::Deck),
            Choice {
                label: OPENS.to_string(),
                action: Action::Provider {
                    provider: ID.to_string(),
                    command: format!("{OPEN_COMMAND}{}", chat.id),
                },
            },
        ),
    };
    ResultItem {
        group: group().to_string(),
        title: chat.title.clone(),
        subtitle: parts.join(" \u{b7} "),
        icon,
        score,
        enter: Some(choice),
        shift_enter: keep_choice(chat),
        usage_key: Some(format!("chat/{}", chat.id)),
        open: chat.window.is_some(),
        stands_for: chat.window.map(isize::from),
        ..Default::default()
    }
}

/// Shift+Enter: "Always keep", or "Stop keeping" for a kept chat.
fn keep_choice(chat: &Searched) -> Option<Choice> {
    chat.can_keep.then(|| Choice {
        label: if chat.kept { keep::STOP } else { keep::KEEP }.to_string(),
        action: Action::Provider {
            provider: ID.to_string(),
            command: format!("{KEEP_COMMAND}{}", chat.id),
        },
    })
}

/// The rows for what is typed, best first.
pub fn rows(chats: &[Searched], text: &str, limit: usize, now: u64) -> Vec<ResultItem> {
    search::found(chats, text, limit.max(1))
        .into_iter()
        .map(|(score, chat)| row(chat, score, now))
        .collect()
}

/// The rows inside the scope: every chat, the PC's and the servers', that
/// matches, best first; with nothing typed, all of them, newest first.
pub fn scoped_rows(chats: &[&Searched], text: &str, limit: usize, now: u64) -> Vec<ResultItem> {
    search::found_in_scope(chats, text, limit.max(1))
        .into_iter()
        .map(|(score, chat)| row(chat, score, now))
        .collect()
}

pub struct Chats {
    shared: Handle,
    state: Arc<Mutex<DeckUi>>,
    pub(super) chats: Vec<Searched>,
    /// The chats on the servers, which only the scope `cc` lists.
    pub(super) servers: Vec<Searched>,
    /// The arrangement read from its file, while the window has none.
    saved: Option<Saved>,
}

impl Chats {
    pub fn new(shared: Handle, state: Arc<Mutex<DeckUi>>) -> Self {
        Self {
            shared,
            state,
            chats: Vec::new(),
            servers: Vec::new(),
            saved: None,
        }
    }

    /// Takes the chats the window has. With the window closed (it keeps
    /// no chats then), builds them from the sessions read last, each
    /// without its window, so Enter opens it in the Claude app.
    fn take(&mut self) {
        let now = claude_sessions::now_ms();
        let settings = match self.shared.try_lock() {
            Ok(shared) => shared.settings.clone(),
            Err(_) => return,
        };
        let Ok(state) = self.state.try_lock() else {
            return;
        };
        if !state.chats.is_empty() {
            self.chats = from_chats(&state.chats, &state.archived, &state.saved, &settings, now);
            let views = state.servers.views_with(|_| true);
            self.servers = from_servers(&views, &state.saved);
            return;
        }
        drop(state);
        engine().read_soon();
        let saved = self
            .saved
            .get_or_insert_with(|| store::load(&store::path()).start().0);
        let chats = engine().chats_while_closed(saved, (now, settings.cold_ms()));
        self.chats = from_chats(&chats, &Archived::new(), saved, &settings, now);
    }

    /// Keeps the chat or stops keeping it, in the window's arrangement
    /// when the window has read it, else in the file.
    fn toggle_keep(&mut self, id: &str) {
        let all = self.chats.iter_mut().chain(self.servers.iter_mut());
        let Some(chat) = all.into_iter().find(|chat| chat.id == id) else {
            return;
        };
        if !chat.can_keep {
            return;
        }
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if state.written.is_some() {
            keep::toggle(&mut state.saved, id, &chat.title);
            chat.kept = state.saved.kept.contains_key(id);
            super::super::window::commit(&mut state);
            return;
        }
        drop(state);
        let path = store::path();
        let (mut saved, writable) = store::load(&path).start();
        if !writable {
            return;
        }
        keep::toggle(&mut saved, id, &chat.title);
        chat.kept = saved.kept.contains_key(id);
        store::save(&path, &saved);
        self.saved = Some(saved);
    }
}

impl SearchProvider for Chats {
    fn id(&self) -> &'static str {
        ID
    }

    fn name(&self) -> &'static str {
        app().list_label("Fleet")
    }

    fn description(&self) -> &'static str {
        "Find a chat by its name, note, project or group; here also the chats on your servers"
    }

    fn scope(&self) -> Option<&'static str> {
        Some(SCOPE)
    }

    fn placeholder(&self) -> &'static str {
        app().list_label("Search Fleet\u{2026}")
    }

    fn blended(&self) -> bool {
        true
    }

    fn opened(&mut self) {
        self.saved = None;
        self.take();
    }

    fn query(&mut self, query: &Query, context: &Context) -> Vec<ResultItem> {
        if self.chats.is_empty() {
            self.take();
        }
        let now = claude_sessions::now_ms();
        let mut found = if query.prefix.is_some() {
            let all: Vec<&Searched> = self.chats.iter().chain(&self.servers).collect();
            scoped_rows(&all, &query.text, query.limit, now)
        } else {
            rows(&self.chats, &query.text, query.limit, now)
        };
        let mut plugins = context.plugins.iter();
        if plugins.any(|info| info.id == ID && info.list_off) {
            // "Always keep" is about the list, and there is none here.
            found.iter_mut().for_each(|row| row.shift_enter = None);
        }
        found
    }

    fn act(&mut self, command: &str, _context: &Context) -> crate::search::Reply {
        if let Some(id) = command.strip_prefix(KEEP_COMMAND) {
            self.toggle_keep(id);
            return crate::search::Reply::Stay;
        }
        if let Some(id) = command.strip_prefix(TERMINAL_COMMAND) {
            let at = self.servers.iter().find(|chat| chat.id == id);
            if let Some(at) = at.and_then(|chat| chat.server.as_ref()) {
                super::super::servers::open_terminal(&at.name, at.folder.as_deref());
            }
            return crate::search::Reply::Hide;
        }
        let id = command.strip_prefix(OPEN_COMMAND);
        let chat = id.and_then(|id| self.chats.iter().find(|chat| chat.id == id));
        match chat.map(|chat| (chat, chat.away)) {
            Some((chat, Some(away))) => open_app::open_away(away, &chat.id, &chat.title),
            Some((chat, None)) => open_app::open_without_window(&chat.id, &chat.title),
            None => {}
        }
        crate::search::Reply::Hide
    }
}
