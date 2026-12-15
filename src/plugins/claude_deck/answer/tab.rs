//! The Waits for you tab while WinCraft holds a question or an approval:
//! the chat's row unfolds to the answer controls (`panel`) right under
//! it. A held chat ClaudeDeck does not list gets its panel at the top,
//! under its name. The rows are the list's own (`list::rows_of`).

use std::sync::Arc;

use egui::{RichText, Ui};

use super::held::{Handle, Held};
use super::panel;
use crate::core::clock;
use crate::core::ui_bridge::HostChannel;
use crate::plugins::claude_deck::handled_rows;
use crate::plugins::claude_deck::list::{rows_of, LIST_BOTTOM_PAD, LIST_TOP_PAD};
use crate::plugins::claude_deck::model::Line;
use crate::plugins::claude_deck::rows::Look;
use crate::plugins::claude_deck::window::DeckUi;

/// Draws the tab with the held questions unfolded. Returns false, and
/// draws nothing, when nothing is held.
pub fn show(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) -> bool {
    let board = Arc::clone(&state.answers);
    let open: Vec<Held> = board
        .lock()
        .map(|board| board.open().cloned().collect())
        .unwrap_or_default();
    if open.is_empty() {
        state.answer_typing = false;
        return false;
    }
    let listed = |held: &Held| {
        lines
            .iter()
            .any(|line| matches!(line, Line::Chat(c) if held.shows(&c.chat.id)))
    };
    let mut typing = false;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            state.digit_rows.clear();
            let mut menu_found = false;
            for held in open.iter().filter(|held| !listed(held)) {
                ui.add_space(LIST_TOP_PAD);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(held.headline())
                            .size(13.0)
                            .strong()
                            .color(look.tokens.text_primary),
                    );
                });
                typing |= unfold(ui, &board, &held.id, look);
            }
            let mut start = 0;
            for (at, line) in lines.iter().enumerate() {
                let Line::Chat(c) = line else {
                    continue;
                };
                let Some(held) = open.iter().find(|held| held.shows(&c.chat.id)) else {
                    continue;
                };
                let top = if start == 0 { LIST_TOP_PAD } else { 0.0 };
                menu_found |= rows_of(ui, &lines[start..=at], look, state, to_host, (top, 0.0)).0;
                typing |= unfold(ui, &board, &held.id, look);
                start = at + 1;
            }
            if start < lines.len() {
                let top = if start == 0 { LIST_TOP_PAD } else { 0.0 };
                let pads = (top, LIST_BOTTOM_PAD);
                menu_found |= rows_of(ui, &lines[start..], look, state, to_host, pads).0;
            }
            menu_found |= handled_rows::show(ui, look, state, to_host);
            if !menu_found {
                state.menu_for = None;
            }
        });
    state.answer_typing = typing;
    true
}

/// One held question's panel; an answer goes to the hook. Returns whether
/// its "Other" field has the keyboard.
fn unfold(ui: &mut Ui, board: &Handle, id: &str, look: &Look) -> bool {
    let Ok(mut board) = board.lock() else {
        return false;
    };
    let now = clock::now_ms();
    let Some(held) = board.get_mut(id).filter(|held| held.end.is_none()) else {
        return false;
    };
    let drawn = panel::show(ui, held, look.tokens, now);
    if let Some(done) = drawn.done {
        board.finish(id, done, now);
    }
    drawn.typing
}
