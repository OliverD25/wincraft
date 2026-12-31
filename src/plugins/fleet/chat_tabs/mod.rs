//! The open chats as tabs over the right part (stage D14), as in VS Code: a
//! chat picked in the list shows in the one preview tab, and the tabs that
//! stay keep their page, their task and step and how far they were scrolled.
//! Only the user keeps a tab: work on its page does not, so tabs do not pile
//! up. What the user did is remembered without a tab too (`memory`).
//!
//! What the right part shows is still told by one thing, the picked row of
//! the list (`DeckUi::selected`). Whatever picks a row, `follow` turns the
//! tabs to it once a frame, before the page is drawn; a tab is picked by
//! picking the row of its chat (`go`). So the row, the tab and the page never
//! disagree. A tab that does not show is only its small record: nothing is
//! read for it.
//!
//! - `rules`: the tabs without a window: open, keep, close, reopen, order.
//! - `memory`: the tabs closed lately, and the places of chats with no tab.
//! - `idle`: closes the tabs that were not used for a day.
//! - `face`: the mark, the icon and the name of a tab, from the list.
//! - `draw`: the row of tabs. `menu`: its right-click menu.
//! - `list`: all tabs in a list, for Ctrl+Tab and for the button.
//! - `keys`: the keyboard. `store`: the file, `saving`: when it is written.
//! - `door`: for agents.

pub mod door;
mod draw;
mod face;
pub(super) mod idle;
pub(super) mod keys;
mod list;
mod memory;
mod menu;
pub(super) mod rules;
mod saving;
mod store;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::time::Instant;

use egui::{pos2, Rect, Ui, UiBuilder};

use crate::core::ui_bridge::HostChannel;

use super::family;
use super::keep;
use super::model::Line;
use super::news::Tab as TopTab;
use super::page::{self, walk};
use super::projects;
use super::rows::Look;
use super::subs;
use super::window::{DeckUi, Pick};
pub use rules::Of;
use rules::{Many, Row};
pub use saving::{load, save_now, save_soon};

/// How high the row is, in the points of the right part.
pub const HEIGHT: f32 = 34.0;
/// A saved tab whose chat is not in the list yet stays for so long, in
/// seconds: the agents read their chats one after another.
const COMES_S: f64 = 10.0;
/// So many chats that were shown before are remembered.
const LEFT: usize = 30;

#[derive(Default)]
pub struct ChatTabs {
    pub row: Row,
    /// The list of Ctrl+Tab, while Ctrl is held.
    switch: Option<keys::Switch>,
    /// The tab that is dragged.
    drag: Option<u64>,
    /// The keyboard asked for this tab's menu.
    menu_for: Option<u64>,
    /// The keyboard asked for the list of all tabs.
    list_asked: bool,
    /// The user was told once that a tab closed by itself; the words, while
    /// they show.
    told: bool,
    notice: Option<String>,
    /// How far the row is scrolled, and what it was scrolled for last: the
    /// picked tab comes into view when that changes.
    scrolled: f32,
    revealed: Option<(u64, usize, u32)>,
    /// Since when a saved tab waits for its chat.
    waits: Option<f64>,
    /// The chats that were shown, the last one first, without the one that
    /// shows now, and since when that one does. The preview forgets what it
    /// showed before, so the row alone cannot tell.
    left: Vec<String>,
    since: f64,
    /// Where the tabs are saved; None until the file was read, and in tests.
    file: Option<PathBuf>,
    written: store::Saved,
    /// The changes that are saved, and those that wait, and since when.
    saved_rev: u64,
    unsaved: Option<(u64, Instant)>,
}

impl ChatTabs {
    /// A tab is dragged, or Ctrl+Tab shows its list: no other key acts.
    pub fn holds_keys(&self) -> bool {
        self.switch.is_some() || self.drag.is_some()
    }

    /// The right part does not show any more.
    pub fn let_go(&mut self) {
        self.switch = None;
        self.drag = None;
        self.menu_for = None;
        self.list_asked = false;
    }

    /// The number of the picked tab, 0 for none: a part of the page that
    /// scrolls remembers its place by it.
    pub fn slot(&self) -> u64 {
        self.row.picked().map_or(0, |tab| tab.slot)
    }

    /// The tabs for the window that opens next. It starts at another page,
    /// so the tab is picked anew.
    pub fn carry(&mut self) -> ChatTabs {
        let mut tabs = std::mem::take(self);
        tabs.let_go();
        tabs.row.unpick();
        tabs
    }

    /// What a key or a click can change of the tabs (`again`).
    pub fn stands(&self) -> (u64, Option<(usize, bool)>) {
        let switch = self.switch.as_ref();
        (self.row.rev, switch.map(keys::Switch::stands))
    }
}

/// Whether the right part has the row of tabs over its page.
pub fn shows(state: &DeckUi) -> bool {
    !state.chat_tabs.row.is_empty()
}

/// The right part's place in the window without the row of tabs.
pub fn below(state: &DeckUi, right: Rect, factor: f32) -> Rect {
    if shows(state) {
        right.with_min_y(right.top() + HEIGHT * factor)
    } else {
        right
    }
}

/// The right part: the row of tabs, and the page of the picked one.
pub fn right_part(ui: &mut Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    if !ui.input(|i| i.pointer.any_down()) {
        // Also when the dragged tab was closed meanwhile.
        state.chat_tabs.drag = None;
    }
    follow(ui, state);
    idle::frame(ui, look, state);
    let full = ui.max_rect();
    let mut page_rect = full;
    if shows(state) {
        let strip = Rect::from_min_max(full.min, pos2(full.right(), full.top() + HEIGHT));
        if let Some(act) = draw::show(ui, strip, look, state) {
            perform(ui, act, state, to_host);
            follow(ui, state);
            ui.ctx().request_repaint();
        }
        page_rect = below(state, full, 1.0);
        page_rect.min.y += idle::notice(ui, page_rect, look, state);
    }
    // The page always has the same place in the tree, so it keeps its scroll
    // when the list of sub-sessions under it grows, folds or goes.
    let under = subs::room(ui, state, page_rect, look);
    let whole = page_rect;
    if let Some((_, high)) = &under {
        page_rect.max.y -= high;
    }
    let mut part = ui.new_child(UiBuilder::new().id_salt("fleet-of-tab").max_rect(page_rect));
    part.set_clip_rect(page_rect.intersect(ui.clip_rect()));
    page::show(&mut part, look, state, to_host);
    after(state);
    if let Some((family, _)) = under {
        let rect = whole.with_min_y(page_rect.bottom());
        subs::show(ui, rect, &family, look, state, to_host);
    }
    if let Some(slot) = list::switcher(ui, whole, look, state) {
        state.chat_tabs.switch = None;
        go(state, slot);
        ui.ctx().request_repaint();
    }
}

/// What a click in the row or in its menu asks.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Act {
    Pick(u64),
    Close(u64),
    CloseMany(u64, Many),
    Keep(u64),
    /// Pins it, or takes the pin off.
    Pin(u64),
    /// Opens the chat in its app.
    Open(u64),
    Reopen,
    /// Opens the closed tab of this chat again.
    Back(String),
}

fn perform(ui: &Ui, act: Act, state: &mut DeckUi, to_host: &HostChannel) {
    match act {
        Act::Pick(slot) => {
            go(state, slot);
            keys_after_pick(ui, state);
        }
        Act::Pin(slot) => turn_pin(state, slot),
        Act::Close(slot) => close(state, &[slot], slot),
        Act::CloseMany(slot, many) => {
            let closed = state.chat_tabs.row.many(slot, many);
            close(state, &closed, slot);
        }
        Act::Keep(slot) => {
            keep_slot(state, slot);
        }
        Act::Open(slot) => {
            if let Some(of) = state.chat_tabs.row.get(slot).map(|tab| tab.of.clone()) {
                open_in_app(state, &of, to_host);
            }
        }
        Act::Reopen => reopen(state),
        Act::Back(chat) => {
            if let Some(slot) = state.chat_tabs.row.reopen_chat(&chat) {
                go(state, slot);
                keys_after_pick(ui, state);
            }
        }
    }
}

/// A tab was picked: Enter opens its chat then, as after a click in the list.
fn keys_after_pick(ui: &Ui, state: &mut DeckUi) {
    let to_list = matches!(
        state.news.tab,
        TopTab::Chats | TopTab::Inbox | TopTab::Projects
    );
    page::keys::go(ui, state, !to_list);
}

/// What the right part shows, if a tab can show it: not a project that was
/// opened on the Tasks tab, and no chat that is gone.
fn shown(state: &DeckUi) -> Option<Of> {
    let of = if projects::page::is_on(state) {
        Of::Space(projects::page::key(state)?)
    } else if walk::is_from_tab(state) {
        return None;
    } else {
        Of::Chat(state.page.chat.clone()?)
    };
    is_there(state, &of).then_some(of)
}

fn is_there(state: &DeckUi, of: &Of) -> bool {
    match of {
        Of::Chat(id) => is_listed(state, id) || page::away(state, id).is_some(),
        Of::Space(key) => projects::find(state, key).is_some(),
    }
}

/// A chat of this PC that is in the list: only that can have a tab that
/// stays. The page of a chat on a server says no more than where it runs.
pub fn is_listed(state: &DeckUi, id: &str) -> bool {
    state.chats.iter().any(|chat| chat.id == id)
}

/// Turns the tabs to what the right part shows, and the page to the tab.
fn follow(ui: &Ui, state: &mut DeckUi) {
    page::take_pick(ui, state);
    drop_gone(ui, state);
    let now = shown(state);
    let picked = state.chat_tabs.row.picked();
    if now.as_ref() == picked.map(|tab| &tab.of) {
        return;
    }
    remember(state, ui.input(|i| i.time));
    let Some(of) = now else {
        state.chat_tabs.row.unpick();
        return;
    };
    let row = &mut state.chat_tabs.row;
    if let Some(slot) = row.find(&of) {
        row.pick(slot);
        put_page(state, slot);
        return;
    }
    let went_on = row.show(of, state.page.page);
    match row.picked().map(|tab| (tab.slot, tab.place.own)) {
        // The user did something on the page of this chat before.
        Some((slot, true)) => put_page(state, slot),
        _ if !went_on => state.page.walk.put(None),
        _ => {}
    }
}

/// The page is where the user left it in this tab.
fn put_page(state: &mut DeckUi, slot: u64) {
    if let Some(tab) = state.chat_tabs.row.get_mut(slot) {
        tab.place.on = None;
        state.page.page = tab.place.page;
        state.page.walk.put(tab.place.walk.as_ref());
    }
}

/// Another chat shows from now on. The one before counts as shown when it
/// rested there, not when an arrow key only passed it.
fn remember(state: &mut DeckUi, now: f64) {
    let tabs = &mut state.chat_tabs;
    let rested = now - std::mem::replace(&mut tabs.since, now) >= page::RESTS;
    let Some(Of::Chat(id)) = tabs.row.picked().map(|tab| tab.of.clone()) else {
        return;
    };
    if rested {
        tabs.left.retain(|left| *left != id);
        tabs.left.insert(0, id);
        tabs.left.truncate(LEFT);
    }
}

/// The chat the right part shows now.
pub fn shown_now(state: &DeckUi) -> Option<&str> {
    let tab = state.chat_tabs.row.picked().filter(|_| state.page.shown)?;
    match &tab.of {
        Of::Chat(id) => Some(id),
        Of::Space(_) => None,
    }
}

/// The chats in the order they were used, the last one first: the one that
/// shows now, those shown before it, then the other tabs by Ctrl+Tab's order.
pub fn used(state: &DeckUi) -> Vec<String> {
    let tabs = &state.chat_tabs;
    let round = tabs
        .row
        .round()
        .iter()
        .filter_map(|slot| tabs.row.get(*slot));
    let round = round.filter_map(|tab| match &tab.of {
        Of::Chat(id) => Some(id.as_str()),
        Of::Space(_) => None,
    });
    let mut used: Vec<String> = Vec::new();
    let left = tabs.left.iter().map(String::as_str);
    for id in shown_now(state).into_iter().chain(left).chain(round) {
        if !used.iter().any(|one| one == id) {
            used.push(id.to_string());
        }
    }
    used
}

/// Whether the chat has a tab, the preview too.
pub fn has_tab(state: &DeckUi, id: &str) -> bool {
    let mut all = state.chat_tabs.row.all();
    all.any(|tab| matches!(&tab.of, Of::Chat(of) if of == id))
}

/// Shows a chat of this PC in its tab, else in the preview, also one the list
/// has no row for. Nothing in the list is unfolded, unhidden or added.
pub fn show_chat(state: &mut DeckUi, id: &str) {
    state.selected = Some(row_of(state, id));
    state.scroll_to_selected = true;
    state.page.walk.follow_chat();
}

/// After the page was drawn: what the picked tab remembers.
fn after(state: &mut DeckUi) {
    let on = page::on(state);
    let page = state.page.page;
    let now = shown(state);
    let row = &mut state.chat_tabs.row;
    let Some(slot) = row.picked().map(|tab| tab.slot) else {
        return;
    };
    let mut turned = false;
    if let Some(tab) = row.get_mut(slot) {
        if now.as_ref() != Some(&tab.of) {
            return;
        }
        let place = &mut tab.place;
        turned = place.page != page;
        let chosen = turned && place.on.is_some_and(|before| before != on);
        place.own |= chosen;
        place.page = page;
        place.on = Some(on);
        if on == page::Page::Tasks {
            let moved = state.page.walk.note_place(&mut place.walk);
            place.own |= moved;
            turned |= moved;
        }
    }
    if turned {
        row.rev += 1;
    }
}

/// Closes the tabs whose chat was archived or deleted, also those closed
/// lately.
fn drop_gone(ui: &Ui, state: &mut DeckUi) {
    let row = &state.chat_tabs.row;
    if state.chats.is_empty() || row.is_empty() && !row.can_reopen() {
        return;
    }
    let now = ui.input(|i| i.time);
    let mut waits = false;
    let mut gone = Vec::new();
    let late = |since: Option<f64>| since.is_some_and(|since| now - since > COMES_S);
    let is_late = late(state.chat_tabs.waits);
    let there: Vec<(u64, bool, bool)> = state
        .chat_tabs
        .row
        .all()
        .map(|tab| (tab.slot, tab.known, is_there(state, &tab.of)))
        .collect();
    for (slot, known, there) in there {
        if there {
            if let Some(tab) = state.chat_tabs.row.get_mut(slot).filter(|_| !known) {
                tab.known = true;
            }
        } else if known || is_late {
            gone.push(slot);
        } else {
            waits = true;
        }
    }
    waits |= drop_closed(state, is_late);
    let since = state.chat_tabs.waits.filter(|_| waits);
    state.chat_tabs.waits = since.or(waits.then_some(now));
    if gone.is_empty() {
        return;
    }
    let picked = state.chat_tabs.slot();
    for slot in &gone {
        state.chat_tabs.row.drop_gone(*slot);
    }
    if gone.contains(&picked) {
        go_back(state);
    }
}

/// The same for the tabs closed lately; whether one waits for its chat.
fn drop_closed(state: &mut DeckUi, is_late: bool) -> bool {
    let mut waits = false;
    let mut gone = Vec::new();
    let chats = &state.chats;
    for closed in state.chat_tabs.row.memory.closed_mut() {
        if chats.iter().any(|chat| chat.id == closed.chat) {
            closed.known = true;
        } else if closed.known || is_late {
            gone.push(closed.chat.clone());
        } else {
            waits = true;
        }
    }
    let row = &mut state.chat_tabs.row;
    for chat in gone {
        row.memory.forget(&chat);
        row.rev += 1;
    }
    waits
}

/// Picks a tab: the row of its chat is picked, and the rest follows it.
fn go(state: &mut DeckUi, slot: u64) {
    let Some(of) = state.chat_tabs.row.get(slot).map(|tab| tab.of.clone()) else {
        return;
    };
    let pick = match &of {
        Of::Space(key) => Pick::Space(key.clone()),
        Of::Chat(id) => return show_chat(state, id),
    };
    state.selected = Some(pick);
    state.scroll_to_selected = true;
    // A project opened on the Tasks tab does not stay in front of it.
    state.page.walk.follow_chat();
}

/// The row of the chat. A sub-session that is not in Fleet has one of its
/// own kind.
fn row_of(state: &DeckUi, id: &str) -> Pick {
    let own = Pick::Chat(id.to_string());
    let lines = &state.cache.lines;
    let listed = |line: &Line| matches!(line, Line::Chat(chat) if chat.chat.id == id);
    if lines.iter().any(listed) {
        return own;
    }
    let sub = lines.iter().filter_map(family::pick_of);
    let mut sub = sub.filter(|pick| matches!(pick, Pick::Sub { id: of, .. } if of == id));
    sub.next().unwrap_or(own)
}

/// After the picked tab went: the one used before it, else nothing.
fn go_back(state: &mut DeckUi) {
    if let Some(slot) = state.chat_tabs.row.round().first().copied() {
        go(state, slot);
        return;
    }
    state.selected = None;
    state.page.walk.follow_chat();
    page::show_nothing(state);
}

/// Closes these tabs. When the picked one is among them, `then` is picked if
/// it is still there, else the tab used last.
fn close(state: &mut DeckUi, slots: &[u64], then: u64) {
    let picked = state.chat_tabs.slot();
    for slot in slots {
        state.chat_tabs.row.close(*slot);
    }
    if !slots.contains(&picked) {
        return;
    }
    if state.chat_tabs.row.get(then).is_some() {
        go(state, then);
    } else {
        go_back(state);
    }
}

/// Ctrl+W: closes the picked tab. While the right part shows something that
/// is no tab, it goes back to the tab used last. False when there is no tab.
fn close_shown(state: &mut DeckUi) -> bool {
    if state.chat_tabs.row.is_empty() {
        return false;
    }
    match state.chat_tabs.slot() {
        0 => go_back(state),
        slot => close(state, &[slot], slot),
    }
    true
}

fn reopen(state: &mut DeckUi) {
    let mut row = std::mem::take(&mut state.chat_tabs.row);
    let slot = row.reopen(|id| is_listed(state, id));
    state.chat_tabs.row = row;
    if let Some(slot) = slot {
        go(state, slot);
    }
}

/// The preview stays from now on, when its chat can.
fn keep_slot(state: &mut DeckUi, slot: u64) -> bool {
    let of = state.chat_tabs.row.get(slot).map(|tab| tab.of.clone());
    can_stay(state, of.as_ref()) && state.chat_tabs.row.keep(slot)
}

fn can_stay(state: &DeckUi, of: Option<&Of>) -> bool {
    matches!(of, Some(Of::Chat(id)) if is_listed(state, id))
}

/// Pins a tab, or takes its pin off.
fn turn_pin(state: &mut DeckUi, slot: u64) {
    let tab = state.chat_tabs.row.get(slot);
    let Some((of, pinned)) = tab.map(|tab| (tab.of.clone(), tab.pinned)) else {
        return;
    };
    if pinned {
        state.chat_tabs.row.unpin(slot);
    } else if can_stay(state, Some(&of)) {
        state.chat_tabs.row.pin(slot);
    }
}

/// The user worked on the page: a ticked step, a note. The chat goes on here
/// when it shows again, also when another one took its preview.
pub fn worked(state: &mut DeckUi) {
    let slot = state.chat_tabs.slot();
    let tab = state.chat_tabs.row.get_mut(slot);
    if let Some(tab) = tab.filter(|_| state.page.shown) {
        tab.place.own = true;
    }
}

/// Opens a chat of the list in a tab that stays, and shows it. Not without
/// the right part.
pub fn open_to_stay(state: &mut DeckUi, id: &str) {
    if !state.page.shown || !is_listed(state, id) {
        return;
    }
    let page = state.page.page;
    let slot = state.chat_tabs.row.open(Of::Chat(id.to_string()), page);
    go(state, slot);
}

/// The key T in the list: the picked chat gets a tab that stays.
pub fn stay_picked(state: &mut DeckUi) {
    if let Some(Pick::Chat(id) | Pick::Sub { id, .. }) = state.selected.clone() {
        open_to_stay(state, &id);
    }
}

/// What the picked tab shows, when it is the picked line too. The list may
/// not show that line: it is in a folded group, or filtered out.
pub fn picked_tab(state: &DeckUi) -> Option<Of> {
    let tab = state.chat_tabs.row.picked().filter(|_| state.page.shown)?;
    let is_picked = match (&tab.of, &state.selected) {
        (Of::Chat(of), Some(Pick::Chat(id) | Pick::Sub { id, .. })) => of == id,
        (Of::Space(of), Some(Pick::Space(key))) => of == key,
        _ => false,
    };
    is_picked.then(|| tab.of.clone())
}

pub fn open_in_app(state: &DeckUi, of: &Of, to_host: &HostChannel) {
    match of {
        Of::Chat(id) => {
            if let Some(chat) = state.chats.iter().find(|chat| chat.id == *id) {
                keep::open(chat, to_host);
            }
        }
        Of::Space(key) => {
            if let Some(line) = projects::find(state, key) {
                projects::open(&line);
            }
        }
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_act: Act {
        Act::Pick(_) => to::no(to::LOOKS),
        Act::Close(_) | Act::CloseMany(..) => to::row("tabs.close"),
        Act::Keep(_) | Act::Reopen | Act::Back(_) => to::row("tabs.open"),
        Act::Pin(_) => to::row("tabs.pin"),
        Act::Open(_) => to::row("chats.open"),
    }
}
