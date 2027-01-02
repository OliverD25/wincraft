//! The place of a chat in a group of the user's own. Only the user moves a
//! chat there: with the mouse (`drop`), with `Alt+Up` and `Alt+Down`, or
//! through an agent (`cli`). A chat that does not show now (hidden, closed
//! with "Only open windows", not found by the search) has a place among the
//! others too, and keeps it: the moved chat lands directly beside one the
//! user sees, and no other chat moves.

pub mod cli;

use super::edit::{self, group_of};
use super::favorites;
use super::model::Line;
use super::order::ALL_ID;
use super::own_order;
use super::store::Saved;
use super::subs;
use super::window::DeckUi;

/// Where a chat lands among the others of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    First,
    /// Directly before this chat.
    Before(String),
    /// Directly after this chat.
    After(String),
    End,
}

/// Puts a chat (and the forks under it) at a place in a group.
pub fn place(saved: &mut Saved, key: &str, group: &str, spot: &Spot) {
    let beside_itself = matches!(spot, Spot::Before(other) | Spot::After(other) if other == key);
    if beside_itself || !saved.groups.iter().any(|own| own.id == group) {
        return;
    }
    for own in &mut saved.groups {
        own.chats.retain(|chat| chat != key);
    }
    let Some(own) = saved.groups.iter_mut().find(|own| own.id == group) else {
        return;
    };
    let of = |other: &String| own.chats.iter().position(|chat| chat == other);
    let at = match spot {
        Spot::First => Some(0),
        Spot::Before(other) => of(other),
        Spot::After(other) => of(other).map(|at| at + 1),
        Spot::End => None,
    };
    own.chats
        .insert(at.unwrap_or(own.chats.len()), key.to_string());
}

/// Where a chat stands, to put it back there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// The group's id, or `ALL_ID`.
    pub group: String,
    /// Its place in the group, from 0; chats that do not show count too.
    pub at: usize,
    /// The chat after it.
    pub next: Option<String>,
}

impl Home {
    pub fn of(saved: &Saved, key: &str) -> Home {
        let group = group_of(saved, key).to_string();
        let own = saved.groups.iter().find(|own| own.id == group);
        let chats = own.map_or(&[][..], |own| &own.chats);
        let at = chats.iter().position(|chat| chat == key).unwrap_or(0);
        Home {
            next: chats.get(at + 1).cloned(),
            group,
            at,
        }
    }

    /// Puts the chat back: before the chat that followed it, else at its
    /// old number. False when the group is gone.
    pub fn restore(&self, saved: &mut Saved, key: &str) -> bool {
        edit::move_to(saved, key, ALL_ID);
        if self.group == ALL_ID {
            return true;
        }
        let Some(own) = saved.groups.iter_mut().find(|own| own.id == self.group) else {
            return false;
        };
        let next = self.next.as_ref();
        let next = next.and_then(|next| own.chats.iter().position(|chat| chat == next));
        let at = next.unwrap_or(self.at.min(own.chats.len()));
        own.chats.insert(at, key.to_string());
        true
    }
}

/// What `Alt+Up` and `Alt+Down` did with a chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stepped {
    Done,
    /// It stands in "All chats", where the newest message decides.
    Sorted,
}

/// Moves the chat, or the main chat of a sub-session, one visible place up or
/// down. It stops at the ends of its group.
pub(super) fn step(state: &mut DeckUi, lines: &[Line], id: &str, up: bool) -> Stepped {
    let key = subs::main_of(state, id).unwrap_or(id).to_string();
    if favorites::step_picked(state, &key, up) {
        return Stepped::Done;
    }
    let group = group_of(&state.saved, &key).to_string();
    if group == ALL_ID {
        return Stepped::Sorted;
    }
    let shown = shown_in(lines, &group);
    let Some(at) = shown.iter().position(|chat| *chat == key) else {
        return Stepped::Done;
    };
    let other = if up { at.checked_sub(1) } else { Some(at + 1) };
    let Some(other) = other.and_then(|at| shown.get(at)) else {
        return Stepped::Done;
    };
    let spot = match up {
        true => Spot::Before(other.to_string()),
        false => Spot::After(other.to_string()),
    };
    if own_order::settle(state) {
        place(&mut state.saved, &key, &group, &spot);
    }
    Stepped::Done
}

/// The chats of a group that have a row now, top to bottom, without their
/// sub-sessions.
fn shown_in<'a>(lines: &'a [Line], group: &str) -> Vec<&'a str> {
    let mut inside = false;
    let mut shown = Vec::new();
    for line in lines {
        match line {
            Line::Group(head) => inside = head.key == group,
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => inside = false,
            Line::Chat(row) if inside && row.depth == 0 => shown.push(row.chat.id.key()),
            _ => {}
        }
    }
    shown
}
