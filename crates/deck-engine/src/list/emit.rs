//! How one family becomes lines of the list: the chat at the top (or a
//! grey stand-in for its missing chat), its forks with their tree lines,
//! and the roll-up of a folded chat.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::favorites::Badge;
use super::model::{stand_in, Archived, Chat, ChatLine, Fold, Line, Mark};
use super::outside::Outside;
use super::tree::{Family, Tree};

pub fn is_cold(chat: &Chat) -> bool {
    matches!(chat.mark, Mark::Idle(age) if age.is_cold())
}

/// The most urgent of these chats; on a tie the first.
pub fn most_urgent<'a>(chats: impl Iterator<Item = &'a Chat>) -> Option<&'a Chat> {
    chats.min_by_key(|chat| chat.mark.rank())
}

/// The start of a folded chat's line when a fork is the most urgent.
pub fn fork_line(mark: Mark) -> &'static str {
    match mark {
        Mark::NeedsApproval => "A fork needs approval",
        Mark::AsksYou => "A fork asks you",
        Mark::DoneNotSeen => "A fork is done",
        Mark::Working => "A fork works",
        Mark::WaitsOnServer => "A fork waits on a server",
        Mark::ServerJob(_) => "A fork runs a server job",
        Mark::Background => "A fork runs jobs",
        Mark::Idle(_) => "A fork is idle",
        Mark::Stopped => "A fork was stopped",
        Mark::Failed => "A fork failed",
        Mark::Unknown => "A fork",
    }
}

/// A folded chat shows the most urgent of its family; when that is a fork,
/// its line says so: "A fork needs approval: Waits for your OK".
fn roll_up(shown: &mut Chat, urgent: &Chat) {
    if urgent.id == shown.id {
        return;
    }
    shown.mark = urgent.mark;
    shown.since = urgent.since;
    let fork = fork_line(urgent.mark);
    shown.text = Some(match &urgent.text {
        Some(text) => format!("{fork}: {text}"),
        None => fork.to_string(),
    });
    shown.full.clone_from(&urgent.full);
}

pub(super) struct Emit<'a> {
    pub tree: &'a Tree<'a>,
    /// Chats whose forks are folded.
    pub folded: &'a BTreeSet<String>,
    /// The favorites in their order.
    pub favorites: &'a [String],
    /// The badge of the family being drawn: its top chat shows it, and its
    /// forks keep an empty place. None outside the Favorites group.
    pub badge: Option<Badge>,
    pub kept: &'a BTreeMap<String, String>,
    /// The user's notes, by chat id. A stand-in has none.
    pub notes: &'a BTreeMap<String, String>,
    pub archived: &'a Archived,
    /// "Only open windows" is on: a chat without a window shows the
    /// "no window" sign.
    pub only_open: bool,
    /// The sub-sessions that are not in the list, the chats whose line of
    /// them is open, and whether every such line is.
    pub outside: &'a Outside<'a>,
    pub outside_open: &'a BTreeSet<String>,
    pub subs_open: bool,
    pub now: u64,
    pub lines: Vec<Line>,
    /// Chats already drawn, so a loop of forks cannot draw forever.
    pub drawn: HashSet<usize>,
}

impl Emit<'_> {
    pub fn family(&mut self, family: &Family) {
        if let Some(top) = family.top {
            self.chat(top, 0, Vec::new(), false);
            return;
        }
        let kids: Vec<usize> = family
            .members
            .iter()
            .copied()
            .filter(|at| self.tree.chats[*at].parent.as_deref() == Some(family.missing.as_str()))
            .collect();
        let folded = self.folded.contains(&family.missing);
        let mut stand_in = stand_in(
            self.archived,
            &family.missing,
            family.folder.clone(),
            family.created,
        );
        let fold = if folded {
            let members = family.members.iter().map(|at| &self.tree.chats[*at]);
            if let Some(urgent) = most_urgent(members) {
                roll_up(&mut stand_in, urgent);
            }
            Fold::Folded(family.members.len())
        } else {
            Fold::Open
        };
        self.lines.push(Line::Chat(Box::new(ChatLine {
            chat: stand_in,
            stand_in: true,
            favorite: self.favorites.contains(&family.missing),
            badge: self.badge,
            kept: false,
            hidden: false,
            adding: false,
            icon: Default::default(),
            inbox: None,
            no_window: false,
            note: None,
            depth: 0,
            rails: Vec::new(),
            last: false,
            fold,
        })));
        if !folded {
            self.kids(&kids, 1, Vec::new());
            self.outside_lines(&family.missing, 1, &[]);
        }
    }

    fn kids(&mut self, kids: &[usize], depth: usize, rails: Vec<bool>) {
        for (index, &kid) in kids.iter().enumerate() {
            let last = index + 1 == kids.len();
            self.chat(kid, depth, rails.clone(), last);
        }
    }

    fn chat(&mut self, at: usize, depth: usize, rails: Vec<bool>, last: bool) {
        if !self.drawn.insert(at) {
            return;
        }
        let tree = self.tree;
        let chat = &tree.chats[at];
        let kids: Vec<usize> = self
            .tree
            .kids(&chat.id)
            .iter()
            .copied()
            .filter(|kid| !self.drawn.contains(kid))
            .collect();
        let folded = self.folded.contains(chat.id.key());
        let mut shown = chat.clone();
        let fold = if kids.is_empty() {
            Fold::None
        } else if folded {
            let mut below = Vec::new();
            self.tree
                .below(&chat.id, &mut HashSet::from([at]), &mut below);
            let all = std::iter::once(chat).chain(below.iter().map(|b| &self.tree.chats[*b]));
            if let Some(urgent) = most_urgent(all) {
                roll_up(&mut shown, urgent);
            }
            Fold::Folded(below.len())
        } else {
            Fold::Open
        };
        self.lines.push(Line::Chat(Box::new(ChatLine {
            chat: shown,
            stand_in: false,
            favorite: depth == 0 && self.favorites.iter().any(|id| chat.id == *id),
            badge: match depth {
                0 => self.badge,
                _ => self.badge.map(|_| Badge::Empty),
            },
            kept: chat.terminal.is_none() && self.kept.contains_key(chat.id.key()),
            hidden: false,
            adding: false,
            icon: Default::default(),
            inbox: None,
            no_window: self.only_open
                && chat.window.is_none()
                && chat.terminal.is_none()
                && chat.away.is_none(),
            note: self.notes.get(chat.id.key()).cloned(),
            depth,
            rails: rails.clone(),
            last,
            fold,
        })));
        // Folded forks take the line of the other sub-sessions with them.
        if !kids.is_empty() && folded {
            return;
        }
        let mut deeper = rails;
        if depth > 0 {
            deeper.push(!last);
        }
        self.kids(&kids, depth + 1, deeper.clone());
        self.outside_lines(chat.id.key(), depth + 1, &deeper);
    }
}
