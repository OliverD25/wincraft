//! The changes the user makes to the arrangement: move a chat or a group,
//! hide, fold, rename, colour, a new group, and ungroup. Each one only
//! changes Fleet's own list. None of them loses a chat: one that leaves its
//! group stands in "All chats".

use super::arrange::next_id;
use super::order::ALL_ID;
use super::store::{Colour, Group, Saved};

/// The name a new group starts with; it opens for renaming at once.
pub const NEW_GROUP_NAME: &str = "New group";

/// Where a moved group lands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupSpot {
    Before(String),
    End,
}

/// The id of the group a chat is in; `ALL_ID` for one that is in none.
pub fn group_of<'a>(saved: &'a Saved, key: &str) -> &'a str {
    let mut groups = saved.groups.iter();
    let own = groups.find(|group| group.chats.iter().any(|chat| chat == key));
    own.map_or(ALL_ID, |group| group.id.as_str())
}

fn group_at(saved: &Saved, id: &str) -> Option<usize> {
    saved.groups.iter().position(|group| group.id == id)
}

/// Moves a chat (and the forks under it) into a group, or with `ALL_ID` out
/// of the one it is in. A favorite moves too: that is where it goes back
/// when it is removed.
pub fn move_to(saved: &mut Saved, key: &str, group: &str) {
    let to = group_at(saved, group);
    if to.is_none() && group != ALL_ID {
        return;
    }
    for group in &mut saved.groups {
        group.chats.retain(|chat| chat != key);
    }
    if let Some(to) = to {
        saved.groups[to].chats.push(key.to_string());
    }
}

/// Hides a chat (and everything below it) from the list, or shows it again.
pub fn hide(saved: &mut Saved, id: &str, on: bool) {
    if on {
        saved.hidden.insert(id.to_string());
    } else {
        saved.hidden.remove(id);
    }
}

pub fn fold_chat(saved: &mut Saved, id: &str) {
    if !saved.folded_chats.remove(id) {
        saved.folded_chats.insert(id.to_string());
    }
}

pub fn fold_group(saved: &mut Saved, id: &str) {
    if id == super::favorites::GROUP_ID {
        saved.favorites_folded = !saved.favorites_folded;
    }
    if id == ALL_ID {
        saved.all_folded = !saved.all_folded;
    }
    if let Some(g) = group_at(saved, id) {
        saved.groups[g].folded = !saved.groups[g].folded;
    }
}

pub fn fold_all(saved: &mut Saved, folded: bool) {
    saved.favorites_folded = folded;
    saved.all_folded = folded;
    for group in &mut saved.groups {
        group.folded = folded;
    }
}

/// A new name; an empty one changes nothing.
pub fn rename(saved: &mut Saved, id: &str, name: &str) {
    let name = name.trim();
    let Some(g) = group_at(saved, id) else {
        return;
    };
    if name.is_empty() || saved.groups[g].name == name {
        return;
    }
    saved.groups[g].name = name.to_string();
    saved.groups[g].keep = true;
}

pub fn colour(saved: &mut Saved, id: &str, colour: Option<Colour>) {
    if let Some(g) = group_at(saved, id) {
        saved.groups[g].colour = colour;
        saved.groups[g].keep = true;
    }
}

/// Makes an empty group below `after` (at the end without one) and moves
/// the chat `with` into it. Returns the new group's id.
pub fn new_group(saved: &mut Saved, after: Option<&str>, with: Option<&str>) -> String {
    let id = next_id(saved);
    let at = after
        .and_then(|after| group_at(saved, after))
        .map_or(saved.groups.len(), |g| g + 1);
    saved.groups.insert(
        at,
        Group {
            id: id.clone(),
            name: NEW_GROUP_NAME.to_string(),
            keep: true,
            ..Group::default()
        },
    );
    if let Some(key) = with {
        move_to(saved, key, &id);
    }
    id
}

/// Moves a group to a spot among the groups.
pub fn place_group(saved: &mut Saved, id: &str, spot: &GroupSpot) {
    if matches!(spot, GroupSpot::Before(other) if other == id) {
        return;
    }
    let Some(from) = group_at(saved, id) else {
        return;
    };
    let group = saved.groups.remove(from);
    let at = match spot {
        GroupSpot::Before(other) => group_at(saved, other).unwrap_or(from),
        GroupSpot::End => saved.groups.len(),
    };
    saved.groups.insert(at.min(saved.groups.len()), group);
}

/// Moves a group one place up or down.
pub fn step_group(saved: &mut Saved, id: &str, up: bool) {
    let Some(at) = group_at(saved, id) else {
        return;
    };
    let other = if up { at.checked_sub(1) } else { Some(at + 1) };
    if let Some(other) = other.filter(|o| *o < saved.groups.len()) {
        saved.groups.swap(at, other);
    }
}

/// Removes a group. Its chats stand in "All chats" then.
pub fn ungroup(saved: &mut Saved, id: &str) {
    saved.groups.retain(|group| group.id != id);
}
