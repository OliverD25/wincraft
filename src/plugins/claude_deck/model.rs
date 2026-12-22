//! What ClaudeDeck lists, worked out without any drawing: each chat's
//! status mark, the groups by project folder, the fork tree inside a group,
//! the roll-up of a folded chat or group, the line of cold chats and the
//! line of hidden chats. Rows never move by themselves: the groups and the
//! chats in them keep the user's saved order (`arrange`).

use std::collections::HashMap;

use deck_engine::chats::{Activity, Ask, ChatId, ChatRecord, Doing, Wait, WindowRef};

use crate::core::claude_sessions::{self, Age, Session};
use crate::core::claude_windows::ChatWindow;

use super::arrange::{arrange, hidden_chats, hidden_roots};
use super::emit::{is_cold, most_urgent, Emit};
use super::listed::listed;
use super::store::{Colour, Saved};
use super::tree::{families, Family, Tree};

pub use deck_engine::claude::sessions::project_folder;

pub const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// A chat's status, as its mark shows it. `chat` gives Needs approval, Asks
/// you, Working, Background, Idle and Unknown; `status::refine` adds Done,
/// not seen, Stopped and Failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    NeedsApproval,
    AsksYou,
    DoneNotSeen,
    Working,
    /// A PC chat blocked on a foreground ssh command to a listed server.
    WaitsOnServer,
    /// A PC chat whose turn is over while a job it started runs on a
    /// server; true while the job uses CPU.
    ServerJob(bool),
    Background,
    Idle(Age),
    Stopped,
    Failed,
    Unknown,
}

impl Mark {
    /// Most urgent first, as on the design page. A folded chat or group
    /// shows the most urgent mark inside it.
    pub const URGENCY: [Mark; 11] = [
        Mark::NeedsApproval,
        Mark::AsksYou,
        Mark::DoneNotSeen,
        Mark::Working,
        Mark::WaitsOnServer,
        Mark::ServerJob(false),
        Mark::Background,
        Mark::Idle(Age::Fresh),
        Mark::Stopped,
        Mark::Failed,
        Mark::Unknown,
    ];

    /// 0 is the most urgent; every age of Idle ranks the same.
    pub fn rank(self) -> u8 {
        let kind = std::mem::discriminant(&self);
        Mark::URGENCY
            .iter()
            .position(|mark| std::mem::discriminant(mark) == kind)
            .unwrap_or(Mark::URGENCY.len()) as u8
    }

    /// The short word "Shapes and words" puts after the shape.
    pub fn word(self) -> &'static str {
        match self {
            Mark::NeedsApproval => "Approve",
            Mark::AsksYou => "Asks",
            Mark::DoneNotSeen => "Done",
            Mark::Working => "Working",
            Mark::WaitsOnServer => "Waits",
            Mark::ServerJob(_) => "Job",
            Mark::Background => "Bg",
            Mark::Idle(_) => "Idle",
            Mark::Stopped => "Stopped",
            Mark::Failed => "Failed",
            Mark::Unknown => "Unknown",
        }
    }

    /// Whether the word is bold: the statuses that want the user.
    pub fn bold(self) -> bool {
        matches!(self, Mark::NeedsApproval | Mark::AsksYou | Mark::Failed)
    }

    /// The marks the header counts, in its order.
    pub const COUNTED: [Mark; 4] = [
        Mark::NeedsApproval,
        Mark::AsksYou,
        Mark::Working,
        Mark::DoneNotSeen,
    ];
}

/// One chat, as ClaudeDeck needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: ChatId,
    pub title: String,
    /// The project folder; None puts the chat in "New".
    pub folder: Option<String>,
    pub branch: Option<String>,
    pub model: Option<String>,
    /// The chat it was forked from or started by.
    pub parent: Option<ChatId>,
    pub created: u64,
    pub mark: Mark,
    /// When the status began, in Unix ms; None shows no time.
    pub since: Option<u64>,
    pub jobs: usize,
    /// The window that shows the chat, if one is open.
    pub window: Option<WindowRef>,
    /// The line under the name: the question, what it does, or the last
    /// result. Set by `status::refine`.
    pub text: Option<String>,
    /// The hover panel's text: the full question or the last result.
    pub full: Option<String>,
    /// What "Fork in a terminal" needs; None when the chat cannot be forked.
    pub fork: Option<super::fork::Fork>,
    /// Set for a fork running in a terminal (see `forks`): where it runs.
    pub terminal: Option<String>,
    /// The chat has a reply the user has not seen (the News tab): its row
    /// gets an amber dot after the name.
    pub news: bool,
    /// For Server job: the servers its jobs run on, for the hover panel's
    /// "job on home2".
    pub job_on: Option<String>,
    /// How full its context is, for the context ring; None when not known.
    pub context: Option<super::context::Fill>,
    /// A kept chat the Claude app archived or no longer has (`keep`).
    pub away: Option<super::keep::Away>,
}

const QUIET_MEANS_IDLE_MS: u64 = 60 * 60 * 1000;

impl Chat {
    /// The chat an agent's files and its wait give: its status and how long
    /// it has it. The age of an idle chat follows the cold time `cold_ms`.
    /// What only the app knows (the window, the last words, the context)
    /// is set by the caller.
    pub fn new(
        record: &ChatRecord,
        activity: &Activity,
        wait: Option<&Wait>,
        (now, cold_ms): (u64, u64),
    ) -> Chat {
        let (mark, since) = match (wait, activity.doing) {
            (Some(wait), _) if wait.ask == Ask::Approval => (Mark::NeedsApproval, Some(wait.since)),
            (Some(wait), _) => (Mark::AsksYou, Some(wait.since)),
            (None, Some(Doing::Working)) => (Mark::Working, activity.since),
            (None, Some(Doing::Background)) => (Mark::Background, activity.since),
            (None, Some(Doing::Idle)) => {
                let age = record.last_activity.map_or(Age::Fresh, |at| {
                    Age::of_with(now.saturating_sub(at), cold_ms)
                });
                (Mark::Idle(age), record.last_activity)
            }
            (None, None) => match record.last_activity {
                // The app has not loaded this chat since it started, so the
                // turn times are missing. A running chat keeps its activity
                // time fresh, so a quiet hour means it is idle.
                Some(at) if now.saturating_sub(at) >= QUIET_MEANS_IDLE_MS => {
                    (Mark::Idle(Age::of_with(now - at, cold_ms)), Some(at))
                }
                _ => (Mark::Unknown, None),
            },
        };
        Chat {
            id: record.id.clone(),
            title: record.title.clone(),
            folder: record.folder.clone(),
            branch: record.branch.clone(),
            model: record.model.clone(),
            parent: record.parent.clone(),
            created: record.created.or(record.last_activity).unwrap_or(u64::MAX),
            mark,
            since,
            jobs: if wait.is_some() { 0 } else { activity.jobs },
            window: None,
            text: wait.and_then(|wait| wait.text.clone()),
            full: None,
            fork: None,
            terminal: None,
            news: false,
            job_on: None,
            context: None,
            away: None,
        }
    }
}

/// The chat for a session, with its window (if open) and its running
/// background jobs (how many, and the start of the oldest).
#[cfg(test)]
pub fn chat(
    session: &Session,
    window: Option<&ChatWindow>,
    jobs: (usize, Option<u64>),
    times: (u64, u64),
) -> Chat {
    chat_after(session, window, jobs, times, Default::default())
}

/// `chat`, corrected by what the transcript tells about the last turn
/// (`claude_sessions::doing_after`).
pub fn chat_after(
    session: &Session,
    window: Option<&ChatWindow>,
    jobs: (usize, Option<u64>),
    (now, cold_ms): (u64, u64),
    transcript: claude_sessions::Transcript,
) -> Chat {
    let activity = claude_sessions::activity(session, jobs, transcript.at(now));
    let wait = window.and_then(ChatWindow::wait);
    Chat {
        window: window.map(|w| WindowRef::from(w.hwnd)),
        fork: session.fork(),
        ..Chat::new(&session.record(), &activity, wait.as_ref(), (now, cold_ms))
    }
}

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
    /// Shows the grey "no window" sign (`window_sign`).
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

/// The titles of archived chats, by id, to name the stand-ins.
pub type Archived = HashMap<String, String>;

/// The title a stand-in shows.
pub fn stand_in_title(archived: &Archived, id: &str) -> String {
    match archived.get(id).filter(|title| !title.is_empty()) {
        Some(title) => format!("{title} \u{b7} archived"),
        None => "Chat not found".to_string(),
    }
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
    let tree = Tree::new(&shown, |chat| {
        let favorite = view.favorites.iter().any(|id| chat.id == *id);
        listed(
            chat,
            view.only_open,
            favorite || saved.kept.contains_key(chat.id.key()),
        )
    });
    let mut by_key: HashMap<String, Family> = HashMap::new();
    let mut cold: Vec<Family> = Vec::new();
    for family in families(&tree) {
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
        lines: Vec::new(),
        drawn: Default::default(),
    };
    super::favorites::lines::group(&mut emit, &mut by_key, &shown, chats, &saved);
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

/// The grey chat a stand-in row shows for a missing chat.
pub fn stand_in(archived: &Archived, id: &str, folder: Option<String>, created: u64) -> Chat {
    Chat {
        id: id.into(),
        title: stand_in_title(archived, id),
        folder,
        branch: None,
        model: None,
        parent: None,
        created,
        mark: Mark::Unknown,
        since: None,
        jobs: 0,
        window: None,
        text: None,
        full: None,
        fork: None,
        terminal: None,
        news: false,
        job_on: None,
        context: None,
        away: None,
    }
}
