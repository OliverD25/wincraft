//! Which chats the list shows with "Only open windows" on: a chat with its
//! own window or terminal, a chat marked "Always keep", and a chat that asks you or
//! needs approval (until it is answered). The other chats wait under the
//! "Add a chat…" line at the end, where a click keeps one, so it moves up
//! into its group. A sub-session with a window, or one in which something
//! goes on (`subs::automatic`), brings its main chat in. A main chat in the
//! list has all its sub-sessions there, unless the user hid one: Fleet hides
//! none by itself (`tree`). The header's counts follow the same rule.

use std::collections::HashSet;

use super::arrange::hidden_chats;
use super::model::{Chat, ChatLine, Line, Mark, View};
use super::outside::{is_sub, newest};
use super::store::Saved;
use super::subs::{self, automatic};
use super::tree::Tree;

/// The line at the end of the list over the chats "Only open windows"
/// does not show: "Add a chat… (3 not shown)".
pub fn add_label(chats: usize) -> String {
    format!("Add a chat\u{2026} ({chats} not shown)")
}

/// The "Add a chat…" line: how many chats are not shown, and whether they
/// are listed under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddLine {
    pub chats: usize,
    pub open: bool,
}

impl AddLine {
    pub fn label(&self) -> String {
        add_label(self.chats)
    }
}

/// Whether the user wants the chat in the list always: "Always keep", or
/// "Show in the list" on a sub-session whose main chat had no row. Hiding the
/// sub-session takes only its own line away, so its main chat stays.
pub fn is_wanted(saved: &Saved, id: &str) -> bool {
    saved.shown_subs.contains(id) || saved.kept.contains_key(id)
}

/// Whether the chat has a reason of its own to be in Fleet; `kept` says the
/// user wants it there always, or its window is gone for a moment only
/// (`View::stays`).
pub fn listed(chat: &Chat, only_open: bool, kept: bool) -> bool {
    !only_open
        || chat.window.is_some()
        || (chat.terminal.is_some() && !chat.only_a_window())
        || kept
        || chat.mark.asks_user()
        || (is_sub(chat) && automatic(chat.mark, chat.news))
}

/// How many of the chats in Fleet (`listed`) have each counted mark, in the header's order;
/// marks with no chat are left out.
pub fn counts(chats: &[Chat], listed: &HashSet<String>) -> Vec<(Mark, usize)> {
    Mark::COUNTED
        .iter()
        .map(|mark| {
            let count = chats
                .iter()
                .filter(|chat| listed.contains(chat.id.key()))
                .filter(|chat| chat.mark == *mark)
                .count();
            (*mark, count)
        })
        .filter(|(_, count)| *count > 0)
        .collect()
}

/// How the chats that are not hidden hang together in this view.
pub(super) fn tree<'a>(shown: &'a [Chat], view: &View, saved: &Saved) -> Tree<'a> {
    let listed = |chat: &Chat| {
        let favorite = view.favorites.iter().any(|id| chat.id == *id);
        let stays =
            favorite || is_wanted(saved, chat.id.key()) || view.stays.contains(chat.id.key());
        listed(chat, view.only_open, stays)
    };
    let hidden = |chat: &Chat| subs::is_hidden(saved, chat);
    Tree::new(shown, &view.attic, listed, hidden)
}

/// The chats that are not hidden by the user.
pub(super) fn not_hidden(chats: &[Chat], view: &View) -> Vec<Chat> {
    let hidden = hidden_chats(chats, &view.saved.hidden);
    let chats = chats.iter().enumerate();
    chats
        .filter(|(at, _)| !hidden.contains(at))
        .map(|(_, chat)| chat.clone())
        .collect()
}

/// The ids of the chats that are in Fleet: each has a row in the list, folded
/// away or not. A hidden sub-session is among them while it has a reason of
/// its own, so its question is counted.
pub fn in_list(chats: &[Chat], view: &View) -> HashSet<String> {
    let shown = not_hidden(chats, view);
    let tree = tree(&shown, view, &view.saved);
    ids_of(&tree)
}

pub(super) fn ids_of(tree: &Tree) -> HashSet<String> {
    let kept = tree.chats.iter().zip(&tree.kept);
    kept.filter(|(_, kept)| **kept)
        .map(|(chat, _)| chat.id.to_string())
        .collect()
}

/// The sub-sessions whose main chat has a row, so that each of them has its
/// line there, or is among those "hidden by you".
pub fn under_a_row(chats: &[Chat], view: &View) -> HashSet<String> {
    let shown = not_hidden(chats, view);
    let tree = tree(&shown, view, &view.saved);
    let under = shown.iter().zip(&tree.under_a_row);
    under
        .filter(|(_, under)| **under)
        .map(|(chat, _)| chat.id.to_string())
        .collect()
}

/// The chats of `tree` that are not shown, newest activity first. Forks in
/// a terminal are left out: they cannot be kept. So is a hidden sub-session
/// of a chat with a row: the line under that chat brings it back.
pub(super) fn not_shown<'a>(tree: &Tree<'a>) -> Vec<&'a Chat> {
    let mut chats: Vec<&Chat> = tree
        .chats
        .iter()
        .enumerate()
        .filter(|(at, _)| !tree.kept[*at] && !tree.under_a_row[*at])
        .filter(|(_, chat)| chat.terminal.is_none())
        .map(|(_, chat)| chat)
        .collect();
    chats.sort_by(|a, b| newest(b).cmp(&newest(a)).then_with(|| a.id.cmp(&b.id)));
    chats
}

/// The "Add a chat…" line and, while it is open, one dimmed row for each
/// chat that is not shown. Nothing when every chat is shown.
pub(super) fn add_lines(lines: &mut Vec<Line>, tree: &Tree, open: bool) {
    let chats = not_shown(tree);
    if chats.is_empty() {
        return;
    }
    lines.push(Line::Add(AddLine {
        chats: chats.len(),
        open,
    }));
    if !open {
        return;
    }
    for chat in chats {
        lines.push(Line::Chat(Box::new(ChatLine {
            adding: true,
            ..ChatLine::of(chat.clone())
        })));
    }
}
