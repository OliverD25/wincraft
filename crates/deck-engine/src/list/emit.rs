//! How one family becomes lines of the list: the chat at the top (or a
//! grey stand-in for its missing chat), a thin line for each of its
//! sub-sessions, and the line of those the user hid (`subs`).

use std::collections::HashSet;

use super::favorites::Badge;
use super::folded::Inside;
use super::model::{stand_in, Archived, Chat, ChatLine, Line, Mark};
use super::store::Saved;
use super::subs::{self, Blocks, Looks};
use super::tree::{Family, Tree};

pub fn is_cold(chat: &Chat) -> bool {
    matches!(chat.mark, Mark::Idle(age) if age.is_cold())
}

/// The most urgent of these chats; on a tie the first.
pub fn most_urgent<'a>(chats: impl Iterator<Item = &'a Chat>) -> Option<&'a Chat> {
    chats.min_by_key(|chat| chat.mark.rank())
}

pub(super) struct Emit<'a> {
    pub tree: &'a Tree<'a>,
    /// The favorites in their order.
    pub favorites: &'a [String],
    /// The badge of the family being drawn: its top chat shows it, and its
    /// sub-sessions keep an empty place. None outside the Favorites group.
    pub badge: Option<Badge>,
    pub saved: &'a Saved,
    pub archived: &'a Archived,
    /// "Only open windows" is on: a chat without a window shows the
    /// "no window" sign.
    pub only_open: bool,
    pub stays: &'a HashSet<String>,
    pub blocks: &'a Blocks,
    /// Hidden sub-sessions have their line too.
    pub subs_open: bool,
    pub lines: Vec<Line>,
}

impl Emit<'_> {
    pub fn family(&mut self, family: &Family) {
        let (main, line) = match family.top {
            Some(top) => {
                let chat = &self.tree.chats[top];
                (chat.id.key(), self.chat(chat))
            }
            None => {
                let missing = &family.missing;
                let (folder, created) = (family.folder.clone(), family.created);
                let chat = stand_in(self.archived, missing, folder, created);
                let line = ChatLine {
                    stand_in: true,
                    ..ChatLine::of(chat)
                };
                (missing.as_str(), line)
            }
        };
        let block = self.blocks.get(main);
        let subs = block.iter().flat_map(|block| &block.rows);
        let subs = subs.filter_map(|id| self.tree.by_id.get(id.as_str()));
        let subs = subs.map(|at| &self.tree.chats[*at]);
        let (hidden, shown): (Vec<&Chat>, Vec<&Chat>) =
            subs.partition(|chat| !self.subs_open && subs::is_hidden(self.saved, chat));
        let row = ChatLine {
            favorite: self.favorites.iter().any(|id| id == main),
            badge: self.badge,
            subs: Looks {
                count: block.map_or(0, |block| block.rows.len()),
                hidden: hidden.len(),
                inside: Inside::of(hidden.iter().chain(&shown).copied()),
                ..Looks::default()
            },
            ..line
        };
        let last = subs::hidden_line(&row);
        self.lines.push(Line::Chat(Box::new(row)));
        let Some(block) = block else {
            return;
        };
        for chat in shown {
            let line = ChatLine {
                depth: 1,
                badge: self.badge.map(|_| Badge::Empty),
                no_window: false,
                subs: Looks {
                    short: Some(subs::short_name(&block.name, &chat.title)),
                    ..Looks::default()
                },
                ..self.chat(chat)
            };
            self.lines.push(Line::Chat(Box::new(line)));
        }
        self.lines.extend(last);
    }

    fn chat(&self, chat: &Chat) -> ChatLine {
        let id = chat.id.key();
        ChatLine {
            kept: chat.terminal.is_none() && self.saved.kept.contains_key(id),
            no_window: self.only_open
                && !self.stays.contains(id)
                && chat.window.is_none()
                && chat.terminal.is_none()
                && chat.away.is_none(),
            note: self.saved.notes.get(id).cloned(),
            ..ChatLine::of(chat.clone())
        }
    }
}
