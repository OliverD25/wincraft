//! `wincraft tabs list`, and `tabs open`, `close`, `pin` and `unpin <chat>`:
//! the open tabs for agents, through the agent door. They change only which tabs are
//! open. A tab that an agent opens is not picked, never takes the keyboard
//! and never brings the window to the front; the user finds it in the row.

use std::sync::MutexGuard;

use serde_json::{json, Value};

use super::super::icons::cli::{known_from_sessions, live, Known, Usage};
use super::super::page::Page;
use super::super::window::DeckUi;
use super::rules::{Of, MOST};
use super::{close, face, load, save_now, store};
use crate::core::app::app;
use crate::core::clock;

/// How a chat stands among the tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Closed,
    Preview,
    Open,
    Pinned,
}

impl Stand {
    pub fn word(self) -> &'static str {
        match self {
            Stand::Closed => "closed",
            Stand::Preview => "preview",
            Stand::Open => "open",
            Stand::Pinned => "pinned",
        }
    }
}

/// What `tabs open`, `close`, `pin` or `unpin` changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub from: Stand,
    /// Not as many tabs are pinned as can be.
    pub can_pin: bool,
}

fn unreachable() -> Usage {
    (
        app().list_words("Fleet's window state could not be read"),
        "try again in a moment; the WinCraft log may say why".to_string(),
    )
}

/// Runs `work` on the tabs as the window has them, also while it is hidden.
fn with_tabs<R>(work: impl FnOnce(&mut DeckUi) -> R) -> Option<R> {
    let state = live()?;
    let mut state: MutexGuard<DeckUi> = state.lock().ok()?;
    load(&mut state);
    state.chat_tabs.row.now_ms = clock::now_ms();
    Some(work(&mut state))
}

pub fn door_list() -> Result<Value, Usage> {
    with_tabs(|state| list(state)).ok_or_else(unreachable)
}

pub fn door_plan(who: &str) -> Result<Plan, Usage> {
    with_tabs(|state| {
        let mut known: Vec<Known> = state.chats.iter().map(known).collect();
        if known.is_empty() {
            known = known_from_sessions();
        }
        let chat = called(&known, who)?;
        Ok(Plan {
            from: stand(state, &chat.id),
            can_pin: state.chat_tabs.row.can_pin(),
            id: chat.id,
            name: chat.title,
        })
    })
    .unwrap_or_else(|| Err(unreachable()))
}

/// Opens, pins or closes the tab of a chat; false when the tabs are out of
/// reach.
pub fn door_set(id: &str, to: Stand) -> bool {
    with_tabs(|state| {
        set(state, id, to);
        save_now(state);
    })
    .is_some()
}

/// The read-back, to verify a change.
pub fn door_read(id: &str) -> Option<Stand> {
    with_tabs(|state| stand(state, id))
}

fn known(chat: &super::super::model::Chat) -> Known {
    Known {
        id: chat.id.to_string(),
        title: chat.title.clone(),
        is_sub: chat.parent.is_some(),
        under_a_row: false,
    }
}

/// The chat with this id, or the only one with this name.
pub(in crate::plugins::fleet) fn called(known: &[Known], who: &str) -> Result<Known, Usage> {
    let who = who.trim().trim_matches('"');
    if let Some(chat) = known.iter().find(|chat| chat.id == who) {
        return Ok(chat.clone());
    }
    let named = |chat: &&Known| chat.title.trim().eq_ignore_ascii_case(who);
    let found: Vec<&Known> = known.iter().filter(named).collect();
    match found.as_slice() {
        [chat] => Ok((*chat).clone()),
        [] => Err((
            format!("no chat on this PC is called \"{who}\""),
            "use the chat's id or its whole name; wincraft chats list shows them".to_string(),
        )),
        many => Err((
            format!("{} chats are called \"{who}\"", many.len()),
            format!(
                "use one of their ids: {}",
                many.iter()
                    .map(|chat| chat.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

pub(super) fn stand(state: &DeckUi, id: &str) -> Stand {
    let row = &state.chat_tabs.row;
    match row.find(&Of::Chat(id.to_string())) {
        None => Stand::Closed,
        Some(slot) if row.is_preview(slot) => Stand::Preview,
        Some(slot) if row.get(slot).is_some_and(|tab| tab.pinned) => Stand::Pinned,
        Some(_) => Stand::Open,
    }
}

pub(super) fn set(state: &mut DeckUi, id: &str, to: Stand) {
    let of = Of::Chat(id.to_string());
    let row = &mut state.chat_tabs.row;
    match to {
        Stand::Open | Stand::Preview => {
            let slot = row.open(of, Page::default());
            row.unpin(slot);
        }
        Stand::Pinned => {
            let slot = row.open(of, Page::default());
            row.pin(slot);
        }
        Stand::Closed => {
            if let Some(slot) = row.find(&of) {
                close(state, &[slot], slot);
            }
        }
    }
}

pub(super) fn list(state: &DeckUi) -> Value {
    let row = &state.chat_tabs.row;
    let tabs: Vec<Value> = row
        .all()
        .filter_map(|tab| {
            let face = face::of(state, tab)?;
            let (Of::Chat(id) | Of::Space(id)) = &tab.of;
            Some(json!({
                "chat": id,
                "name": face.name,
                "project": face.project,
                "page": tab.place.page.word(),
                "preview": face.preview,
                "pinned": face.pinned,
                "used_at": face.used_ms,
                "picked": face.picked,
            }))
        })
        .collect();
    let closed = face::closed(state).into_iter().map(|gone| {
        json!({
            "chat": gone.chat,
            "name": gone.face.name,
            "project": gone.face.project,
            "closed_at": gone.closed_ms,
        })
    });
    json!({
        "tabs": tabs,
        "closed": closed.collect::<Vec<Value>>(),
        "most": MOST,
        "saved_in": store::path().display().to_string(),
    })
}
