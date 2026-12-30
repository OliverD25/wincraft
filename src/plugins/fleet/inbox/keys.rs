//! The keyboard on the Inbox. Up and Down go over the parts, the rows and the
//! replies under an unfolded row; Home and End to the first and the last. On
//! a part Right unfolds, Left folds, Enter and Space do both. On a row Right
//! shows its new replies, Left folds them away, Space does both, and Delete
//! takes it out of the last part. Right on a row that shows them, or has none,
//! goes to its sub-sessions at the right. On a reply Space or Right opens it in
//! place, Right again shows every reply, Left closes it and then goes to its
//! row.
//!
//! These keys are taken before the list's own (`fleet::keys`), which do the
//! rest: Enter, Ctrl+Enter, the digits, K, N, T and the menu.

use egui::{Event, Key, Ui};

use super::super::handled;
use super::super::keys::step;
use super::super::subs;
use super::super::window::{DeckUi, Pick};
use super::{At, Part};

const OWN: [Key; 9] = [
    Key::ArrowUp,
    Key::ArrowDown,
    Key::ArrowLeft,
    Key::ArrowRight,
    Key::Home,
    Key::End,
    Key::Space,
    Key::Enter,
    Key::Delete,
];

/// The line the keyboard is on.
fn current(state: &DeckUi) -> Option<At> {
    let inbox = &state.inbox;
    let at = match (inbox.inner(state.selected.as_ref()), &state.selected) {
        (Some(at), _) => at.clone(),
        (None, Some(Pick::Chat(id))) => At::Chat(id.clone()),
        _ => return None,
    };
    inbox.picks.contains(&at).then_some(at)
}

/// Does the tab's own keys of this frame and takes them out of it.
pub fn keys(ui: &Ui, state: &mut DeckUi, now: u64) {
    if state.first_wait && !(state.chats.is_empty() && state.inbox.picks.is_empty()) {
        state.first_wait = false;
        if let Some(first) = first_chat(state) {
            super::go(state, first);
        }
    }
    let answers = state.answer_focus.is_some();
    let pressed: Vec<Key> = ui.input(|i| {
        let keys = i.events.iter().filter_map(|event| match event {
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } if modifiers.is_none() && OWN.contains(key) => {
                // A control of an answer card has its own Enter and Space.
                let own = answers && matches!(key, Key::Enter | Key::Space);
                (!own).then_some(*key)
            }
            _ => None,
        });
        keys.collect()
    });
    for key in pressed {
        if done(state, key, now) {
            ui.input_mut(|i| {
                i.events.retain(|event| {
                    !matches!(event, Event::Key { key: of, pressed: true, modifiers, .. }
                        if *of == key && modifiers.is_none())
                });
            });
        }
    }
}

fn first_chat(state: &DeckUi) -> Option<At> {
    let is_chat = |at: &&At| matches!(at, At::Chat(_));
    state.inbox.picks.iter().find(is_chat).cloned()
}

/// Whether the key was for this tab.
fn done(state: &mut DeckUi, key: Key, now: u64) -> bool {
    let at = current(state);
    let picks = &state.inbox.picks;
    let next = match key {
        // The first Down is for the first chat, not for the line over it.
        Key::ArrowDown if at.is_none() => first_chat(state).or_else(|| picks.first().cloned()),
        Key::ArrowUp | Key::ArrowDown => step(picks, at.as_ref(), key == Key::ArrowUp),
        Key::Home => picks.first().cloned(),
        Key::End => picks.last().cloned(),
        _ => {
            return match at {
                Some(At::Part(part)) => on_part(state, part, key),
                Some(At::Chat(id)) => on_row(state, &id, key, now),
                Some(At::Reply { chat, key: reply }) => on_reply(state, chat, &reply, key, now),
                None => false,
            }
        }
    };
    if let Some(next) = next {
        super::go(state, next);
        state.keyboard = true;
    }
    true
}

fn on_part(state: &mut DeckUi, part: Part, key: Key) -> bool {
    let folded = super::is_folded(state, part);
    let turns = match key {
        Key::ArrowLeft => !folded,
        Key::ArrowRight => folded,
        Key::Enter | Key::Space => true,
        _ => return false,
    };
    if turns {
        super::turn(state, part);
    }
    true
}

fn on_row(state: &mut DeckUi, id: &str, key: Key, now: u64) -> bool {
    let is_open = state.inbox.open.contains_key(id);
    if key == Key::Delete {
        let older = state.inbox.shown.older.clone();
        if !older.iter().any(|of| of == id) {
            return false;
        }
        let next = handled::neighbour(&older, &id.to_string());
        super::remove(state, id);
        match next {
            Some(next) => super::go(state, At::Chat(next)),
            None => state.selected = None,
        }
        state.keyboard = true;
        return true;
    }
    if !state.inbox.replies.has(id) {
        return false;
    }
    match key {
        Key::Space => super::unfold(state, id, now),
        // The list's own Right goes to the sub-sessions. With none there is
        // more to show here.
        Key::ArrowRight if is_open && subs::has_any(state, id) => return false,
        Key::ArrowRight if is_open => super::show_all(state, id),
        Key::ArrowRight => super::unfold(state, id, now),
        Key::ArrowLeft if is_open => super::unfold(state, id, now),
        _ => return false,
    }
    true
}

fn on_reply(state: &mut DeckUi, chat: String, reply: &str, key: Key, now: u64) -> bool {
    let is_open = state.news.open.as_deref() == Some(reply);
    match key {
        Key::Space => state.news.toggle(reply, now),
        Key::ArrowRight if !is_open => state.news.toggle(reply, now),
        Key::ArrowRight => super::show_all(state, &chat),
        Key::ArrowLeft if is_open => state.news.open = None,
        Key::ArrowLeft => super::go(state, At::Chat(chat)),
        _ => return false,
    }
    true
}

/// Whether the keyboard is on a part: then the keys of a row are for no row.
pub fn on_a_part(state: &DeckUi) -> bool {
    matches!(current(state), Some(At::Part(_)))
}
