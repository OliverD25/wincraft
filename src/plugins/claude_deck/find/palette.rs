//! The palette's group "ClaudeDeck chats" (design section 19): the same
//! search as the box, over chat names, notes, projects, groups and emoji. Enter
//! brings an open chat's window to the front, or opens a closed chat in
//! the Claude app. The row of an open chat stands for its window, so the
//! palette leaves that window out of "Windows" (`ResultItem::stands_for`).
//! The palette asks this provider only while ClaudeDeck is on. Kept chats
//! are listed also after the app archived them: "· archived" ends their
//! second line. Shift+Enter keeps a chat always listed, or stops keeping
//! it, as K does in the list; the palette stays open.
//!
//! Behind the scope word `cc` ("cc verdict") the same provider searches
//! only ClaudeDeck chats and adds the chats on the servers; an empty `cc `
//! lists them all, newest first. Only names, notes, projects and groups are
//! matched, never the text of a chat. Enter on a server chat opens a
//! terminal there, as a click on it in the window does.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use deck_engine::agent::AgentChat;
use deck_engine::chats::{Activity, Doing};
use deck_engine::snapshot::with_window;

use crate::core::agents::engine;
use crate::core::claude_sessions;
use crate::search::{Action, Choice, Context, Glyph, IconRef, Query, ResultItem, SearchProvider};
use crate::ui::fuzzy;

use super::super::keep::{self, Away};
use super::super::labels::{status_words, time_label};
use super::super::model::{self, Archived, Chat, Line, Mark, View};
use super::super::open_app;
use super::super::servers::draw::OPEN_TERMINAL;
use super::super::servers::{group_name, HostView};
use super::super::store::{self, Saved};
use super::super::window::DeckUi;
use super::super::{Handle, ID};
use super::{hits, needle, parts, project_of, unfolded, Head, COLD_GROUP};

pub const GROUP: &str = "Fleet chats";
pub const BRING: &str = "Bring to front";
pub const OPENS: &str = "Opens the chat";
/// The word that, with a space after it, searches only ClaudeDeck chats.
pub const SCOPE: &str = "cc";
const OPEN_COMMAND: &str = "open:";
const TERMINAL_COMMAND: &str = "term:";
const KEEP_COMMAND: &str = "keep:";
/// A match outside the name ranks a little below one in it.
const NOT_IN_NAME: i32 = 5;

/// One chat as the palette searches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Searched {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    /// The emoji the chat shows (`icons`).
    pub icon: Option<String>,
    pub project: Option<String>,
    /// The group's name, or "Cold chats".
    pub group: String,
    pub mark: Mark,
    pub since: Option<u64>,
    pub window: Option<isize>,
    /// A kept chat the app archived or no longer has.
    pub away: Option<Away>,
    /// Marked "Always keep".
    pub kept: bool,
    /// Can be kept: not a fork in a terminal.
    pub can_keep: bool,
    /// Set for a chat on a server.
    pub server: Option<ServerAt>,
}

/// Where a server chat runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerAt {
    /// The server's ssh name.
    pub name: String,
    pub folder: Option<String>,
}

/// The chats that can be searched, from lines built with nothing folded.
pub fn searched(lines: &[Line]) -> Vec<Searched> {
    let mut out = Vec::new();
    for (head, chats) in parts(lines) {
        let group = match head {
            Head::Group(group) => group.name.clone(),
            Head::Cold => COLD_GROUP.to_string(),
            Head::Loose => String::new(),
        };
        for line in chats.into_iter().filter(|line| !line.stand_in) {
            out.push(Searched {
                id: line.chat.id.to_string(),
                title: line.chat.title.clone(),
                note: line.note.clone(),
                icon: line.icon.emoji().map(str::to_string),
                project: project_of(line),
                group: group.clone(),
                mark: line.chat.mark,
                since: line.chat.since,
                window: line.chat.window.map(isize::from),
                away: line.chat.away,
                kept: line.kept,
                can_keep: keep::can_keep(line),
                server: None,
            });
        }
    }
    out
}

/// The chats as the list would show them, unfolded.
pub fn from_chats(
    chats: &[Chat],
    archived: &Archived,
    saved: &Saved,
    settings: &super::super::Settings,
    now: u64,
) -> Vec<Searched> {
    let view = View {
        only_open: false,
        fold_cold: settings.fold_cold,
        hidden_open: false,
        add_open: false,
        saved: unfolded(saved),
        cold_ms: settings.cold_ms(),
        favorites: settings.favorites.clone(),
    };
    searched(&model::lines(chats, archived, &view, now))
}

/// The chats on the servers, as the window lists them (not the hidden ones).
pub fn from_servers(views: &[(String, HostView)], saved: &Saved) -> Vec<Searched> {
    let mut out = Vec::new();
    for (server, host) in views {
        for chat in host
            .chats
            .iter()
            .filter(|c| !saved.hidden.contains(c.id.key()))
        {
            out.push(Searched {
                id: chat.id.to_string(),
                title: chat.title.clone(),
                note: saved.notes.get(chat.id.key()).cloned(),
                icon: saved.icons.get(chat.id.key()).cloned(),
                project: chat.folder.as_deref().map(model::group_name),
                group: group_name(server),
                mark: chat.mark,
                since: chat.since,
                window: None,
                away: None,
                kept: saved.kept.contains_key(chat.id.key()),
                can_keep: true,
                server: Some(ServerAt {
                    name: server.clone(),
                    folder: chat.folder.clone(),
                }),
            });
        }
    }
    out
}

/// How well a chat matches, or None when it does not.
pub fn score(chat: &Searched, text: &str, needle: &str) -> Option<i32> {
    if hits(&chat.title, needle) {
        return Some(fuzzy::score(text.trim(), &chat.title).unwrap_or(1));
    }
    if icon_hits(chat, text) {
        return Some(1 - NOT_IN_NAME);
    }
    let other = [
        chat.note.as_deref(),
        chat.project.as_deref(),
        Some(&chat.group),
    ];
    other
        .into_iter()
        .flatten()
        .find(|words| hits(words, needle))
        .map(|words| fuzzy::score(text.trim(), words).unwrap_or(1) - NOT_IN_NAME)
}

/// The `cc` scope's match: the letters of each typed word in order in one
/// field, the words in any order, as the rest of the palette matches
/// ("wcr" and "rust win" find "WinCraft Rust"; asked 2026-12-16). A match
/// in the name ranks above one in the note, project or group. Only the
/// scope uses it: a few scattered letters would flood the blended list.
pub fn fuzzy_score(chat: &Searched, text: &str) -> Option<i32> {
    if let Some(score) = fuzzy::words_score(text, &chat.title) {
        return Some(score);
    }
    if icon_hits(chat, text) {
        return Some(1 - NOT_IN_NAME);
    }
    [
        chat.note.as_deref(),
        chat.project.as_deref(),
        Some(chat.group.as_str()),
    ]
    .into_iter()
    .flatten()
    .filter_map(|field| fuzzy::words_score(text, field))
    .max()
    .map(|score| score - NOT_IN_NAME)
}

/// The chat's emoji is the typed text: an emoji has no letters to match.
fn icon_hits(chat: &Searched, text: &str) -> bool {
    let text = text.trim();
    super::super::icons::clean(text).as_deref() == Some(text)
        && chat
            .icon
            .as_deref()
            .is_some_and(|icon| super::super::icons::hits(icon, text))
}

/// The palette's row for a chat.
pub fn row(chat: &Searched, score: i32, now: u64) -> ResultItem {
    let mut parts = Vec::new();
    if !chat.group.is_empty() {
        parts.push(chat.group.clone());
    }
    parts.push(status_words(chat.mark).to_string());
    parts.push(time_label(chat.since, now));
    parts.extend(chat.away.map(|away| keep::tag(away).to_string()));
    let (icon, choice) = match (&chat.server, chat.window) {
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
        group: GROUP.to_string(),
        title: chat.title.clone(),
        subtitle: parts.join(" \u{b7} "),
        icon,
        score,
        enter: Some(choice),
        shift_enter: keep_choice(chat),
        usage_key: Some(format!("chat/{}", chat.id)),
        open: chat.window.is_some(),
        stands_for: chat.window,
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
    let needle = needle(text);
    if needle.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(i32, &Searched)> = chats
        .iter()
        .filter_map(|chat| score(chat, text, &needle).map(|score| (score, chat)))
        .collect();
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found
        .into_iter()
        .take(limit.max(1))
        .map(|(score, chat)| row(chat, score, now))
        .collect()
}

/// The rows inside the scope: every chat, the PC's and the servers', that
/// matches, best first; with nothing typed, all of them, newest first.
pub fn scoped_rows(chats: &[&Searched], text: &str, limit: usize, now: u64) -> Vec<ResultItem> {
    let needle = needle(text);
    let limit = limit.max(1);
    if needle.is_empty() {
        let mut all: Vec<&Searched> = chats.to_vec();
        all.sort_by_key(|chat| std::cmp::Reverse(chat.since));
        return all
            .into_iter()
            .take(limit)
            .map(|chat| row(chat, 0, now))
            .collect();
    }
    let mut found: Vec<(i32, &Searched)> = chats
        .iter()
        .filter_map(|chat| fuzzy_score(chat, text).map(|score| (score, *chat)))
        .collect();
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found
        .into_iter()
        .take(limit)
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
        let cold_ms = settings.cold_ms();
        let known = engine().chats(now);
        let mut chats: Vec<Chat> = known
            .iter()
            .map(|known| without_window(known, (now, cold_ms)))
            .collect();
        let missing = keep::missing(engine(), &chats, &saved.kept);
        if !known.is_empty() && !missing.is_empty() {
            let archived = keep::archived_chats(engine(), &missing, now)
                .iter()
                .map(|known| without_window(known, (now, cold_ms)))
                .collect();
            keep::add_rows(&mut chats, archived, &missing, &saved.kept);
        }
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

/// A chat while ClaudeDeck's window is closed. Its running jobs are not
/// followed then, so a chat whose turn is over counts as idle.
fn without_window(known: &AgentChat, times: (u64, u64)) -> Chat {
    let mut known = known.clone();
    let activity = &mut known.told.activity;
    if activity.doing == Some(Doing::Background) {
        *activity = Activity {
            doing: Some(Doing::Idle),
            ..Activity::default()
        };
    }
    with_window(&known, None, times)
}

impl SearchProvider for Chats {
    fn id(&self) -> &'static str {
        ID
    }

    fn name(&self) -> &'static str {
        "Fleet"
    }

    fn description(&self) -> &'static str {
        "Find a Fleet chat by its name, note, project or group; here also the chats on your servers"
    }

    fn scope(&self) -> Option<&'static str> {
        Some(SCOPE)
    }

    fn placeholder(&self) -> &'static str {
        "Search Fleet chats\u{2026}"
    }

    fn blended(&self) -> bool {
        true
    }

    fn opened(&mut self) {
        self.saved = None;
        self.take();
    }

    fn query(&mut self, query: &Query, _context: &Context) -> Vec<ResultItem> {
        if self.chats.is_empty() {
            self.take();
        }
        let now = claude_sessions::now_ms();
        if query.prefix.is_some() {
            let all: Vec<&Searched> = self.chats.iter().chain(&self.servers).collect();
            return scoped_rows(&all, &query.text, query.limit, now);
        }
        rows(&self.chats, &query.text, query.limit, now)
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
