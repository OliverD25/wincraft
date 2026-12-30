//! The keyboard while the list of sub-sessions has it. Left or Esc goes back
//! to the chat in the list, and a digit goes to the chat with that Quick
//! access number there. Everything else is what the list of chats does with
//! a key (`keys`): Up, Down, Home and End, the Enter keys, N, K, T, H, F2,
//! Ctrl+C and the menu key.

use egui::{Key, Ui};

use crate::core::quick_pins;
use crate::core::ui_bridge::HostChannel;

use super::super::keys::{self, hide_pressed, picks, quick_chat, Asked};
use super::super::model::Line;
use super::super::page;
use super::super::select::NUMBER_KEYS;
use super::super::window::DeckUi;

/// The keys of one frame; `lines` are those of the list of chats.
pub fn keys(
    ui: &Ui,
    lines: &[Line],
    state: &mut DeckUi,
    to_host: &HostChannel,
    menu_was_open: bool,
) -> Asked {
    let Some(family) = super::drawn(state) else {
        page::keys::go(ui, state, false);
        return Asked::default();
    };
    // The Esc that ended a rename or a note is not this list's.
    let busy = keys::busy(ui, state, menu_was_open) || state.renamed;
    if !busy {
        if ui.input(|i| hide_pressed(&i.events)) {
            return Asked {
                hide: true,
                ..Asked::default()
            };
        }
        let plain = |key: Key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
        if plain(Key::Escape) || plain(Key::ArrowLeft) {
            super::leave(ui, state);
            return Asked::default();
        }
        let digit = NUMBER_KEYS.iter().position(|key| plain(*key));
        if let Some(digit) = digit {
            let held = quick_pins::held().unwrap_or_default();
            if let Some(pick) = quick_chat(digit, &held, &picks(lines)) {
                state.selected = Some(pick);
                state.scroll_to_selected = true;
                page::keys::go(ui, state, false);
            }
            return Asked::default();
        }
    }
    keys::keys(ui, &family.rows, state, to_host, menu_was_open, false)
}
