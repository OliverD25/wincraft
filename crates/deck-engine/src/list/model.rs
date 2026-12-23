//! What the deck lists, worked out without any drawing: each chat's
//! status mark, the groups by project folder, the fork tree inside a group,
//! the roll-up of a folded chat or group, the line of cold chats and the
//! line of hidden chats. Rows never move by themselves: the groups and the
//! chats in them keep the user's saved order (`arrange`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::arrange::{arrange, hidden_chats, hidden_roots};
use super::emit::{is_cold, most_urgent, Emit};
use super::outside::{Attic, ForgottenLine, Outside, OutsideLine, SubLine};
use super::store::{Colour, Saved};
use super::tree::{families, Family, Tree};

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

/// The name of the group of chats with no known folder.
pub const NEW_GROUP: &str = "New";

/// Which parts of the list the user folded or switched, and the user's
/// arrangement of it.
#[derive(Clone, Debug)]
pub struct View {
    pub only_open: bool,
    pub fold_cold: bool,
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
    /// The cold time ("Cold after"): a chat dragged out of the cold area
    /// stays in its group this long.
    pub cold_ms: u64,
    /// The favorite chats in their order (`favorites`).
    pub favorites: Vec<String>,
}

impl Default for View {
    fn default() -> Self {
        View {
            only_open: false,
            fold_cold: false,
            hidden_open: false,
            add_open: false,
            subs_open: false,
            attic: Arc::default(),
            saved: Saved::default(),
            cold_ms: super::cold::ms(super::cold::DEFAULT_HOURS),
            favorites: Vec::new(),
        }
    }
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
    Cold(ColdLine),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLine {
    pub chat: Chat,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColdLine {
    pub chats: usize,
    /// The youngest and the oldest, in whole days idle.
    pub days: (u64, u64),
    pub open: bool,
}

/// The line that holds the chats the user hid from the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiddenLine {
    pub chats: usize,
    pub open: bool,
}

/// The key a family is saved under: its top chat, or the missing chat its
/// forks came from.
fn key_of(tree: &Tree, family: &Family) -> String {
    match family.top {
        Some(at) => tree.chats[at].id.to_string(),
        None => family.missing.clone(),
    }
}

/// The lines of the list, top to bottom: the groups in the user's order,
/// each with its chats in the user's order, then the line of cold chats and
/// the line of hidden chats. `archived` names the chats forks came from
/// that are no longer listed.
pub fn lines(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Vec<Line> {
    let saved = arrange(&view.saved, chats, now, view.cold_ms);
    let hidden = hidden_chats(chats, &saved.hidden);
    let shown: Vec<Chat> = chats
        .iter()
        .enumerate()
        .filter(|(at, _)| !hidden.contains(at))
        .map(|(_, chat)| chat.clone())
        .collect();
    let tree = super::listed::tree(&shown, view, &saved.kept);
    let mut by_key: HashMap<String, Family> = HashMap::new();
    let mut cold: Vec<Family> = Vec::new();
    let families = families(&tree);
    let stand_ins: HashSet<String> = families
        .iter()
        .filter(|family| family.top.is_none())
        .map(|family| family.missing.clone())
        .collect();
    let outside = Outside::new(&tree, &stand_ins, (view, &saved), archived, now);
    for family in families {
        let all_cold = family.members.iter().all(|at| is_cold(&shown[*at]));
        let warm = saved.warm.contains_key(&key_of(&tree, &family));
        let kept = family
            .members
            .iter()
            .any(|at| saved.kept.contains_key(shown[*at].id.key()));
        // A favorite never goes cold: its place gives its number.
        let favorite = view.favorites.contains(&key_of(&tree, &family));
        if view.fold_cold && all_cold && !warm && !kept && !favorite {
            cold.push(family);
        } else {
            by_key.insert(key_of(&tree, &family), family);
        }
    }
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
        let families: Vec<Family> = group
            .chats
            .iter()
            .filter_map(|key| by_key.remove(key))
            .collect();
        if families.is_empty() && !(group.keep && !view.only_open) {
            continue;
        }
        let members: Vec<&Chat> = families
            .iter()
            .flat_map(|f| f.members.iter().map(|at| &shown[*at]))
            .collect();
        let urgent = most_urgent(members.iter().copied());
        let roll = urgent.map_or(Mark::Unknown, |c| c.mark);
        emit.lines.push(Line::Group(GroupLine {
            key: group.id.clone(),
            name: group.name.clone(),
            colour: group.colour,
            chats: members.len(),
            folded: group.folded,
            icon: group.icon.clone(),
            roll,
            roll_since: urgent.and_then(|c| c.since),
        }));
        if !group.folded {
            for family in &families {
                emit.family(family);
            }
        }
    }
    // `arrange` places every family, so nothing is left here; should one
    // be, it is still listed rather than lost.
    let mut left: Vec<Family> = by_key.into_values().collect();
    left.sort_by_key(|family| family.created);
    for family in &left {
        emit.family(family);
    }
    outside.forgotten_lines(&mut emit.lines, &saved);
    if !cold.is_empty() {
        cold.sort_by_key(|family| family.created);
        let days: Vec<u64> = cold
            .iter()
            .flat_map(|f| f.members.iter())
            .map(|at| {
                shown[*at]
                    .since
                    .map_or(0, |since| now.saturating_sub(since) / DAY_MS)
            })
            .collect();
        emit.lines.push(Line::Cold(ColdLine {
            chats: days.len(),
            days: (
                days.iter().copied().min().unwrap_or(0),
                days.iter().copied().max().unwrap_or(0),
            ),
            open: saved.cold_open,
        }));
        if saved.cold_open {
            for family in &cold {
                emit.family(family);
            }
        }
    }
    let mut lines = emit.lines;
    if view.only_open {
        super::listed::add_lines(&mut lines, &tree, view.add_open);
    }
    hidden_lines(&mut lines, chats, archived, &saved, view.hidden_open);
    super::icons::apply(&mut lines, chats, &saved);
    lines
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
            no_window: false,
            note: None,
        })));
    }
}
