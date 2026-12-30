//! `wincraft tabs list`, `tabs open <chat>` and `tabs close <chat>`: the open
//! tabs for agents, through the agent door. They change only which tabs are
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

/// How a chat stands among the tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Closed,
    Preview,
    Open,
}

impl Stand {
    pub fn word(self) -> &'static str {
        match self {
            Stand::Closed => "closed",
            Stand::Preview => "preview",
            Stand::Open => "open",
        }
    }
}

/// What `tabs open` or `tabs close` changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub from: Stand,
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
            id: chat.id,
            name: chat.title,
        })
    })
    .unwrap_or_else(|| Err(unreachable()))
}

/// Opens or closes the tab of a chat; false when the tabs are out of reach.
pub fn door_set(id: &str, open: bool) -> bool {
    with_tabs(|state| {
        set(state, id, open);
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
        Some(_) => Stand::Open,
    }
}

pub(super) fn set(state: &mut DeckUi, id: &str, open: bool) {
    let of = Of::Chat(id.to_string());
    if open {
        state.chat_tabs.row.open(of, Page::default());
    } else if let Some(slot) = state.chat_tabs.row.find(&of) {
        close(state, &[slot], slot);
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
                "picked": face.picked,
            }))
        })
        .collect();
    json!({
        "tabs": tabs,
        "most": MOST,
        "saved_in": store::path().display().to_string(),
    })
}
