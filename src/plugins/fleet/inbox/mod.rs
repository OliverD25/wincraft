//! The tab Inbox (design section 39b): every chat that needs the user, once.
//! Which part a chat stands in, the order there and the one count are
//! `deck_engine::view::inbox`.
//!
//! - `draw`: the parts and their rows, which are the Chats tab's rows.
//! - `head`: the line of a part.
//! - `replies`: the replies under an unfolded row, read in place.
//! - `keys`: the keyboard on the tab.

pub(super) mod draw;
mod head;
pub(super) mod keys;
mod replies;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use deck_engine::view::inbox::{arrange, Given, Replies};
pub use deck_engine::view::inbox::{Part, Parts};
use deck_engine::view::news::collect::{key_of, Item};
use deck_engine::view::news::Marks;
use egui::Color32;

use crate::core::app::app;
use crate::core::clock;
use crate::core::theme::Tokens;

use super::marks;
use super::model::{Chat, InboxRow, Line, Mark};
use super::news::Tab;
use super::servers::view::ServerLine;
use super::servers::HostView;
use super::subs;
use super::window::{DeckUi, Pick};

pub const TAB: &str = "Inbox";
pub const EMPTY: &str =
    "Nothing waits for you.\nChats that ask you, need your OK or have a new reply show here.";

/// How a chat's replies show under its row.
#[derive(Clone, Debug, Default)]
struct Open {
    /// Every reply; else the new ones, or the newest when all are seen.
    all: bool,
    /// The replies that showed as new since it was unfolded: reading one
    /// does not take it away.
    kept: HashSet<String>,
}

/// A line of the tab the keyboard reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    Part(Part),
    Chat(String),
    Reply { chat: String, key: String },
}

/// What the parts were made of last.
#[derive(Default)]
struct Made {
    changes: u64,
    lines: Arc<Vec<Line>>,
    asks: Vec<String>,
    done: Vec<(String, u64)>,
    handled: Vec<String>,
    on_servers: Vec<String>,
    gone: usize,
    stays: Option<String>,
}

#[derive(Default)]
pub struct InboxUi {
    /// The parts as they are now, and as the tab shows them: no row moves
    /// under the mouse or while the user types.
    pub now: Parts,
    shown: Parts,
    /// The held questions whose controls the tab shows, by id: a new one
    /// waits too, for its controls push down what is below.
    held: Vec<String>,
    replies: Replies,
    made: Option<Made>,
    /// Rows wait to move.
    pub late: bool,
    /// The user did something to the rows, so they move at once.
    acted: bool,
    open: HashMap<String, Open>,
    gone: HashMap<String, u64>,
    /// The part or the reply the keyboard is on, and the picked line then:
    /// it holds only while that one stays picked.
    inner: Option<(Option<Pick>, At)>,
    scroll: bool,
    /// The lines the keyboard reaches, top to bottom, and the rows of PC
    /// chats, as drawn last.
    picks: Vec<At>,
    rows: Vec<Line>,
    /// What the rows of the server chats show besides the chat.
    server_rows: HashMap<String, InboxRow>,
    /// The picked chat does not keep its place: "Mark all seen" was for it.
    let_go: Option<String>,
    /// Goes up when a row was folded or unfolded.
    turns: u64,
}

/// What a picture of the tab stands on (`again`).
pub type Stands = (Option<At>, u64);

impl InboxUi {
    pub fn stands(&self) -> Stands {
        (self.inner.as_ref().map(|(_, at)| at.clone()), self.turns)
    }

    /// What a closed window keeps: what was taken out by hand.
    pub fn carry(&mut self) -> InboxUi {
        InboxUi {
            gone: std::mem::take(&mut self.gone),
            ..InboxUi::default()
        }
    }

    fn inner(&self, selected: Option<&Pick>) -> Option<&At> {
        let (of, at) = self.inner.as_ref()?;
        (of.as_ref() == selected).then_some(at)
    }

    /// The chat's newest reply, and how many of its replies are new.
    pub fn newest(&self, id: &str) -> Option<&Item> {
        self.replies.newest(id)
    }

    pub fn new_replies(&self, id: &str) -> usize {
        self.replies.unseen(id)
    }

    pub fn has_row(&self, id: &str) -> bool {
        self.picks
            .iter()
            .any(|at| matches!(at, At::Chat(of) if of == id))
    }

    pub fn shows_held(&self, id: &str) -> bool {
        self.held.iter().any(|held| held == id)
    }

    /// The rows of the PC chats, as drawn last.
    pub fn lines(&self) -> Vec<Line> {
        self.rows.clone()
    }

    /// What a server chat's row shows besides the chat.
    pub fn server_row(&self, id: &str) -> Option<Box<InboxRow>> {
        self.server_rows.get(id).cloned().map(Box::new)
    }
}

/// The number of the Inbox: the chats that need approval or ask and those
/// with a new reply, each once. The tab, mini mode, the tray and the agents
/// all show this one.
pub fn count(state: &DeckUi) -> usize {
    state.inbox.now.count
}

/// The colour of that number: as a question while a chat asks.
pub fn colour(state: &DeckUi, tokens: &Tokens) -> Color32 {
    match state.inbox.now.asks.is_empty() {
        true => tokens.accent,
        false => marks::colour(Mark::AsksYou, tokens),
    }
}

/// "3 chats in the Inbox".
pub fn count_words(count: usize) -> String {
    match count {
        1 => "1 chat in the Inbox".to_string(),
        n => format!("{n} chats in the Inbox"),
    }
}

/// The tray's tooltip. It always names the app; None leaves the plain one.
pub fn tray_tip(on: bool, count: usize) -> Option<String> {
    let words = count_words(count);
    (on && count > 0).then(|| format!("{} \u{2014} {words}", app().name))
}

/// Sorts the chats into the parts, when something they are made of changed.
pub(super) fn track(state: &mut DeckUi, servers: &[ServerLine], views: &[(String, HostView)]) {
    let made = made_of(state, servers, views);
    let inbox = &mut state.inbox;
    let same = inbox.made.as_ref().is_some_and(|was| was.same(&made));
    if !same {
        if inbox.made.as_ref().map(|was| was.changes) != Some(made.changes) {
            inbox.replies = Replies::new(&state.news.news);
        }
        let none = Marks::default();
        let given = Given {
            asks: &made.asks,
            done: &made.done,
            handled: &made.handled,
            gone: &inbox.gone,
            marks: state.news.marks.as_ref().unwrap_or(&none),
            stays: made.stays.as_deref(),
        };
        let on_servers: HashSet<&str> = made.on_servers.iter().map(String::as_str).collect();
        let listed = |id: &str| state.waits.row(id).is_some() || on_servers.contains(id);
        inbox.now = arrange(&inbox.replies, &given, listed);
        inbox.made = Some(made);
    }
    let rests = state.news.tab == Tab::Inbox && state.rows_rest;
    let acted = std::mem::take(&mut inbox.acted);
    let first = inbox.shown == Parts::default();
    inbox.late = inbox.shown != inbox.now && rests && !acted && !first;
    if !inbox.late && inbox.shown != inbox.now {
        inbox.shown = inbox.now.clone();
        let (open, shown) = (&mut inbox.open, &inbox.shown);
        inbox.let_go.take_if(|id| !shown.replies.contains(id));
        open.retain(|id, _| Part::ALL.iter().any(|part| shown.of(*part).contains(id)));
    }
    // The host thread may use the board: then they stay for one frame.
    let Ok(board) = state.answers.try_lock() else {
        return;
    };
    let held: Vec<String> = board.open().map(|held| held.id.clone()).collect();
    inbox.held.retain(|id| held.contains(id));
    let nothing = first && inbox.held.is_empty();
    if !rests || acted || nothing {
        inbox.held = held;
    } else {
        inbox.late |= held.len() > inbox.held.len();
    }
}

fn made_of(state: &DeckUi, servers: &[ServerLine], views: &[(String, HostView)]) -> Made {
    let mut asks = Vec::new();
    let mut done = Vec::new();
    let mut put = |chat: &Chat| {
        if chat.mark.asks_user() {
            asks.push(chat.id.to_string());
        } else {
            done.push((chat.id.to_string(), chat.since.unwrap_or_default()));
        }
    };
    for line in state.waits.lines.iter() {
        if let Line::Chat(line) = line {
            put(&line.chat);
        }
    }
    for line in servers {
        if let ServerLine::Chat { chat, .. } = line {
            put(chat);
        }
    }
    // A held question stands under its chat, whatever the chat says now: its
    // row does not leave with a half-written answer. The host thread may use
    // the board: then the rows stay as they are for one frame.
    let mut held: Vec<String> = match state.answers.try_lock() {
        Ok(board) => {
            let shown = |held: &super::answer::held::Held| {
                let id = state.waits.listed().find(|id| held.shows(id));
                id.map(str::to_string)
            };
            board.open().filter_map(shown).collect()
        }
        Err(_) => {
            let before = state.inbox.made.as_ref().map(|made| made.asks.clone());
            before.unwrap_or_default()
        }
    };
    held.retain(|id| !asks.contains(id));
    asks.extend(held);
    let on_servers = views.iter().flat_map(|(_, view)| &view.chats);
    let on_servers = on_servers
        .map(|chat| chat.id.to_string())
        .filter(|id| !state.saved.hidden.contains(id));
    // Also while the keyboard is on the sub-sessions of the row.
    let stays = match subs::came_from(state).or(state.selected.as_ref()) {
        Some(Pick::Chat(id)) if state.inbox.shown.replies.contains(id) => Some(id.clone()),
        _ => None,
    };
    Made {
        changes: state.news.changes,
        lines: Arc::clone(&state.waits.lines),
        asks,
        done,
        handled: state.waits.handled.clone(),
        on_servers: on_servers.collect(),
        gone: state.inbox.gone.len(),
        stays: stays
            .filter(|id| state.news.tab == Tab::Inbox && state.inbox.let_go.as_ref() != Some(id)),
    }
}

impl Made {
    fn same(&self, now: &Made) -> bool {
        self.changes == now.changes
            && Arc::ptr_eq(&self.lines, &now.lines)
            && self.gone == now.gone
            && self.stays == now.stays
            && self.asks == now.asks
            && self.done == now.done
            && self.handled == now.handled
            && self.on_servers == now.on_servers
    }
}

/// The key of the last answer of a chat that no reply stands for.
fn done_key(state: &DeckUi, id: &str) -> Option<String> {
    let inbox = &state.inbox;
    let (_, at) = inbox.made.as_ref()?.done.iter().find(|(of, _)| of == id)?;
    inbox.replies.newest(id).is_none().then(|| key_of(id, *at))
}

/// The user opened the chat: its replies are seen.
pub(super) fn opened(state: &mut DeckUi, id: &str) {
    let now = clock::now_ms();
    if let Some(key) = done_key(state, id) {
        state.news.read_more(&key, now);
    }
    state.news.read_chat(id, now);
}

/// "Mark all seen".
fn mark_all(state: &mut DeckUi, now: u64) {
    let new = state.inbox.now.replies.iter();
    let more = new.filter_map(|id| Some((done_key(state, id)?, now)));
    let more = more.collect();
    state.news.mark_all(more, now);
    state.inbox.acted = true;
    // What was being read is seen too, so its row does not stay for it.
    if let Some(Pick::Chat(id)) = &state.selected {
        state.inbox.let_go = Some(id.clone());
    }
}

/// Takes a chat out of the last part. It comes back with a newer reply, or
/// when it waited again.
fn remove(state: &mut DeckUi, id: &str) {
    state.handled.remove(id);
    let newest = state.inbox.replies.newest(id).map(|item| item.at);
    let done = state.inbox.made.as_ref();
    let done = done.and_then(|made| made.done.iter().find(|(of, _)| of == id));
    let at = newest.or(done.map(|(_, at)| *at)).unwrap_or_default();
    state.inbox.gone.insert(id.to_string(), at);
    state.inbox.made = None;
    state.inbox.acted = true;
    state.inbox.shown.older.retain(|of| of != id);
}

fn is_folded(state: &DeckUi, part: Part) -> bool {
    part.is_folded(&state.saved.inbox_turned)
}

/// Folds or unfolds a part. It is saved with the folds of the list.
fn turn(state: &mut DeckUi, part: Part) {
    let turned = &mut state.saved.inbox_turned;
    if !turned.remove(part.key()) {
        turned.insert(part.key().to_string());
    }
}

/// Unfolds the replies of a chat, or folds them away. A single one opens at
/// once.
fn unfold(state: &mut DeckUi, id: &str, now: u64) {
    state.inbox.turns += 1;
    let replies = &state.inbox.replies;
    if state.inbox.open.remove(id).is_some() {
        let open = state.news.open.as_deref();
        if open.is_some_and(|key| replies.of(id).iter().any(|item| item.key == key)) {
            state.news.open = None;
        }
        if matches!(&state.inbox.inner, Some((_, At::Reply { chat, .. })) if chat == id) {
            state.inbox.inner = None;
        }
        return;
    }
    let items = replies.of(id);
    let only = match items.as_slice() {
        [] => return,
        [only] => Some(only.key.clone()),
        _ => None,
    };
    state.inbox.open.insert(id.to_string(), Open::default());
    if let Some(key) = only.filter(|key| state.news.open.as_ref() != Some(key)) {
        state.news.toggle(&key, now);
    }
}

/// Every reply of an unfolded chat.
fn show_all(state: &mut DeckUi, id: &str) {
    state.inbox.turns += 1;
    state.inbox.open.entry(id.to_string()).or_default().all = true;
}

/// Puts the keyboard on a line.
fn go(state: &mut DeckUi, at: At) {
    match &at {
        At::Chat(id) => {
            state.selected = Some(Pick::Chat(id.clone()));
            state.inbox.inner = None;
            state.scroll_to_selected = true;
        }
        At::Reply { chat, .. } => {
            state.selected = Some(Pick::Chat(chat.clone()));
            state.inbox.inner = Some((state.selected.clone(), at));
            state.inbox.scroll = true;
        }
        At::Part(_) => {
            state.inbox.inner = Some((state.selected.clone(), at));
            state.inbox.scroll = true;
        }
    }
}

/// The name of the main chat of a sub-session on a server: the last known one
/// above it. For those of this PC the list knows it (`subs::main_name`).
pub(super) fn main_of<'a>(chat: &Chat, known: impl Fn(&str) -> Option<&'a Chat>) -> Option<String> {
    /// Parents can make a loop.
    const DEEPEST: usize = 20;
    let above = |of: &Chat| known(of.parent.as_deref()?).filter(|main| main.id != chat.id);
    let mut main = above(chat)?;
    for _ in 0..DEEPEST {
        match above(main) {
            Some(next) => main = next,
            None => break,
        }
    }
    Some(main.title.clone())
}
