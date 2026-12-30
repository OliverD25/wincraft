//! The keyboard while the right part has it (Ctrl+Right or F6). Up and Down go through
//! its controls: the branch, the project's Notion desk, Open the chat
//! (where they start), the tasks and Show all; past the last one Down
//! scrolls on. Home and End go to the first and the last,
//! Page Up and Page Down scroll, Enter or Space presses, and Ctrl+Left or
//! Esc comes back to the list. Left and Right go to the page beside it, and F5 reads the
//! task lists again. Ctrl+1 to Ctrl+4 pick a page from anywhere in the
//! window. Ctrl+W, Ctrl+M and Ctrl+, do what they do in the list. The
//! pages Tasks, Sessions and Roadmap have keys of their own (`walk::keys`,
//! `family::keys`, `roadmap::keys`).

use egui::{Key, Ui};

use crate::core::ui_bridge::HostChannel;

use super::super::enter;
use super::super::family;
use super::super::keys::{hide_pressed, step, Asked};
use super::super::parts;
use super::super::projects;
use super::super::roadmap;
use super::super::window::DeckUi;
use super::{is_missing, on, pages, walk, Control, Page};

/// How far a key scrolls, in points.
pub(in crate::plugins::fleet) const LINE: f32 = 80.0;
pub(in crate::plugins::fleet) const SCREEN: f32 = 400.0;
/// The window is made wider for the right part within this, in seconds.
const COMES_S: f64 = 2.0;

/// Gives the keyboard to the right part, or back to the list.
pub fn go(ui: &Ui, state: &mut DeckUi, to_page: bool) {
    if !to_page {
        parts::to_list(state);
        // The search box had it before.
        state.find.focus = state.find.open;
        return;
    }
    state.subs.focused = false;
    let page = &mut state.page;
    page.focused = true;
    // The search box, or a button Tab went to, would take the keys too.
    ui.memory_mut(|memory| {
        if let Some(id) = memory.focused() {
            memory.surrender_focus(id);
        }
    });
    if !page
        .control
        .as_ref()
        .is_some_and(|c| page.controls.contains(c))
    {
        let open = page.controls.iter().find(|c| **c == Control::Open);
        page.control = open.or(page.controls.first()).cloned();
    }
    page.scroll_to_control = true;
}

/// The mouse went down in the right part: a page with keys of its own
/// takes the keyboard then, so its keys work right after a click.
pub fn pressed(ui: &Ui, state: &mut DeckUi) {
    if on(state) != Page::Stats && !state.page.focused {
        go(ui, state, true);
    }
}

/// Ctrl+1: the Stats page, and the keyboard goes to the list. Ctrl+2 and
/// the other digits: that page gets the keyboard, and gives both back when
/// it had it. A page that is not there for the chat does nothing.
pub fn turn_by_number(ui: &Ui, state: &mut DeckUi, page: Page) {
    if state.page.shown && is_missing(state, page) {
        return;
    }
    let has = state.page.shown && state.page.focused && on(state) == page;
    let to_page = page != Page::Stats && !has;
    super::turn_to(state, if to_page { page } else { Page::Stats });
    if state.page.shown {
        go(ui, state, to_page);
    } else if to_page {
        state.page.coming = Some(ui.input(|i| i.time));
    }
    ui.ctx().request_repaint();
}

/// The right part shows. It takes the keyboard when Ctrl and a digit asked for it a
/// moment ago.
pub fn arrived(ui: &Ui, state: &mut DeckUi) {
    let now = ui.input(|i| i.time);
    let asked = state.page.coming.take();
    if asked.is_some_and(|at| now - at < COMES_S) {
        go(ui, state, true);
    }
}

/// Left and Right: the page beside this one, when there is one.
pub(super) fn turn(ui: &Ui, state: &mut DeckUi) -> bool {
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
    let (left, right) = (pressed(Key::ArrowLeft), pressed(Key::ArrowRight));
    let pages: Vec<Page> = pages(state).map(|(page, ..)| page).collect();
    let shown = on(state);
    let at = pages.iter().position(|page| *page == shown);
    let Some(at) = at.filter(|_| left || right) else {
        return false;
    };
    let next = if left {
        at.checked_sub(1)
    } else {
        Some(at + 1)
    };
    let Some(page) = next.and_then(|at| pages.get(at)) else {
        return false;
    };
    super::turn_to(state, *page);
    ui.ctx().request_repaint();
    true
}

pub fn keys(ui: &Ui, state: &mut DeckUi, to_host: &HostChannel, now: u64) -> Asked {
    if projects::page::is_on(state) {
        return projects::page::keys(ui, state);
    }
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key));
    let page = on(state);
    if pressed(Key::Escape) && page != Page::Tasks {
        go(ui, state, false);
        return Asked::default();
    }
    let ctrl = ui.input(|i| i.modifiers.command);
    let asked = Asked {
        give_back: false,
        mini: ctrl && pressed(Key::M),
        quick: ctrl && pressed(Key::Comma),
        hide: ui.input(|i| hide_pressed(&i.events)),
    };
    enter::on_page(ui, state, to_host);
    if page == Page::Tasks {
        walk::keys::keys(ui, state, to_host, now, false);
        return asked;
    }
    if turn(ui, state) {
        return asked;
    }
    if page == Page::Roadmap {
        roadmap::keys::keys(ui, state, to_host);
        return asked;
    }
    if page == Page::Sessions {
        family::keys::keys(ui, state, to_host);
        return asked;
    }
    if pressed(Key::F5) {
        state.tasks.read_now();
        ui.ctx().request_repaint();
    }
    let plain = ui.input(|i| i.modifiers.is_none());
    let page = &mut state.page;
    let (up, down) = (pressed(Key::ArrowUp), pressed(Key::ArrowDown));
    let next = if up || down {
        step(&page.controls, page.control.as_ref(), up)
    } else if pressed(Key::Home) {
        page.controls.first().cloned()
    } else if pressed(Key::End) {
        page.controls.last().cloned()
    } else {
        None
    };
    if plain && pressed(Key::PageDown) {
        page.scroll += SCREEN;
    }
    if plain && pressed(Key::PageUp) {
        page.scroll -= SCREEN;
    }
    if (up || down) && next == page.control {
        // Nothing more to go to: on to what is only read.
        page.scroll += if down { LINE } else { -LINE };
    } else if next.is_some() {
        page.control = next;
        page.scroll_to_control = true;
    }
    if enter::fresh(ui) || pressed(Key::Space) {
        if let Some(control) = page.control.clone().filter(|c| page.controls.contains(c)) {
            super::press(&control, state, to_host);
        }
    }
    asked
}
