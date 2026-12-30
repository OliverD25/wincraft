//! How one family becomes lines of the list: the chat at the top (or a
//! grey stand-in for its missing chat), and a thin line for each of its
//! sub-sessions that is listed now (`subs`).

use std::collections::BTreeSet;

use super::favorites::Badge;
use super::model::{stand_in, Archived, Chat, ChatLine, Line, Mark};
use super::store::Saved;
use super::subs::{self, Blocks, Choice, Looks};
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
    pub blocks: &'a Blocks,
    /// Every sub-session has its line, and those whose line stays for now.
    pub subs_open: bool,
    pub held: &'a BTreeSet<String>,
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
        self.lines.push(Line::Chat(Box::new(ChatLine {
            favorite: self.favorites.iter().any(|id| id == main),
            badge: self.badge,
            subs: Looks {
                count: block.map_or(0, |block| block.rows.len()),
                ..Looks::default()
            },
            ..line
        })));
        let Some(block) = block else {
            return;
        };
        let more = block.more.iter().filter(|_| self.subs_open);
        for id in block.rows.iter().chain(more) {
            let chat = self.tree.by_id.get(id.as_str());
            let Some(chat) = chat.map(|at| &self.tree.chats[*at]) else {
                continue;
            };
            if !self.has_line(chat) {
                continue;
            }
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
    }

    fn has_line(&self, sub: &Chat) -> bool {
        let id = sub.id.key();
        let held = self.held.contains(id) && subs::choice(self.saved, id) != Choice::Hide;
        self.subs_open || held || subs::wants_line(sub, self.saved)
    }

    fn chat(&self, chat: &Chat) -> ChatLine {
        let id = chat.id.key();
        ChatLine {
            kept: chat.terminal.is_none() && self.saved.kept.contains_key(id),
            no_window: self.only_open
                && chat.window.is_none()
                && chat.terminal.is_none()
                && chat.away.is_none(),
            note: self.saved.notes.get(id).cloned(),
            ..ChatLine::of(chat.clone())
        }
    }
}
