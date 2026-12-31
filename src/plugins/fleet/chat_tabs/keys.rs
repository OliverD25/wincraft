//! The keys of the open tabs. Ctrl+Tab goes to the tab used before and
//! Ctrl+Shift+Tab the other way round: a quick press switches when Ctrl is
//! let go, and while Ctrl stays down a list shows (`list`), in which each
//! Tab goes one on. Esc and a window that loses the keyboard close it
//! without a switch. Ctrl+W closes the picked tab, Ctrl+Shift+T opens the
//! one closed last again, Ctrl+Shift+PgUp and PgDn move the picked one,
//! Ctrl+Shift+P pins it, Ctrl+Shift+A opens the list of all tabs and of those
//! closed lately, and Shift+F10 opens its menu while the right part has the keyboard, or that
//! of the file the keys are on (`page::walk`). T in the list is in `keys`.
//!
//! They are read and taken before anything is drawn, so no other part of the
//! window sees them. None acts without the right part.

use std::time::Duration;

use egui::{Event, Key, Modifiers, Ui};

use crate::core::clock;

use super::super::keys;
use super::super::page::{self, Page};
use super::super::window::DeckUi;

/// Ctrl is held for this long before the list shows, in seconds.
pub const SHOWS_S: f64 = 0.15;

/// Ctrl+Tab was pressed and Ctrl is still down.
pub struct Switch {
    /// The tabs when it was pressed, the one used last first.
    pub order: Vec<u64>,
    pub at: usize,
    since: f64,
    /// The list shows.
    pub shows: bool,
}

impl Switch {
    pub fn stands(&self) -> (usize, bool) {
        (self.at, self.shows)
    }

    fn step(&mut self, back: bool) {
        self.at = next(self.at, self.order.len(), back);
    }
}

/// The place after `at`, or before it, round at the ends.
fn next(at: usize, count: usize, back: bool) -> usize {
    let count = count.max(1);
    (if back { at + count - 1 } else { at + 1 }) % count
}

/// A key that went down, and whether it is held down.
fn down(event: &Event) -> Option<(Key, Modifiers, bool)> {
    match event {
        Event::Key {
            key,
            pressed: true,
            repeat,
            modifiers,
            ..
        } => Some((*key, *modifiers, *repeat)),
        _ => None,
    }
}

/// Ctrl+Tab (Some(false)) or Ctrl+Shift+Tab (Some(true)).
fn turns(event: &Event) -> Option<bool> {
    let (key, held, _) = down(event)?;
    let ctrl = held.ctrl || held.command;
    (key == Key::Tab && ctrl && !held.alt).then_some(held.shift)
}

enum Asks {
    Close,
    Reopen,
    Move(bool),
    Pin,
    List,
    Nothing,
}

/// What else a key asks; a key held down closes one tab and not all.
fn asks(event: &Event, has_tabs: bool) -> Option<Asks> {
    let (key, held, repeat) = down(event)?;
    if !(held.ctrl || held.command) || held.alt {
        return None;
    }
    match (key, held.shift) {
        (Key::W, false) if repeat => Some(Asks::Nothing),
        (Key::W, false) => has_tabs.then_some(Asks::Close),
        (Key::T, true) if repeat => Some(Asks::Nothing),
        (Key::T, true) => Some(Asks::Reopen),
        (Key::P | Key::A, true) if repeat => Some(Asks::Nothing),
        (Key::P, true) => has_tabs.then_some(Asks::Pin),
        (Key::A, true) => has_tabs.then_some(Asks::List),
        (Key::PageUp, true) => Some(Asks::Move(false)),
        (Key::PageDown, true) => Some(Asks::Move(true)),
        _ => None,
    }
}

/// The keys of one frame, before it is drawn. Not called in mini mode.
pub fn frame(ui: &Ui, state: &mut DeckUi) {
    if !state.page.shown {
        state.chat_tabs.let_go();
        return;
    }
    if state.chat_tabs.switch.is_some() {
        return hold(ui, state);
    }
    if keys::busy(ui, state, false) {
        return;
    }
    let has_tabs = !state.chat_tabs.row.is_empty();
    let is_ours = |event: &Event| turns(event).is_some() || asks(event, has_tabs).is_some();
    let ours: Vec<Event> = ui.input(|i| i.events.iter().filter(|e| is_ours(e)).cloned().collect());
    if !ours.is_empty() {
        ui.input_mut(|i| i.events.retain(|event| !is_ours(event)));
    }
    for event in &ours {
        if let Some(back) = turns(event) {
            begin(ui, state, back);
        } else {
            act(state, asks(event, has_tabs));
        }
    }
    if state.chat_tabs.switch.is_some() {
        hold(ui, state);
    } else if state.page.focused && has_tabs && keys::menu_pressed(ui, state) {
        let on_file =
            page::on(state) == Page::Tasks && page::walk::keys::file_menu(state, clock::now_ms());
        if on_file {
            return;
        }
        state.chat_tabs.menu_for = Some(state.chat_tabs.slot()).filter(|slot| *slot != 0);
    }
}

fn act(state: &mut DeckUi, asks: Option<Asks>) {
    match asks {
        Some(Asks::Close) => {
            super::close_shown(state);
        }
        Some(Asks::Reopen) => super::reopen(state),
        Some(Asks::Move(right)) => {
            let slot = state.chat_tabs.slot();
            super::keep_slot(state, slot);
            state.chat_tabs.row.step(slot, right);
        }
        Some(Asks::Pin) => {
            let slot = state.chat_tabs.slot();
            super::turn_pin(state, slot);
        }
        Some(Asks::List) => state.chat_tabs.list_asked = true,
        Some(Asks::Nothing) | None => {}
    }
}

/// The first press marks the tab used before the picked one, or while the
/// right part shows something that is no tab, the one used last. A second
/// press in the same frame goes one on.
fn begin(ui: &Ui, state: &mut DeckUi, back: bool) {
    let tabs = &mut state.chat_tabs;
    if let Some(switch) = &mut tabs.switch {
        switch.step(back);
        return;
    }
    let order = tabs.row.round().to_vec();
    if order.is_empty() {
        return;
    }
    let on_a_tab = tabs.row.picked().is_some();
    let at = match (on_a_tab, back) {
        (true, _) => next(0, order.len(), back),
        (false, false) => 0,
        (false, true) => order.len() - 1,
    };
    tabs.switch = Some(Switch {
        order,
        at,
        since: ui.input(|i| i.time),
        shows: false,
    });
}

/// While the list is open every key is its own.
fn hold(ui: &Ui, state: &mut DeckUi) {
    let (focused, ctrl, now) = ui.input(|i| {
        let ctrl = i.modifiers.ctrl || i.modifiers.command;
        (i.focused, ctrl, i.time)
    });
    if !focused {
        state.chat_tabs.switch = None;
        return;
    }
    let mut keys = Vec::new();
    ui.input_mut(|i| {
        i.events.retain(|event| {
            let is_key = matches!(event, Event::Key { .. } | Event::Text(_));
            if is_key {
                keys.push(event.clone());
            }
            !is_key
        });
    });
    let Some(switch) = &mut state.chat_tabs.switch else {
        return;
    };
    for event in &keys {
        if let Some(back) = turns(event) {
            switch.step(back);
            switch.shows = true;
        } else if matches!(down(event), Some((Key::Escape, ..))) {
            state.chat_tabs.switch = None;
            return;
        }
    }
    if !ctrl {
        let slot = switch.order.get(switch.at).copied();
        state.chat_tabs.switch = None;
        if let Some(slot) = slot.filter(|slot| *slot != state.chat_tabs.slot()) {
            super::go(state, slot);
        }
        return;
    }
    let left = switch.since + SHOWS_S - now;
    if left <= 0.0 {
        switch.shows = true;
    } else if !switch.shows {
        // One frame when the list is due, and none after it.
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(left));
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_asks: Asks {
        Asks::Close => to::row("tabs.close"),
        Asks::Reopen => to::row("tabs.open"),
        Asks::Move(_) => to::row("tabs.move"),
        Asks::Pin => to::row("tabs.pin"),
        Asks::List => to::no(to::LOOKS),
        Asks::Nothing => to::no(to::INSIDE),
    }
}
