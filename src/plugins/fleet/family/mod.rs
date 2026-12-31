//! The sub-sessions that are not in Fleet (design section 32). The engine
//! says which they are and under which chat they stand
//! (`deck_engine::list::outside`); here is how they look, what a click and
//! the keys do, and the page Sessions of the right part.
//!
//! They are in no count and in no news, and no card shows for them, until
//! the user adds them. "Add" does what "Always keep" does. "Hide from the
//! list" is the same choice as everywhere (`subs`): nothing happens to the
//! chat.
//!
//! - `rows`: the line of the forgotten ones with its rows, and the line of
//!   the others under the title at the right.
//! - `page`, `keys`: the page Sessions.
//! - `words`: what they say.

pub(super) mod keys;
pub(super) mod page;
mod rows;
pub(super) mod words;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use deck_engine::list::kin::{kin, Given, Kin};
use deck_engine::list::outside::{left_out, Attic, SubLine};
use windows_sys::Win32::Foundation::HWND;

use crate::core::claude_windows;
use crate::core::ui_bridge::HostChannel;

use super::keep;
use super::menu::{Choice, Item};
use super::model::{Chat, Line, View};
use super::rows::Look;
use super::subs;
use super::window::{DeckUi, Pick};

pub(super) use rows::{forgotten, height, outside, sub};

/// The menu of a sub-session's row in the list.
pub(super) const ITEMS: [Item; 4] = [
    Item::Open,
    Item::Keep(true),
    Item::Sub(subs::Choice::Hide, false),
    Item::Copy,
];

/// What the keyboard stops on, on the page Sessions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    Chat(String),
    /// "11 archived", which opens a list of them.
    Archived,
    /// "2 hidden from the list", the same.
    Hidden,
}

/// What a family was worked out from.
struct Made {
    chat: String,
    /// The lines are built again when the chats, the marks or the view
    /// changed.
    lines: Arc<Vec<Line>>,
    stays: Option<String>,
}

#[derive(Default)]
pub struct FamilyUi {
    /// The archived chats that came from another chat, as read last.
    pub(super) attic: Arc<Attic>,
    /// The chats that another chat started.
    pub(super) started: HashSet<String>,
    /// The sub-sessions that give no news.
    pub(super) left_out: HashSet<String>,
    kin: Option<(Made, Arc<Kin>)>,
    /// Where the keyboard is on the page, and all there is, as drawn last.
    pub(super) at: Option<Stop>,
    pub(super) stops: Vec<Stop>,
    /// The chat hidden from the list a moment ago: its row stays where it was
    /// while it is picked, so the same key takes the mark back.
    stays: Option<String>,
    archived_open: bool,
    marked_open: bool,
    scroll_to_stop: bool,
    /// How far the keys ask the page to scroll down, in points.
    scroll: f32,
    /// The chats whose rows the page shows now.
    rows: BTreeSet<String>,
}

impl FamilyUi {
    fn pick(&mut self, stop: Stop) {
        if !matches!((&stop, &self.stays), (Stop::Chat(id), Some(stays)) if id == stays) {
            self.stays = None;
        }
        self.at = Some(stop);
    }
}

fn view(state: &DeckUi, only_open: bool) -> View {
    View {
        only_open,
        saved: state.saved.clone(),
        favorites: state.favorites.list.clone(),
        attic: Arc::clone(&state.family.attic),
        ..View::default()
    }
}

/// Works out which sub-sessions give no news, right after a read. `only_open`
/// is the setting.
pub(super) fn leave_out(state: &mut DeckUi, only_open: bool) {
    let all_shown = super::no_windows::all_shown(state, only_open);
    let only_open = super::no_windows::only_open(only_open, all_shown);
    state.family.left_out = left_out(&state.chats, &view(state, only_open));
}

/// Works out the family of the chat the page is about, when something
/// changed since the last time.
pub(super) fn follow(state: &mut DeckUi, chat: Option<&Chat>, look: &Look) {
    let Some(chat) = chat else {
        state.family.kin = None;
        return;
    };
    let id = chat.id.key();
    let known = state.family.kin.as_ref().map(|(made, _)| made);
    if known.is_some_and(|made| {
        made.chat == id
            && Arc::ptr_eq(&made.lines, &state.cache.lines)
            && made.stays == state.family.stays
    }) {
        return;
    }
    if known.is_none_or(|made| made.chat != id) {
        let own = &mut state.family;
        own.at = None;
        own.stays = None;
        own.archived_open = false;
        own.marked_open = false;
    }
    let given = Given {
        chats: &state.chats,
        archived: &state.archived,
        started: &state.family.started,
        view: &view(state, state.cache.only_open()),
        times: (look.now, look.settings.cold_ms()),
        stays: state.family.stays.as_deref(),
    };
    let found = Arc::new(kin(id, &given));
    let made = Made {
        chat: id.to_string(),
        lines: Arc::clone(&state.cache.lines),
        stays: state.family.stays.clone(),
    };
    state.family.kin = Some((made, found));
}

/// The picked chat has a page Sessions: somebody is in its family or in its
/// folder.
pub(super) fn has_page(state: &DeckUi) -> bool {
    let kin = state.family.kin.as_ref();
    kin.is_some_and(|(_, kin)| !kin.is_empty())
}

/// How many of the family are not in Fleet.
pub(super) fn missing(state: &DeckUi) -> usize {
    let kin = state.family.kin.as_ref();
    kin.map_or(0, |(_, kin)| kin.missing())
}

/// Has the last words read of the sub-sessions whose rows show now. Without
/// this only chats of the last day have them.
pub(super) fn read_words(state: &DeckUi, mini: bool) {
    claude_windows::set_rows(rows_shown(state, mini));
}

/// The sub-sessions whose rows show now, in the list and on the page.
pub(super) fn rows_shown(state: &DeckUi, mini: bool) -> BTreeSet<String> {
    let mut rows = BTreeSet::new();
    if !mini {
        rows.extend(state.cache.lines.iter().filter_map(|line| match line {
            Line::Sub(sub) => Some(sub.line.chat.id.to_string()),
            _ => None,
        }));
        rows.extend(subs::rows_shown(state));
        let page = state.family.rows.iter().filter(|_| state.page.shown);
        rows.extend(page.cloned());
    }
    rows
}

/// The page does not show now.
pub(super) fn page_gone(state: &mut DeckUi) {
    state.family.rows.clear();
}

pub(super) fn pick_of(line: &Line) -> Option<Pick> {
    match line {
        Line::Outside(line) => Some(Pick::Outside(line.main.clone())),
        Line::Forgotten(_) => Some(Pick::Forgotten),
        Line::Sub(sub) => Some(Pick::Sub {
            id: sub.line.chat.id.to_string(),
        }),
        _ => None,
    }
}

/// Opens or folds the line `pick` is; false for any other pick.
pub(super) fn fold(state: &mut DeckUi, pick: &Pick, open: bool) -> bool {
    match pick {
        Pick::Outside(main) if open => {
            state.saved.outside_open.insert(main.clone());
        }
        Pick::Outside(main) => {
            state.saved.outside_open.remove(main);
        }
        Pick::Forgotten => state.saved.forgotten_open = open,
        _ => return false,
    }
    true
}

fn is_open(state: &DeckUi, pick: &Pick) -> bool {
    match pick {
        Pick::Outside(main) => state.saved.outside_open.contains(main),
        _ => state.saved.forgotten_open,
    }
}

/// The keys of the list on one of these lines.
pub(super) struct Pressed {
    pub enter: bool,
    pub space: bool,
    pub keep: bool,
    pub copy: bool,
}

/// Does what a key does on a picked line; false for any other pick.
pub(super) fn pressed(
    lines: &[Line],
    state: &mut DeckUi,
    pick: &Pick,
    keys: &Pressed,
    to_host: &HostChannel,
) -> bool {
    match pick {
        Pick::Outside(_) | Pick::Forgotten => {
            if keys.enter || keys.space {
                let open = !is_open(state, pick);
                fold(state, pick, open);
            }
        }
        Pick::Sub { .. } => {
            let line = lines
                .iter()
                .find(|line| pick_of(line).as_ref() == Some(pick));
            let Some(Line::Sub(sub)) = line else {
                return true;
            };
            if keys.enter || keys.keep {
                chosen(state, sub, &Choice::Keep(true), to_host);
            }
            if keys.copy {
                chosen(state, sub, &Choice::Copy, to_host);
            }
        }
        _ => return false,
    }
    true
}

/// A pick in the menu of a sub-session's row.
pub(super) fn chosen(state: &mut DeckUi, sub: &SubLine, choice: &Choice, to_host: &HostChannel) {
    let chat = &sub.line.chat;
    match choice {
        Choice::Open => keep::open(chat, to_host),
        Choice::Keep(_) => {
            keep::set(&mut state.saved, chat.id.key(), &chat.title, true);
            // The chat's new row is picked, wherever it is now.
            state.selected = Some(Pick::Chat(chat.id.to_string()));
            state.scroll_to_selected = true;
        }
        Choice::Sub(wanted) => subs::set(state, chat.id.key(), *wanted),
        Choice::Copy => {
            crate::core::clipboard::put_text(state.window as HWND, &chat.title);
        }
        _ => {}
    }
}

/// Hides it from the list, or takes that back.
fn mark(state: &mut DeckUi, id: &str) {
    let is_hidden = state.saved.not_needed.contains(id);
    let wanted = if is_hidden {
        subs::Choice::Auto
    } else {
        subs::Choice::Hide
    };
    subs::set(state, id, wanted);
}
