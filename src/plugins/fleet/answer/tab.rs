//! The Waits for you tab while WinCraft holds a question or an approval:
//! the chat's row unfolds to the answer controls (`panel`) right under
//! it. A held chat Fleet does not list gets its panel at the top,
//! under its name. The rows are the list's own (`list::rows_of`).

use egui::{RichText, Ui};

use super::form::Done;
use super::held::{End, Handle, Held};
use super::panel;
use super::IN_APP_BUTTON;
use crate::core::claude_hold::Reply;
use crate::core::clock;
use crate::core::ui_bridge::HostChannel;
use crate::plugins::fleet::handled_rows;
use crate::plugins::fleet::keys;
use crate::plugins::fleet::list::{rows_of, LIST_BOTTOM_PAD, LIST_TOP_PAD};
use crate::plugins::fleet::model::Line;
use crate::plugins::fleet::rows::Look;
use crate::plugins::fleet::window::{DeckUi, Pick};
use crate::plugins::fleet::{keep, open_app};

/// Draws the tab with the held questions unfolded. Returns false, and
/// draws nothing, when nothing is held.
pub fn show(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) -> bool {
    let board = state.answers.clone();
    let now_open = || -> Vec<Held> {
        board
            .lock()
            .map(|board| board.open().cloned().collect())
            .unwrap_or_default()
    };
    let mut open = now_open();
    let keyed = keyed_panel(ui, &open, state);
    if chord(ui, keyed.is_some()) && IN_APP_BUTTON {
        if let Some(id) = keyed.as_deref() {
            answer(lines, &board, id, Done::Reply(Reply::PASS), to_host);
            open = now_open();
        }
    }
    if open.is_empty() {
        state.answer_typing = false;
        state.answer_focus = None;
        return false;
    }
    let listed = |held: &Held| {
        lines
            .iter()
            .any(|line| matches!(line, Line::Chat(c) if held.shows(&c.chat.id)))
    };
    let mut typing = false;
    let mut focus = None;
    let mut draw = |ui: &mut Ui, id: &str| {
        let keyed = keyed.as_deref() == Some(id);
        let drawn = unfold(ui, &board, id, look, keyed);
        typing |= drawn.typing;
        if drawn.focused {
            focus = Some(id.to_string());
        }
        if let Some(done) = drawn.done {
            answer(lines, &board, id, done, to_host);
        }
    };
    let shown = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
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
                draw(ui, &held.id);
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
                draw(ui, &held.id);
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
    super::super::sizes::scrolled(ui, shown);
    state.answer_typing = typing;
    state.answer_focus = focus;
    true
}

/// The held panel Ctrl+Enter is for: the one whose control has the
/// keyboard, else the one under the picked row.
fn keyed_panel(ui: &Ui, open: &[Held], state: &DeckUi) -> Option<String> {
    if !state.answer_typing && keys::busy(ui, state, false) {
        return None;
    }
    let focused = state.answer_focus.as_deref();
    if let Some(held) = open.iter().find(|held| focused == Some(held.id.as_str())) {
        return Some(held.id.clone());
    }
    if ui.ctx().text_edit_focused() || state.page.focused {
        return None;
    }
    let Some(Pick::Chat(picked)) = &state.selected else {
        return None;
    };
    let held = open.iter().find(|held| held.shows(picked))?;
    Some(held.id.clone())
}

/// Takes Ctrl+Enter (not with Shift) out of this frame's keys, so that no control and no
/// row acts on it too; true when it was pressed. A held key counts once:
/// its repeats are taken also when no panel is for it.
fn chord(ui: &Ui, keyed: bool) -> bool {
    ui.input_mut(|input| {
        let mut pressed = false;
        input.events.retain(|event| match event {
            egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                repeat,
                modifiers,
                ..
            } if modifiers.command && !modifiers.shift => {
                pressed |= keyed && !repeat;
                !(keyed || *repeat)
            }
            _ => true,
        });
        pressed
    })
}

/// An answer from a panel goes to the hook. "Answer in the app" also
/// opens the chat, as the card's does.
fn answer(lines: &[Line], board: &Handle, id: &str, done: Done, to_host: &HostChannel) {
    let held = {
        let Ok(mut board) = board.lock() else {
            return;
        };
        let held = board.get(id).cloned();
        if board.finish(id, done, clock::now_ms()) != Some(End::InApp) {
            return;
        }
        held
    };
    let Some(held) = held else {
        return;
    };
    let line = lines.iter().find_map(|line| match line {
        Line::Chat(c) if held.shows(&c.chat.id) => Some(c),
        _ => None,
    });
    match (line, held.chat.as_deref()) {
        (Some(line), _) => keep::open(&line.chat, to_host),
        (None, Some(chat)) => open_app::open_without_window(chat, held.headline_parts().0),
        (None, None) => {}
    }
}

/// One held question's panel.
fn unfold(ui: &mut Ui, board: &Handle, id: &str, look: &Look, keyed: bool) -> panel::Drawn {
    let Ok(mut board) = board.lock() else {
        return panel::Drawn::default();
    };
    let now = clock::now_ms();
    let Some(held) = board.get_mut(id).filter(|held| held.end.is_none()) else {
        return panel::Drawn::default();
    };
    panel::show(ui, held, look.tokens, now, keyed)
}
