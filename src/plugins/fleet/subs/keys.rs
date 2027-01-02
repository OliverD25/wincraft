//! The keyboard while the sub-sessions at the right have it. Left or Esc goes
//! back to the chat in the list; with small buttons Left and Right go to the
//! button beside first. Space folds them and goes back too. A digit goes to the chat with that Quick
//! access number there. Everything else is what the list of chats does with
//! a key (`keys`): Up, Down, Home and End, the Enter keys, N, K, T, H, F2,
//! Ctrl+C and the menu key.

use egui::{Key, Ui};

use crate::core::quick_pins;
use crate::core::ui_bridge::HostChannel;

use super::super::keys::{self, hide_pressed, picks, Asked};
use super::super::model::Line;
use super::super::page;
use super::super::select::NUMBER_KEYS;
use super::super::window::DeckUi;
use super::{buttons, fold};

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
        let (left, right) = (plain(Key::ArrowLeft), plain(Key::ArrowRight));
        if (left || right) && step_aside(state, right) {
            return Asked::default();
        }
        if plain(Key::Escape) || left {
            super::leave(ui, state);
            return Asked::default();
        }
        let digit = NUMBER_KEYS.iter().position(|key| plain(*key));
        if let Some(digit) = digit {
            let held = quick_pins::held().unwrap_or_default();
            if let Some(pick) = super::quick_pick(state, digit, &held, &picks(lines)) {
                state.selected = Some(pick);
                state.scroll_to_selected = true;
                page::keys::go(ui, state, false);
            }
            return Asked::default();
        }
        if fold::pressed(ui) {
            fold::by_key_at_right(ui, state, &family.main);
            return Asked::default();
        }
    }
    keys::keys(ui, &family.rows, state, to_host, menu_was_open, false)
}

/// Left or Right between the buttons. False where there is none to go to.
fn step_aside(state: &mut DeckUi, right: bool) -> bool {
    let Some(picked) = state.selected.clone() else {
        return false;
    };
    let Some(next) = buttons::beside(&state.subs.spots, &picked, right) else {
        return false;
    };
    state.selected = Some(next);
    state.scroll_to_selected = true;
    state.keyboard = true;
    true
}
