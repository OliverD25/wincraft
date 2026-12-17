//! The Favorites group's lines, at the top of the list: its header, then
//! each favorite in order with its forks. A favorite is taken out of the
//! families before the project groups are drawn, so it shows only here.

use std::collections::HashMap;

use super::super::emit::{most_urgent, Emit};
use super::super::model::{stand_in, Chat, ChatLine, Fold, GroupLine, Line, Mark};
use super::super::store::Saved;
use super::super::tree::Family;
use super::{badge_of, GROUP_ID, GROUP_NAME};

/// Adds the group to `emit` and takes its families out of `by_key`.
/// A hidden favorite stays under the hidden line. A favorite the Claude
/// app no longer has shows as a grey stand-in, so it can be removed;
/// before the first read (`chats` empty) none does.
pub(in crate::plugins::claude_deck) fn group(
    emit: &mut Emit,
    by_key: &mut HashMap<String, Family>,
    shown: &[Chat],
    chats: &[Chat],
    saved: &Saved,
) {
    let favorites = emit.favorites;
    let mut rows: Vec<(usize, Option<Family>, &str)> = Vec::new();
    for (at, id) in favorites.iter().enumerate() {
        if saved.hidden.contains(id) {
            continue;
        }
        match by_key.remove(id) {
            Some(family) => rows.push((at, Some(family), id)),
            None if gone(chats, id) => rows.push((at, None, id)),
            None => {}
        }
    }
    if rows.is_empty() {
        return;
    }
    let members: Vec<&Chat> = rows
        .iter()
        .filter_map(|(_, family, _)| family.as_ref())
        .flat_map(|family| family.members.iter().map(|at| &shown[*at]))
        .collect();
    let lost = rows
        .iter()
        .filter(|(_, family, _)| family.is_none())
        .count();
    let urgent = most_urgent(members.iter().copied());
    emit.lines.push(Line::Group(GroupLine {
        key: GROUP_ID.to_string(),
        name: GROUP_NAME.to_string(),
        colour: None,
        chats: members.len() + lost,
        folded: saved.favorites_folded,
        icon: None,
        roll: urgent.map_or(Mark::Unknown, |chat| chat.mark),
        roll_since: urgent.and_then(|chat| chat.since),
    }));
    if saved.favorites_folded {
        return;
    }
    for (at, family, id) in rows {
        emit.badge = Some(badge_of(at));
        match family {
            Some(family) => emit.family(&family),
            None => {
                let line = lost_line(emit, id);
                emit.lines.push(line);
            }
        }
        emit.badge = None;
    }
}

/// Neither the chat nor a fork of it is listed now.
fn gone(chats: &[Chat], id: &str) -> bool {
    !chats.is_empty()
        && !chats
            .iter()
            .any(|chat| chat.id == id || chat.parent.as_deref() == Some(id))
}

fn lost_line(emit: &Emit, id: &str) -> Line {
    Line::Chat(Box::new(ChatLine {
        chat: stand_in(emit.archived, id, None, 0),
        stand_in: true,
        depth: 0,
        rails: Vec::new(),
        last: false,
        fold: Fold::None,
        favorite: true,
        badge: emit.badge,
        kept: false,
        hidden: false,
        adding: false,
        icon: Default::default(),
        no_window: false,
        note: None,
    }))
}
