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
use super::window::{DeckUi, Pick};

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
    /// The group's other chats as they stood, top to bottom.
    pub others: Vec<String>,
}

impl Home {
    pub fn of(saved: &Saved, key: &str) -> Home {
        let group = group_of(saved, key).to_string();
        let own = saved.groups.iter().find(|own| own.id == group);
        let chats = own.map_or(&[][..], |own| &own.chats);
        let at = chats.iter().position(|chat| chat == key).unwrap_or(0);
        let others = chats.iter().filter(|chat| *chat != key);
        Home {
            others: others.cloned().collect(),
            group,
            at,
        }
    }

    /// Puts the chat back between the others that still stand as before, and
    /// there as near its old number as it can. False when the group is gone.
    pub fn restore(&self, saved: &mut Saved, key: &str) -> bool {
        edit::move_to(saved, key, ALL_ID);
        if self.group == ALL_ID {
            return true;
        }
        let Some(own) = saved.groups.iter_mut().find(|own| own.id == self.group) else {
            return false;
        };
        let was = |chat: &String| self.others.iter().position(|other| other == chat);
        let was: Vec<Option<usize>> = own.chats.iter().map(was).collect();
        let stays = in_old_order(&was);
        let above = stays.iter().rev().find(|(_, was)| *was < self.at);
        let below = stays.iter().find(|(_, was)| *was >= self.at);
        let first = above.map_or(0, |(now, _)| now + 1);
        let last = below.map_or(was.len(), |(now, _)| *now);
        own.chats
            .insert(self.at.clamp(first, last), key.to_string());
        true
    }
}

/// The most chats that still stand in their old order, each with its place
/// now and its old one. Given is the old place of each chat there is now; the
/// chats left out are the ones that moved, or are new.
fn in_old_order(was: &[Option<usize>]) -> Vec<(usize, usize)> {
    let mut longest: Vec<Vec<(usize, usize)>> = Vec::with_capacity(was.len());
    for (now, was) in was.iter().enumerate() {
        let Some(was) = *was else {
            continue;
        };
        let before = longest
            .iter()
            .filter(|run| run.last().is_some_and(|(_, last)| *last < was));
        let mut run = before
            .max_by_key(|run| run.len())
            .cloned()
            .unwrap_or_default();
        run.push((now, was));
        longest.push(run);
    }
    longest.into_iter().max_by_key(Vec::len).unwrap_or_default()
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

/// The same from the box of the search: only for a chat that is picked and is
/// one of the results in its own group. What was picked before the search
/// stays where it is.
pub(super) fn step_found(state: &mut DeckUi, lines: &[Line], up: bool) {
    let Some(pick) = state.selected.clone() else {
        return;
    };
    let Pick::Chat(id) = &pick else {
        return;
    };
    let found = |line: &Line| matches!(line, Line::Chat(row) if row.chat.id == *id && !row.hidden);
    if state.servers.target(&pick).is_some() || !lines.iter().any(found) {
        return;
    }
    let key = subs::main_of(state, id).unwrap_or(id).to_string();
    if state.favorites.contains(&key) || group_of(&state.saved, &key) == ALL_ID {
        return;
    }
    step(state, lines, id, up);
    state.scroll_to_selected = true;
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
