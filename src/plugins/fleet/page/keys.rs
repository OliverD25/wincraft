//! The keyboard while the right part has it (F6). Up and Down go through
//! its controls: Open the chat, the tasks, Show all; past the last one Down
//! scrolls on to the numbers. Home and End go to the first and the last,
//! Page Up and Page Down scroll, Enter or Space presses, and Esc comes back
//! to the list. Ctrl+W, Ctrl+M and Ctrl+, do what they do in the list.

use egui::{Key, Ui};

use crate::core::ui_bridge::HostChannel;

use super::super::keys::{hide_pressed, step, Asked};
use super::super::window::DeckUi;

/// How far a key scrolls, in points.
const LINE: f32 = 80.0;
const SCREEN: f32 = 400.0;

/// Gives the keyboard to the right part, or back to the list.
pub fn go(ui: &Ui, state: &mut DeckUi, to_page: bool) {
    let page = &mut state.page;
    page.focused = to_page;
    if !to_page {
        // The search box had it before.
        state.find.focus = state.find.open;
        return;
    }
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
        page.control = page.controls.first().cloned();
    }
    page.scroll_to_control = true;
}

pub fn keys(ui: &Ui, state: &mut DeckUi, to_host: &HostChannel) -> Asked {
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key));
    if pressed(Key::Escape) {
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
    if pressed(Key::PageDown) {
        page.scroll += SCREEN;
    }
    if pressed(Key::PageUp) {
        page.scroll -= SCREEN;
    }
    if (up || down) && next == page.control {
        // Nothing more to go to: on to what is only read.
        page.scroll += if down { LINE } else { -LINE };
    } else if next.is_some() {
        page.control = next;
        page.scroll_to_control = true;
    }
    if pressed(Key::Enter) || pressed(Key::Space) {
        if let Some(control) = page.control.clone().filter(|c| page.controls.contains(c)) {
            super::press(&control, state, to_host);
        }
    }
    asked
}
