//! Which emoji each row shows: the chat's own, else its parent chat's, else
//! its group's. The user picks them; they are kept in the saved list.

use std::collections::HashMap;

use super::model::{Chat, Line};
use super::store::Saved;

/// What a chat row shows in the emoji's place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Slot {
    /// No chat in the list has an emoji: the row is drawn as before.
    #[default]
    Off,
    /// Other chats have one, this one not: an empty place keeps the names
    /// in line.
    Empty,
    /// The chat's own emoji.
    Own(String),
    /// From its parent chat or its group, shown faded.
    Inherited(String),
}

impl Slot {
    pub fn emoji(&self) -> Option<&str> {
        match self {
            Slot::Own(emoji) | Slot::Inherited(emoji) => Some(emoji),
            Slot::Off | Slot::Empty => None,
        }
    }

    pub fn faded(&self) -> bool {
        matches!(self, Slot::Inherited(_))
    }

    /// Whether the row keeps a place for an emoji.
    pub fn has_place(&self) -> bool {
        *self != Slot::Off
    }
}

/// The emoji a chat shows: its own; else, for a fork, the nearest parent
/// chat's own; else its group's. True when it is not its own.
pub fn shown_for(id: &str, chats: &[Chat], saved: &Saved) -> Option<(String, bool)> {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    shown(id, &by_id, saved)
}

fn shown(id: &str, by_id: &HashMap<&str, &Chat>, saved: &Saved) -> Option<(String, bool)> {
    if let Some(own) = saved.icons.get(id) {
        return Some((own.clone(), false));
    }
    // The family's key: its top chat, or the missing chat it came from.
    let mut key = id;
    for _ in 0..by_id.len() + 1 {
        let Some(parent) = by_id.get(key).and_then(|chat| chat.parent.as_deref()) else {
            break;
        };
        if parent == key {
            break;
        }
        if let Some(own) = saved.icons.get(parent) {
            return Some((own.clone(), true));
        }
        key = parent;
    }
    saved
        .groups
        .iter()
        .find(|group| group.chats.iter().any(|chat| chat == key))
        .and_then(|group| group.icon.clone())
        .map(|icon| (icon, true))
}

/// Fills in what each chat row shows in the emoji's place. With no emoji
/// in the whole list every row stays `Off`, so a list without icons looks
/// as before.
pub fn apply(lines: &mut [Line], chats: &[Chat], saved: &Saved) {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    let mut any = false;
    for line in lines.iter_mut() {
        if let Line::Chat(row) = line {
            row.icon = match shown(&row.chat.id, &by_id, saved) {
                Some((emoji, false)) => Slot::Own(emoji),
                Some((emoji, true)) => Slot::Inherited(emoji),
                None => Slot::Off,
            };
            any |= row.icon.emoji().is_some();
        }
    }
    if !any {
        return;
    }
    for line in lines.iter_mut() {
        if let Line::Chat(row) = line {
            if row.icon == Slot::Off {
                row.icon = Slot::Empty;
            }
        }
    }
}
