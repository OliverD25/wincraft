//! What the deck lists, worked out without any drawing: each chat's
//! status mark, the user's groups, the fork tree inside a group,
//! the roll-up of a folded chat or group and the line of hidden chats. The
//! favorites and the groups keep the user's own order; in a group and in
//! "All chats" the newest message is on top (`order`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::arrange::{arrange, family_key, hidden_chats, hidden_roots};
use super::emit::{most_urgent, Emit};
use super::order::{self, Times, ALL_ID, ALL_NAME};
use super::outside::{Attic, ForgottenLine, Outside, OutsideLine, SubLine};
use super::store::{Colour, Saved};
use super::tree::{families, Family};

pub use super::chat::{stand_in, stand_in_title, Archived, Away, Chat, Fill};
pub use super::mark::Mark;

pub const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// What a group of this folder is called: its last part.
pub fn group_name(folder: &str) -> String {
    folder
        .rsplit('\\')
        .find(|part| !part.is_empty())
        .unwrap_or(folder)
        .to_string()
}

/// The words in the place of the project of a chat with no known folder.
pub const NO_PROJECT: &str = "No project";

/// Which parts of the list the user folded or switched, and the user's
/// arrangement of it.
#[derive(Clone, Debug, Default)]
pub struct View {
    pub only_open: bool,
    /// The hidden chats are listed under their line.
    pub hidden_open: bool,
    /// The chats "Only open windows" does not show are listed under the
    /// "Add a chat…" line.
    pub add_open: bool,
    /// Every line of sub-sessions that are not in the list is open
    /// (`outside`), for the search.
    pub subs_open: bool,
    /// The archived chats that came from another chat.
    pub attic: Arc<Attic>,
    pub saved: Saved,
    /// The times the order goes by; None works them out from the chats.
    /// The app gives those of a moment ago while no row may move.
    pub times: Option<Arc<Times>>,
    /// The favorite chats in their order (`favorites`).
    pub favorites: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fold {
    /// No forks.
    None,
    Open,
    /// Folded, with how many forks it hides.
    Folded(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Group(GroupLine),
    /// Boxed: a chat line holds the chat and its words, much more than the
    /// other lines.
    Chat(Box<ChatLine>),
    Hidden(HiddenLine),
    Add(super::listed::AddLine),
    /// The sub-sessions of a chat that are not in the list, and a row for
    /// each while the line is open (`outside`).
    Outside(OutsideLine),
    Forgotten(ForgottenLine),
    Sub(Box<SubLine>),
    /// A row of the group of spaces. `lines` makes none: the app adds them.
    Space(super::spaces::SpaceLine),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupLine {
    /// The group's id in the saved arrangement.
    pub key: String,
    pub name: String,
    pub colour: Option<Colour>,
    pub chats: usize,
    pub folded: bool,
    /// The group's emoji; it takes the colour dot's place.
    pub icon: Option<String>,
    /// The most urgent mark inside, shown while folded.
    pub roll: Mark,
    /// Since when the chat behind `roll` is in that state.
    pub roll_since: Option<u64>,
}

/// What a row of the Inbox shows besides the chat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InboxRow {
    /// The name of the main chat of a sub-session.
    pub main: Option<String>,
    /// How many of its replies are new.
    pub new: usize,
    /// Whether its replies show under it; None when it has none to read.
    pub open: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLine {
    pub chat: Chat,
    /// What only a row of the Inbox shows.
    pub inbox: Option<Box<InboxRow>>,
    /// A grey stand-in for an archived or missing chat that forks hang
    /// under; its title says so.
    pub stand_in: bool,
    /// 0 for a chat at the top of its family.
    pub depth: usize,
    /// For each level between the top and this chat's own: whether the
    /// tree line there goes on past this row.
    pub rails: Vec<bool>,
    /// The last fork of its chat: its line ends at this row.
    pub last: bool,
    pub fold: Fold,
    /// A favorite: it shows in the Favorites group (`favorites`).
    pub favorite: bool,
    /// The number box at the row's very left, in the Favorites group only.
    pub badge: Option<super::favorites::Badge>,
    /// Marked "Always keep" by the user.
    pub kept: bool,
    /// Listed under the "hidden chats" line.
    pub hidden: bool,
    /// Listed under the "Add a chat…" line: a click keeps it.
    pub adding: bool,
    /// Shows the grey "no window" sign.
    pub no_window: bool,
    /// The user's note on the chat, shown as a third line.
    pub note: Option<String>,
    /// What the row shows in the emoji's place (`icons::apply`).
    pub icon: super::icons::Slot,
}

/// The line that holds the chats the user hid from the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiddenLine {
    pub chats: usize,
    pub open: bool,
}

/// The lines of the list, top to bottom: the favorites, the user's groups
/// in their order, "All chats", and the line of hidden chats. `archived`
/// names the chats forks came from that are no longer listed.
pub fn lines(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Vec<Line> {
    let saved = arrange(&view.saved, chats, now);
    let hidden = hidden_chats(chats, &saved.hidden);
    let shown: Vec<Chat> = chats
        .iter()
        .enumerate()
        .filter(|(at, _)| !hidden.contains(at))
        .map(|(_, chat)| chat.clone())
        .collect();
    let times = match &view.times {
        Some(times) => Arc::clone(times),
        None => Arc::new(order::times(chats, &saved)),
    };
    let tree = super::listed::tree(&shown, view, &saved.kept);
    let mut families = families(&tree);
    let stand_ins: HashSet<String> = families
        .iter()
        .filter(|family| family.top.is_none())
        .map(|family| family.missing.clone())
        .collect();
    let outside = Outside::new(&tree, &stand_ins, (view, &saved), archived, now);
    order::sort(&mut families, &tree, &times);
    let order: Vec<String> = families.iter().map(|f| family_key(&tree, f)).collect();
    let mut by_key: HashMap<String, Family> = order.iter().cloned().zip(families).collect();
    let mut emit = Emit {
        tree: &tree,
        folded: &saved.folded_chats,
        favorites: &view.favorites,
        badge: None,
        kept: &saved.kept,
        notes: &saved.notes,
        archived,
        only_open: view.only_open,
        outside: &outside,
        outside_open: &saved.outside_open,
        subs_open: view.subs_open,
        now,
        lines: Vec::new(),
        drawn: Default::default(),
    };
    super::favorites::group(&mut emit, &mut by_key, &shown, chats, &saved);
    for group in &saved.groups {
        let mine: HashSet<&String> = group.chats.iter().collect();
        let mine = order.iter().filter(|key| mine.contains(key));
        let families: Vec<Family> = mine.filter_map(|key| by_key.remove(key)).collect();
        if families.is_empty() && !(group.keep && !view.only_open) {
            continue;
        }
        let head = GroupLine {
            key: group.id.clone(),
            name: group.name.clone(),
            colour: group.colour,
            chats: 0,
            folded: group.folded,
            icon: group.icon.clone(),
            roll: Mark::Unknown,
            roll_since: None,
        };
        part(&mut emit, head, &families, &shown);
    }
    let rest: Vec<Family> = order.iter().filter_map(|key| by_key.remove(key)).collect();
    if !rest.is_empty() {
        let head = GroupLine {
            key: ALL_ID.to_string(),
            name: ALL_NAME.to_string(),
            colour: None,
            chats: 0,
            folded: saved.all_folded,
            icon: None,
            roll: Mark::Unknown,
            roll_since: None,
        };
        part(&mut emit, head, &rest, &shown);
    }
    outside.forgotten_lines(&mut emit.lines, &saved);
    let mut lines = emit.lines;
    if view.only_open {
        super::listed::add_lines(&mut lines, &tree, view.add_open);
    }
    hidden_lines(&mut lines, chats, archived, &saved, view.hidden_open);
    super::icons::apply(&mut lines, chats, &saved);
    lines
}

/// The header with its count and roll-up and, unless it is folded, its
/// families.
fn part(emit: &mut Emit, head: GroupLine, families: &[Family], shown: &[Chat]) {
    let members: Vec<&Chat> = families
        .iter()
        .flat_map(|family| family.members.iter().map(|at| &shown[*at]))
        .collect();
    let urgent = most_urgent(members.iter().copied());
    let folded = head.folded;
    emit.lines.push(Line::Group(GroupLine {
        chats: members.len(),
        roll: urgent.map_or(Mark::Unknown, |chat| chat.mark),
        roll_since: urgent.and_then(|chat| chat.since),
        ..head
    }));
    if !folded {
        for family in families {
            emit.family(family);
        }
    }
}

/// The line of hidden chats and, while it is open, one plain row for each.
fn hidden_lines(
    lines: &mut Vec<Line>,
    chats: &[Chat],
    archived: &Archived,
    saved: &Saved,
    open: bool,
) {
    let roots = hidden_roots(chats, &saved.hidden);
    if roots.is_empty() {
        return;
    }
    lines.push(Line::Hidden(HiddenLine {
        chats: roots.len(),
        open,
    }));
    if !open {
        return;
    }
    for id in roots {
        let (chat, stand_in) = match chats.iter().find(|chat| chat.id == id) {
            Some(chat) => (chat.clone(), false),
            None => (stand_in(archived, &id, None, 0), true),
        };
        lines.push(Line::Chat(Box::new(ChatLine {
            chat,
            stand_in,
            depth: 0,
            rails: Vec::new(),
            last: false,
            fold: Fold::None,
            favorite: false,
            badge: None,
            kept: !stand_in && saved.kept.contains_key(&id),
            hidden: true,
            adding: false,
            icon: Default::default(),
            inbox: None,
            no_window: false,
            note: None,
        })));
    }
}
