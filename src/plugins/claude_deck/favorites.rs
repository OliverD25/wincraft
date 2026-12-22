//! Favorite chats: the Favorites group at the top of the Chats tab. A
//! favorite shows only there, with its forks; its own project group still
//! holds it, so it goes back there when it is removed. Only a chat at the
//! top of its family can be a favorite. Favorite N holds QuickJump's
//! Quick access number N (the first ten), through `core::quick_pins`.
//!
//! The order is the setting `favorites` (chat ids split by `|`), so an
//! agent changes it with `setting set` and gets Undo, the audit line and
//! `--dry-run` from the agent door (`cli`). The window keeps a working copy
//! (`Favs`) and sends every change it makes to the host as that setting.

pub mod cli;
pub mod draw;
pub(super) mod lines;

use serde_json::Value;

use crate::core::quick_pins::{self, Ask, Favorite};
use crate::core::ui_bridge::{HostChannel, HostRequest};

use super::model::{Chat, ChatLine};
use super::store::Saved;
use super::window::DeckUi;
use super::ID;

pub const KEY: &str = "favorites";
pub const LABEL: &str = "Favorite chats";
pub const HELP: &str = "The chats in the Favorites group at the top of the Chats tab, in their order, as chat ids split by |. Favorite 1 to 10 hold Quick access numbers 1 to 0. Change them with the chat's right-click menu.";
/// The Favorites group's line id. No saved group has it: saved ids are
/// "new" and "g1", "g2", ...
pub const GROUP_ID: &str = "favorites";
pub const GROUP_NAME: &str = "Favorites";
pub const ADD: &str = "Add to favorites";
pub const REMOVE: &str = "Remove from favorites";
/// The favorites that hold a Quick access number.
pub const NUMBERED: usize = quick_pins::SLOTS;

/// The box at the very left of a row in the Favorites group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    /// A favorite with its Quick access place (from 0).
    Number(usize),
    /// A favorite past the tenth, or a fork under a favorite: an empty
    /// place, so the names stay in line.
    Empty,
}

/// The badge of the favorite at `index` in the order.
pub fn badge_of(index: usize) -> Badge {
    if index < NUMBERED {
        Badge::Number(index)
    } else {
        Badge::Empty
    }
}

/// The setting's text as a list: no empty entries, each chat once.
pub fn parse(text: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for id in text.split('|').map(str::trim).filter(|id| !id.is_empty()) {
        if !list.iter().any(|known| known == id) {
            list.push(id.to_string());
        }
    }
    list
}

pub fn text(list: &[String]) -> String {
    list.join("|")
}

pub fn read(settings: &Value) -> Vec<String> {
    parse(
        settings
            .get(KEY)
            .and_then(Value::as_str)
            .unwrap_or_default(),
    )
}

/// Whether the chat of this row can be a favorite: a chat at the top of
/// its family, in a group or in Favorites, that is not hidden, waiting to
/// be added, or a terminal fork. Server chats have their own menu.
pub fn can_be(line: &ChatLine, in_group: bool) -> bool {
    line.depth == 0
        && in_group
        && !line.hidden
        && !line.adding
        && line.chat.terminal.is_none()
        && line.chat.parent.is_none()
}

/// Adds the chat at the end. False when it is a favorite already.
pub fn add(list: &mut Vec<String>, id: &str) -> bool {
    if list.iter().any(|known| known == id) {
        return false;
    }
    list.push(id.to_string());
    true
}

/// Takes the chat out; the favorites below move up one.
pub fn remove(list: &mut Vec<String>, id: &str) -> bool {
    let before = list.len();
    list.retain(|known| known != id);
    list.len() != before
}

/// Moves the chat to place `to` (from 0; past the end is the end).
pub fn move_to(list: &mut Vec<String>, id: &str, to: usize) -> bool {
    let Some(from) = list.iter().position(|known| known == id) else {
        return false;
    };
    let to = to.min(list.len() - 1);
    if from == to {
        return false;
    }
    let moving = list.remove(from);
    list.insert(to, moving);
    true
}

/// `Alt+Up` (`up`) or `Alt+Down`: one place, never out of the group.
pub fn step(list: &mut Vec<String>, id: &str, up: bool) -> bool {
    let Some(at) = list.iter().position(|known| known == id) else {
        return false;
    };
    match (up, at) {
        (true, 0) => false,
        (true, at) => move_to(list, id, at - 1),
        (false, at) if at + 1 >= list.len() => false,
        (false, at) => move_to(list, id, at + 1),
    }
}

/// The chats pinned to the top of their group before favorites existed,
/// in group order, then in their order inside the group.
pub fn from_pins(saved: &Saved) -> Vec<String> {
    saved
        .groups
        .iter()
        .flat_map(|group| group.chats.iter())
        .filter(|key| saved.pinned.contains(*key))
        .cloned()
        .collect()
}

/// The first start after favorites came: the pinned chats become
/// favorites after any there are, and leave `pinned`, which server chats
/// still use. True when the list changed.
pub fn migrate(saved: &mut Saved, list: &mut Vec<String>) -> bool {
    if saved.favorites_ready {
        return false;
    }
    saved.favorites_ready = true;
    let pins = from_pins(saved);
    saved.pinned.retain(|id| !pins.contains(id));
    let mut changed = false;
    for id in &pins {
        changed |= add(list, id);
    }
    changed
}

/// The window's copy of the order. A change made in the window is sent
/// to the host as the setting on the next frame (`frame`); until then the
/// setting does not overwrite it.
#[derive(Default)]
pub struct Favs {
    pub list: Vec<String>,
    pub changed: bool,
    pub quick: Sync,
}

impl Favs {
    pub fn set(&mut self, list: Vec<String>) {
        if list != self.list {
            self.list = list;
            self.changed = true;
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.list.iter().any(|known| known == id)
    }
}

/// The menu's "Add to favorites" or "Remove from favorites".
pub(super) fn choose(state: &mut DeckUi, id: &str, on: bool) {
    let mut list = state.favorites.list.clone();
    if on {
        add(&mut list, id);
    } else {
        remove(&mut list, id);
    }
    state.favorites.set(list);
}

/// `Alt+Up` / `Alt+Down` on a favorite. True when the chat is one, so the
/// keys do nothing else.
pub(super) fn step_picked(state: &mut DeckUi, id: &str, up: bool) -> bool {
    if !state.favorites.contains(id) {
        return false;
    }
    let mut list = state.favorites.list.clone();
    step(&mut list, id, up);
    state.favorites.set(list);
    true
}

/// A favorite dropped before the favorite `before` (None: at the end).
pub(super) fn drop_at(state: &mut DeckUi, id: &str, before: Option<&str>) {
    let mut list = state.favorites.list.clone();
    let Some(from) = list.iter().position(|known| known == id) else {
        return;
    };
    let moving = list.remove(from);
    let to = before
        .and_then(|other| list.iter().position(|known| known == other))
        .unwrap_or(list.len());
    list.insert(to, moving);
    state.favorites.set(list);
}

/// At the start of a window frame: sends the window's change to the host
/// (and into `settings`), else takes the setting, which an agent may have
/// changed. Then the first-start move from pins, and QuickJump's numbers.
pub(super) fn frame(state: &mut DeckUi, settings: &mut super::Settings, to_host: &HostChannel) {
    if state.written.is_some() && migrate(&mut state.saved, &mut state.favorites.list) {
        state.favorites.changed = true;
    }
    if std::mem::take(&mut state.favorites.changed) {
        settings.favorites = state.favorites.list.clone();
        to_host.send(HostRequest::SetSetting {
            plugin: ID.to_string(),
            key: KEY.to_string(),
            value: Value::String(text(&state.favorites.list)),
        });
    } else {
        state.favorites.list.clone_from(&settings.favorites);
    }
    sync_quick(state, &settings.favorites.clone());
}

/// Hands QuickJump the favorites when they changed, or when QuickJump came
/// on. While it is off nothing is sent.
pub(super) fn sync_quick(state: &mut DeckUi, list: &[String]) {
    let on = quick_pins::held().is_some();
    let chats = &state.chats;
    let kept = &state.saved.kept;
    let named = |id: &str| named(chats, kept, id);
    if let Some(ask) = state.favorites.quick.ask(list, on, named) {
        quick_pins::ask(ask);
    }
}

/// A chat's name and open window, for its pin: from the list, else the
/// name "Always keep" remembers, else "Claude chat".
fn named(
    chats: &[Chat],
    kept: &std::collections::BTreeMap<String, String>,
    id: &str,
) -> (String, Option<isize>) {
    match chats.iter().find(|chat| chat.id == id) {
        Some(chat) => (chat.title.clone(), chat.window.map(isize::from)),
        None => (
            kept.get(id)
                .cloned()
                .unwrap_or_else(|| "Claude chat".to_string()),
            None,
        ),
    }
}

/// What QuickJump was last told.
#[derive(Default)]
pub struct Sync {
    sent: Option<Vec<String>>,
    on: bool,
}

impl Sync {
    /// The ask QuickJump needs now: the favorites changed since the last
    /// one, or QuickJump just came on. `chat` names a chat and its window.
    pub fn ask(
        &mut self,
        list: &[String],
        quick_on: bool,
        chat: impl Fn(&str) -> (String, Option<isize>),
    ) -> Option<Ask> {
        let came_on = quick_on && !self.on;
        self.on = quick_on;
        if !quick_on || (!came_on && self.sent.as_deref() == Some(list)) {
            return None;
        }
        let dropped = self
            .sent
            .as_ref()
            .map(|old| {
                old.iter()
                    .filter(|id| !list.contains(id))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        self.sent = Some(list.to_vec());
        let chats = list
            .iter()
            .map(|id| {
                let (name, window) = chat(id);
                Favorite {
                    session: id.clone(),
                    name,
                    window,
                }
            })
            .collect();
        Some(Ask::Favorites { chats, dropped })
    }
}
