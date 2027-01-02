//! `wincraft chats icon <chat> <emoji>` and `wincraft groups icon <group>
//! <emoji>`: the agent's way to "Set an icon…" and "Set a group icon…".
//! An empty emoji ("") removes it. They go through the agent door, so the
//! running WinCraft changes the list Fleet shows, writes the audit
//! line and shows its notice with Undo; `--dry-run` only says what would
//! change. `<chat>` is the chat's id or its name, `<group>` the group's id
//! (g1) or its name.
//!
//! The door reaches the list through [`connect`]: Fleet's own copy
//! once its window has read the file, else the file itself.

use std::sync::{Arc, Mutex, Weak};

use crate::core::agents::engine;
use crate::core::app::app;
use crate::core::claude_sessions::now_ms;

use super::super::family;
use super::super::listed::under_a_row;
use super::super::projects;
use super::super::store::{self, Group, Saved};
use super::super::window::{commit, DeckUi};
use super::{clean, set_chat, set_group};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Chat,
    Group,
}

impl Kind {
    pub fn action(self) -> &'static str {
        match self {
            Kind::Chat => "chats.icon",
            Kind::Group => "groups.icon",
        }
    }

    /// The audit's entity: "chat" or "group".
    pub fn entity(self) -> &'static str {
        match self {
            Kind::Chat => "chat",
            Kind::Group => "group",
        }
    }

    fn example(self) -> &'static str {
        match self {
            Kind::Chat => "wincraft chats icon local_abc \u{1f980}",
            Kind::Group => "wincraft groups icon WinCraft \u{1f6e0}\u{fe0f}",
        }
    }
}

/// A command line that is wrong: what is wrong, and what to type instead.
pub type Usage = (String, String);

/// The words after `wincraft chats icon` or `groups icon`: the chat or
/// group (a name may have spaces), then the emoji, "" to remove it.
pub fn words(kind: Kind, rest: &[String]) -> Result<(String, String), Usage> {
    let mut rest = rest.to_vec();
    if rest.len() < 2 {
        let what = match kind {
            Kind::Chat => "the chat or the emoji is missing",
            Kind::Group => "the group or the emoji is missing",
        };
        return Err((
            what.to_string(),
            format!(
                "for example: {}; \"\" as the emoji removes it",
                kind.example()
            ),
        ));
    }
    let emoji = rest.pop().unwrap_or_default();
    if !emoji.trim().is_empty() && clean(&emoji).is_none() {
        return Err((
            format!("\"{emoji}\" is not an emoji"),
            format!("for example: {}", kind.example()),
        ));
    }
    Ok((rest.join(" "), emoji))
}

/// A chat the command can name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub id: String,
    pub title: String,
    /// Another chat started it, or it is a fork.
    pub is_sub: bool,
    /// A sub-session whose main chat has a row in the list. While Fleet has
    /// not read the chats nobody can tell, and then it is taken as one.
    pub under_a_row: bool,
}

/// What a change does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    /// The chat's or the group's name, for the notice.
    pub name: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

fn one<'a, T>(found: Vec<&'a T>, what: &str, ids: impl Fn(&T) -> &str) -> Result<&'a T, Usage> {
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err((
            format!("no {what}"),
            "use the id; wincraft chats icon and groups icon take an id or a name".to_string(),
        )),
        many => Err((
            format!("{} match: {what}", many.len()),
            format!(
                "use one of their ids: {}",
                many.iter().map(|t| ids(t)).collect::<Vec<_>>().join(", ")
            ),
        )),
    }
}

/// The change the command asks for, worked out on `saved`. Err is what
/// is wrong and a hint.
pub fn plan(
    kind: Kind,
    saved: &Saved,
    known: &[Known],
    who: &str,
    emoji: &str,
) -> Result<Plan, Usage> {
    let who = who.trim().trim_matches('"');
    let to = clean(emoji);
    match kind {
        Kind::Chat => {
            let by_id = known.iter().find(|chat| chat.id == who);
            let chat = match by_id {
                Some(chat) => chat.clone(),
                None if saved.icons.contains_key(who) => Known {
                    id: who.to_string(),
                    title: who.to_string(),
                    is_sub: false,
                    under_a_row: false,
                },
                None => one(
                    known
                        .iter()
                        .filter(|chat| chat.title.trim().eq_ignore_ascii_case(who))
                        .collect(),
                    &format!("chat on this PC is called \"{who}\""),
                    |chat: &Known| chat.id.as_str(),
                )?
                .clone(),
            };
            Ok(Plan {
                from: saved.icons.get(&chat.id).cloned(),
                id: chat.id,
                name: chat.title,
                to,
            })
        }
        Kind::Group => {
            // The projects of the Claude app are no group of the user's.
            let mut groups = saved.groups.iter();
            let is = |group: &&Group| group.id == who && group.id != projects::GROUP_ID;
            let group = match groups.find(is) {
                Some(group) => group,
                None => one(
                    saved
                        .groups
                        .iter()
                        .filter(|group| group.id != projects::GROUP_ID)
                        .filter(|group| group.name.trim().eq_ignore_ascii_case(who))
                        .collect(),
                    &format!("group in {} is called \"{who}\"", app().list_name),
                    |group: &Group| group.id.as_str(),
                )?,
            };
            Ok(Plan {
                id: group.id.clone(),
                name: group.name.clone(),
                from: group.icon.clone(),
                to,
            })
        }
    }
}

/// The emoji the chat or group has now.
pub fn read(saved: &Saved, kind: Kind, id: &str) -> Option<String> {
    match kind {
        Kind::Chat => saved.icons.get(id).cloned(),
        Kind::Group => saved
            .groups
            .iter()
            .find(|group| group.id == id)
            .and_then(|group| group.icon.clone()),
    }
}

/// Gives the chat or group `id` the emoji; None removes it.
pub fn set(saved: &mut Saved, kind: Kind, id: &str, emoji: Option<&str>) {
    match kind {
        Kind::Chat => set_chat(saved, id, emoji),
        Kind::Group => set_group(saved, id, emoji),
    }
}

static LIVE: Mutex<Option<Weak<Mutex<DeckUi>>>> = Mutex::new(None);

/// Fleet is on: the door changes its window's list from now on.
pub(in crate::plugins::fleet) fn connect(state: &Arc<Mutex<DeckUi>>) {
    if let Ok(mut live) = LIVE.lock() {
        *live = Some(Arc::downgrade(state));
    }
}

/// The state of Fleet's window, while the tool is on.
pub(in crate::plugins::fleet) fn live() -> Option<Arc<Mutex<DeckUi>>> {
    LIVE.lock().ok().and_then(|live| live.as_ref()?.upgrade())
}

/// Fleet is off: the door changes the file.
pub(in crate::plugins::fleet) fn disconnect() {
    if let Ok(mut live) = LIVE.lock() {
        *live = None;
    }
}

pub(in crate::plugins::fleet) fn known_from_sessions() -> Vec<Known> {
    engine()
        .find(|_| true, now_ms())
        .into_iter()
        .map(|known| Known {
            id: known.record.id.to_string(),
            is_sub: known.record.parent.is_some(),
            under_a_row: known.record.parent.is_some(),
            title: known.record.title,
        })
        .collect()
}

/// Runs `work` on the list as Fleet has it, and writes it when
/// `change` says so. None when the list cannot be written.
pub(in crate::plugins::fleet) fn with_saved<R>(
    change: bool,
    work: impl FnOnce(&mut Saved, &[Known]) -> R,
) -> Option<R> {
    if let Some(state) = live() {
        let mut state = state.lock().ok()?;
        if state.written.is_some() {
            let under = under_a_row(&state.chats, &family::view(&state, state.cache.only_open()));
            let known: Vec<Known> = state
                .chats
                .iter()
                .map(|chat| Known {
                    id: chat.id.to_string(),
                    title: chat.title.clone(),
                    is_sub: chat.parent.is_some(),
                    under_a_row: under.contains(chat.id.key()),
                })
                .collect();
            let done = work(&mut state.saved, &known);
            if change {
                commit(&mut state);
            }
            return Some(done);
        }
    }
    let path = store::path();
    let (mut saved, writable) = store::load(&path).start();
    if change && !writable {
        return None;
    }
    let done = work(&mut saved, &known_from_sessions());
    if change {
        store::save(&path, &saved);
    }
    Some(done)
}

/// The door's plan for `wincraft chats|groups icon`.
pub fn door_plan(kind: Kind, who: &str, emoji: &str) -> Result<Plan, Usage> {
    with_saved(false, |saved, known| plan(kind, saved, known, who, emoji)).unwrap_or_else(|| {
        Err((
            app().list_words("Fleet's list could not be read"),
            "the WinCraft log says why".to_string(),
        ))
    })
}

/// The door's change; false when the list could not be written.
pub fn door_set(kind: Kind, id: &str, emoji: Option<&str>) -> bool {
    with_saved(true, |saved, _| set(saved, kind, id, emoji)).is_some()
}

/// The door's read-back, to verify a change.
pub fn door_read(kind: Kind, id: &str) -> Option<String> {
    with_saved(false, |saved, _| read(saved, kind, id)).flatten()
}
