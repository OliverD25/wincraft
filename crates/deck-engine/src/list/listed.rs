//! Which chats the list shows with "Only open windows" on: a chat with its
//! own window or terminal, a chat marked "Always keep", and a chat that asks you or
//! needs approval (until it is answered). The other chats wait under the
//! "Add a chat…" line at the end, where a click keeps one, so it moves up
//! into its group. A sub-session is shown too while something goes on in it
//! (`subs::automatic`). The header's counts follow the same rule.

use std::collections::HashSet;

use super::arrange::hidden_chats;
use super::model::{Chat, ChatLine, Line, Mark, View};
use super::outside::{is_sub, newest};
use super::store::Saved;
use super::subs::{self, automatic, Choice};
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
/// "Show in the list" on a sub-session, and did not hide it after that.
pub fn is_wanted(saved: &Saved, id: &str) -> bool {
    subs::choice(saved, id) == Choice::Show
}

/// Whether the chat is in Fleet; `kept` says the user wants it there always.
pub fn listed(chat: &Chat, only_open: bool, kept: bool) -> bool {
    !only_open
        || chat.window.is_some()
        || (chat.terminal.is_some() && !chat.only_a_window())
        || kept
        || chat.mark.asks_user()
        || (is_sub(chat) && automatic(chat.mark, chat.news))
}

/// How many listed chats have each counted mark, in the header's order;
/// marks with no chat are left out.
pub fn counts(chats: &[Chat], only_open: bool, saved: &Saved) -> Vec<(Mark, usize)> {
    Mark::COUNTED
        .iter()
        .map(|mark| {
            let count = chats
                .iter()
                .filter(|chat| listed(chat, only_open, is_wanted(saved, chat.id.key())))
                .filter(|chat| chat.mark == *mark)
                .count();
            (*mark, count)
        })
        .filter(|(_, count)| *count > 0)
        .collect()
}

/// How the chats that are not hidden hang together in this view.
pub(super) fn tree<'a>(shown: &'a [Chat], view: &View, saved: &Saved) -> Tree<'a> {
    Tree::new(shown, |chat| {
        let favorite = view.favorites.iter().any(|id| chat.id == *id);
        let kept = favorite || is_wanted(saved, chat.id.key());
        listed(chat, view.only_open, kept)
    })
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

/// The ids of the chats that are in Fleet: a chat has a row in the list,
/// folded away or not, and a sub-session has one while `subs::wants_line`.
pub fn in_list(chats: &[Chat], view: &View) -> HashSet<String> {
    let shown = not_hidden(chats, view);
    let tree = tree(&shown, view, &view.saved);
    let kept = shown.iter().zip(&tree.kept);
    kept.filter(|(_, kept)| **kept)
        .map(|(chat, _)| chat.id.to_string())
        .collect()
}

/// The chats of `tree` that are not shown, newest activity first. Forks in
/// a terminal are left out: they cannot be kept.
pub(super) fn not_shown<'a>(tree: &Tree<'a>) -> Vec<&'a Chat> {
    let mut chats: Vec<&Chat> = tree
        .chats
        .iter()
        .enumerate()
        .filter(|(at, chat)| !tree.kept[*at] && chat.terminal.is_none())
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
