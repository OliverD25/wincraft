//! The sub-sessions of the picked chat (design section 39). The engine says
//! which of them have a thin line in the list and who is in a family
//! (`deck_engine::list::subs`). Here is what the window adds: a line that
//! stays a moment longer, the block under the chat's title at the right, and
//! what the eye, the key H and the menu change.
//!
//! - `view`: the three views, one for each side, and what switches them.
//! - `buttons`: the view of small buttons, on both sides.
//! - `cli`: the agent's command.
//! - `lay`: where each one stands in the block at the right.
//! - `draw`: that block.
//! - `eye`: the eye of a row there, and the sign after a main chat's name.
//! - `keys`: the keyboard while that block has it.

pub(super) mod buttons;
pub mod cli;
mod draw;
pub(super) mod eye;
mod keys;
mod lay;
pub(super) mod view;
pub(super) mod words;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use egui::{Rect, Ui};

use deck_engine::list::icons;
use deck_engine::list::outside::OutsideLine;
use deck_engine::list::subs::{block_of, choice, choose, rows, short_name, wants_line, Block};

use super::enter;
use super::model::{Chat, ChatLine, Line};
use super::news::Tab;
use super::page::{self, walk};
use super::projects;
use super::scale;
use super::window::{DeckUi, Pick};
use super::Settings;

use buttons::Spot;
pub use deck_engine::list::subs::Choice;
pub(super) use draw::{place, show};
pub(super) use keys::keys;
pub(super) use lay::room;
use view::View;

/// A line stays this long after its last reason ended, so one that stops and
/// starts again does not blink.
const STAYS_MS: u64 = 5_000;
/// The window is made wider for the right part within this, in seconds.
const COMES_S: f64 = 2.0;

/// The list at the right, and what it was made from.
pub(super) struct Made {
    /// Built again when the chats, the arrangement or a line changed.
    lines: Arc<Vec<Line>>,
    chat: String,
    open: bool,
    steady: bool,
    family: Option<Arc<Family>>,
}

pub(super) struct Family {
    pub main: String,
    /// The main chat's name; empty for one nobody knows.
    pub name: String,
    /// All of them, also those not in Fleet.
    pub count: usize,
    pub rows: Vec<Line>,
}

#[derive(Default)]
pub struct SubsUi {
    /// The list at the right has the keyboard. Never together with
    /// `page.focused`, which is the page under it.
    pub focused: bool,
    /// The row of the Inbox the key → came from: ← goes back to it, for the
    /// main chat need not stand there.
    from: Option<Pick>,
    /// The key → asked for the list while the right part did not show, and
    /// when: this line gets the keyboard once it is there.
    coming: Option<(f64, Pick)>,
    /// When each sub-session last had a reason for its line.
    wanted: HashMap<String, u64>,
    /// Those whose line stays though the reason ended.
    pub(super) held: Arc<BTreeSet<String>>,
    made: Option<Made>,
    /// The row last scrolled into view while the list has no keyboard.
    seen: Option<Pick>,
    /// Where the list is in the window, as drawn last.
    area: Option<Rect>,
    /// At the right they stand in the order they were made: buttons that
    /// changed places with each new message could need another line.
    steady: bool,
    /// Where the buttons are, as drawn last: at the right, and in the list.
    /// Empty in the other views.
    spots: Vec<Spot>,
    pub(super) thin: Vec<Spot>,
    /// The view one of the three icons asked for.
    asks_view: Option<View>,
}

impl SubsUi {
    /// The keyboard is in the left part again, on a row of its own.
    pub(super) fn let_go(&mut self) {
        self.focused = false;
        self.from = None;
    }
}

/// The list at the right has the keyboard now.
pub(super) fn has_keys(state: &DeckUi) -> bool {
    state.subs.focused && state.page.shown
}

/// Whether a click at `at` lands on the list at the right.
pub(super) fn is_at(state: &DeckUi, at: egui::Pos2) -> bool {
    state.subs.area.is_some_and(|area| area.contains(at))
}

fn picked_id(state: &DeckUi) -> Option<&str> {
    match &state.selected {
        Some(Pick::Chat(id)) => Some(id),
        _ => None,
    }
}

/// Which lines stay for now: that of the picked sub-session, all of them
/// while rows may not move, and each a few seconds after its reason ended.
pub(super) fn hold(state: &mut DeckUi, settings: &Settings, now: u64) {
    state.subs.steady = settings.subs_right == View::Buttons;
    let picked = picked_id(state).map(str::to_string);
    let before = std::mem::take(&mut state.subs.wanted);
    let mut wanted = HashMap::new();
    let mut held = BTreeSet::new();
    let subs = state.chats.iter().filter(|chat| chat.parent.is_some());
    for chat in subs {
        let id = chat.id.key();
        if choice(&state.saved, id) == Choice::Hide {
            continue;
        }
        if wants_line(chat, &state.saved) {
            wanted.insert(id.to_string(), now);
            continue;
        }
        let Some(last) = before.get(id) else {
            continue;
        };
        let stays = state.rows_rest || picked.as_deref() == Some(id);
        if stays || now.saturating_sub(*last) < STAYS_MS {
            held.insert(id.to_string());
            wanted.insert(id.to_string(), if stays { now } else { *last });
        }
    }
    state.subs.wanted = wanted;
    if held != *state.subs.held {
        state.subs.held = Arc::new(held);
    }
}

/// Whether the sub-session has a line in the list, in a folded group too.
pub(super) fn has_line(state: &DeckUi, chat: &Chat) -> bool {
    wants_line(chat, &state.saved) || state.subs.held.contains(chat.id.key())
}

/// A row of a chat that has a main chat, on whichever tab it stands.
pub(super) fn is_sub(line: &ChatLine) -> bool {
    line.is_sub() || (line.chat.parent.is_some() && line.subs.count == 0 && !line.stand_in)
}

/// The main chat of a sub-session.
pub(super) fn main_of<'a>(state: &'a DeckUi, id: &str) -> Option<&'a str> {
    let block = block_of(&state.cache.blocks, id)?;
    (block.main != id).then_some(block.main.as_str())
}

/// The name of a sub-session's main chat, on a tab where it does not stand
/// under it.
pub(super) fn main_name(state: &DeckUi, chat: &Chat) -> Option<String> {
    chat.parent.as_ref()?;
    let block = block_of(&state.cache.blocks, chat.id.key())?;
    let named = block.main != chat.id.key() && !block.name.is_empty();
    named.then(|| block.name.clone())
}

/// The picked sub-session has no line among `lines`: then its main chat is
/// marked for it, and Up and Down go on from there.
pub(super) fn marked_main(state: &DeckUi, lines: &[Line]) -> Option<String> {
    let id = picked_id(state)?;
    let main = main_of(state, id)?;
    let there = |line: &Line| matches!(line, Line::Chat(row) if row.chat.id == *id);
    (!lines.iter().any(there)).then(|| main.to_string())
}

/// What the page is called: the main chat's name and the short one of the
/// sub-session, else only the chat's.
pub(super) fn title(state: &DeckUi, id: &str, name: &str) -> (Option<String>, String) {
    match block_of(&state.cache.blocks, id).filter(|block| block.main != id) {
        Some(block) if !block.name.is_empty() => {
            (Some(block.name.clone()), short_name(&block.name, name))
        }
        _ => (None, name.to_string()),
    }
}

/// What the menu of a sub-session marks as chosen; None for any other chat.
pub(super) fn choice_of(state: &DeckUi, line: &ChatLine) -> Option<Choice> {
    is_sub(line).then(|| choice(&state.saved, line.chat.id.key()))
}

/// Saves what the user chose for a sub-session.
pub(super) fn set(state: &mut DeckUi, id: &str, wanted: Choice) {
    choose(&mut state.saved, id, wanted);
}

/// The eye and the key H: a sub-session with a line is hidden, one without
/// is shown.
pub(super) fn flip(state: &mut DeckUi, id: &str) {
    let chat = state.chats.iter().find(|chat| chat.id == *id);
    let Some(chat) = chat else {
        return;
    };
    let wanted = if has_line(state, chat) {
        Choice::Hide
    } else {
        Choice::Show
    };
    set(state, id, wanted);
}

/// Whether the chat has sub-sessions, or is one.
pub(super) fn has_any(state: &DeckUi, id: &str) -> bool {
    block_of(&state.cache.blocks, id).is_some()
}

/// The key H does something: a sub-session is picked.
pub(super) fn takes_h(state: &DeckUi) -> bool {
    picked_id(state).is_some_and(|id| main_of(state, id).is_some())
}

/// The key H.
pub(super) fn flip_picked(state: &mut DeckUi) {
    if takes_h(state) {
        if let Some(id) = picked_id(state).map(str::to_string) {
            flip(state, &id);
        }
    }
}

/// Up or Down from `from` while the sub-sessions are buttons: to the line of
/// buttons above or below. None in the other views and for any other line.
pub(super) fn between_lines(
    state: &DeckUi,
    picks: &[Pick],
    from: Option<&Pick>,
    up: bool,
) -> Option<Pick> {
    let spots = if has_keys(state) {
        &state.subs.spots
    } else {
        &state.subs.thin
    };
    buttons::above_or_below(spots, picks, from?, up)
}

/// The list for the chat the right part shows. None for a chat with no
/// sub-sessions, for a project, and for one opened on the Tasks tab.
fn family(state: &mut DeckUi, now: u64) -> Option<Arc<Family>> {
    if projects::page::is_on(state) || walk::is_from_tab(state) {
        state.subs.made = None;
        return None;
    }
    let id = state.page.chat.clone()?;
    let block = block_of(&state.cache.blocks, &id);
    // One that is picked from elsewhere is there to see.
    let open = block.is_some_and(|block| {
        let picked = picked_id(state);
        state.saved.outside_open.contains(&block.main)
            || block.more.iter().any(|one| Some(one.as_str()) == picked)
    });
    let steady = state.subs.steady;
    let made = state.subs.made.as_ref().filter(|made| {
        let same = (made.open, made.steady) == (open, steady);
        same && made.chat == id && Arc::ptr_eq(&made.lines, &state.cache.lines)
    });
    if let Some(made) = made {
        return made.family.clone();
    }
    let family = block.map(|block| Arc::new(lines_of(state, block, open, now)));
    state.subs.made = Some(Made {
        lines: Arc::clone(&state.cache.lines),
        chat: id,
        open,
        steady,
        family: family.clone(),
    });
    family
}

/// The sub-sessions in the order they stand at the right: the newest message
/// first, or that they were made in.
fn in_order(state: &DeckUi, ids: &[String]) -> Vec<String> {
    let mut ids = ids.to_vec();
    if state.subs.steady {
        let chats = state.chats.iter();
        let made: HashMap<&str, u64> = chats.map(|chat| (chat.id.key(), chat.created)).collect();
        ids.sort_by_key(|id| (made.get(id.as_str()).copied(), id.clone()));
    }
    ids
}

/// The lines of the list with the sub-sessions of each chat in the order they
/// were made in: as buttons they would change places with each new message.
pub(super) fn as_made(mut lines: Vec<Line>) -> Vec<Line> {
    let is_thin = |line: &Line| matches!(line, Line::Chat(row) if row.depth > 0);
    for subs in lines.chunk_by_mut(|a, b| is_thin(a) && is_thin(b)) {
        subs.sort_by_cached_key(|line| match line {
            Line::Chat(row) => (row.chat.created, row.chat.id.to_string()),
            _ => Default::default(),
        });
    }
    lines
}

fn lines_of(state: &DeckUi, block: &Block, open: bool, now: u64) -> Family {
    let (chats, saved) = (&state.chats, &state.saved);
    let listed: HashSet<&str> = chats
        .iter()
        .filter(|chat| chat.parent.is_some() && has_line(state, chat))
        .map(|chat| chat.id.key())
        .collect();
    let of = |ids: &[String]| {
        let rows = rows(&in_order(state, ids), block, chats, saved, &listed).into_iter();
        rows.map(|row| Line::Chat(Box::new(row)))
    };
    let mut lines: Vec<Line> = of(&block.rows).collect();
    if !block.more.is_empty() {
        let more: HashSet<&str> = block.more.iter().map(String::as_str).collect();
        let more = chats.iter().filter(|chat| more.contains(chat.id.key()));
        lines.push(Line::Outside(OutsideLine::new(
            &block.main,
            more,
            open,
            now,
        )));
        if open {
            lines.extend(of(&block.more));
        }
    }
    icons::apply(&mut lines, chats, saved);
    Family {
        main: block.main.clone(),
        name: block.name.clone(),
        count: block.rows.len() + block.more.len(),
        rows: lines,
    }
}

/// The list as it was drawn last.
pub(super) fn drawn(state: &DeckUi) -> Option<Arc<Family>> {
    state.subs.made.as_ref()?.family.clone()
}

/// The sub-sessions whose rows show at the right now, for their last words.
pub(super) fn rows_shown(state: &DeckUi) -> Vec<String> {
    let family = drawn(state).filter(|_| state.page.shown);
    let rows = family.iter().flat_map(|family| &family.rows);
    let ids = rows.filter_map(|line| match line {
        Line::Chat(row) => Some(row.chat.id.to_string()),
        _ => None,
    });
    ids.collect()
}

/// The key → on a chat: its first sub-session at the right gets the
/// keyboard, or the same one when it is a sub-session. A hidden right part
/// shows first. False for a chat with none.
pub(super) fn enter(ui: &Ui, state: &mut DeckUi, id: &str, mini: bool) -> bool {
    let Some(block) = block_of(&state.cache.blocks, id) else {
        return false;
    };
    let first = if block.main == id {
        in_order(state, &block.rows).into_iter().next()
    } else {
        Some(id.to_string())
    };
    let pick = match first {
        Some(first) => Pick::Chat(first),
        None => Pick::Outside(block.main.clone()),
    };
    if mini || !enter::has_room(ui, state) {
        return false;
    }
    state.subs.from = state.selected.clone().filter(|_| on_inbox(state));
    if state.page.shown {
        take(ui, state, pick);
    } else if !held_down(ui) {
        state.subs.coming = Some((ui.input(|i| i.time), pick));
        state.tab_keys.wants_right = true;
    }
    true
}

/// The keys → and ← while the picked sub-session has no line: to its row at
/// the right, or to its main chat, which is marked for it.
pub(super) fn from_the_list(ui: &Ui, state: &mut DeckUi, lines: &[Line], right: bool, mini: bool) {
    let Some(main) = marked_main(state, lines) else {
        return;
    };
    let id = picked_id(state).map(str::to_string);
    match id.filter(|_| right) {
        Some(id) => {
            enter(ui, state, &id, mini);
        }
        None if !right => state.selected = Some(Pick::Chat(main)),
        None => {}
    }
}

/// The → of this frame is a key held down.
fn held_down(ui: &Ui) -> bool {
    ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::ArrowRight,
                    repeat: true,
                    ..
                }
            )
        })
    })
}

/// Gives the list at the right the keyboard, on this line.
fn take(ui: &Ui, state: &mut DeckUi, pick: Pick) {
    page::keys::go(ui, state, true);
    state.page.focused = false;
    state.subs.focused = true;
    state.selected = Some(pick);
    state.scroll_to_selected = true;
}

/// The right part shows: the list takes the keyboard when → asked for it a
/// moment ago.
pub(super) fn arrived(ui: &Ui, state: &mut DeckUi) {
    let now = ui.input(|i| i.time);
    let asked = state.subs.coming.take();
    if let Some((_, pick)) = asked.filter(|(at, _)| now - at < COMES_S) {
        take(ui, state, pick);
    }
}

/// The mouse picked a line at the right while the keyboard was elsewhere:
/// `before` was the pick until then.
pub(super) fn picked_by_mouse(state: &mut DeckUi, before: Option<Pick>) {
    let is_row =
        |pick: &Pick| matches!(pick, Pick::Chat(id) if on_inbox(state) && state.inbox.has_row(id));
    if let Some(row) = before.filter(is_row) {
        state.subs.from = Some(row);
    }
}

/// The row of the Inbox the keyboard goes back to from the list at the right.
pub(super) fn came_from(state: &DeckUi) -> Option<&Pick> {
    state.subs.from.as_ref().filter(|_| has_keys(state))
}

fn on_inbox(state: &DeckUi) -> bool {
    state.news.tab == Tab::Inbox
}

/// Back to the main chat in the list, or to the row of the Inbox.
fn leave(ui: &Ui, state: &mut DeckUi) {
    let from = state.subs.from.take().filter(|_| on_inbox(state));
    if let Some(family) = drawn(state) {
        let main = Pick::Chat(family.main.clone());
        state.selected = Some(from.unwrap_or(main));
        state.scroll_to_selected = true;
    }
    page::keys::go(ui, state, false);
}

/// The window came to the front with a sub-session that has no line: the
/// right part shows it all the same.
pub(super) fn in_front(state: &DeckUi, front: isize) -> Option<Pick> {
    let mut subs = state.chats.iter().filter(|chat| chat.parent.is_some());
    let chat = subs.find(|chat| chat.window == Some(front.into()))?;
    Some(Pick::Chat(chat.id.to_string()))
}

/// The list's place, so a click on it is not one on the page.
fn note_area(ui: &Ui, state: &mut DeckUi, area: Option<Rect>) {
    state.subs.area = area.map(|area| scale::in_window(ui, area));
}
