//! The Inbox while WinCraft holds a question or an approval: the chat's row
//! unfolds to the answer controls (`panel`) right under it. A held chat Fleet
//! does not list gets its panel at the top, under its name. The rows are drawn
//! by `inbox::draw`.

use egui::{RichText, Ui};

use super::form::Done;
use super::held::{End, Handle, Held};
use super::panel;
use super::IN_APP_BUTTON;
use crate::core::claude_hold::Reply;
use crate::core::clock;
use crate::core::ui_bridge::HostChannel;
use crate::plugins::fleet::keys;
use crate::plugins::fleet::list::LIST_TOP_PAD;
use crate::plugins::fleet::model::Line;
use crate::plugins::fleet::rows::Look;
use crate::plugins::fleet::window::{DeckUi, Pick};
use crate::plugins::fleet::{keep, open_app};

/// The panels of one frame of the tab.
pub struct Panels {
    board: Handle,
    open: Vec<Held>,
    keyed: Option<String>,
    /// The space between lines before the rows took it away.
    spacing: f32,
    typing: bool,
    focus: Option<String>,
}

fn open_now(board: &Handle) -> Vec<Held> {
    board
        .lock()
        .map(|board| board.open().cloned().collect())
        .unwrap_or_default()
}

impl Panels {
    /// What is held now and shows on the tab, after Ctrl+Enter was done. `lines`: the rows of the
    /// tab.
    pub fn begin(ui: &Ui, lines: &[Line], state: &DeckUi, to_host: &HostChannel) -> Panels {
        let board = state.answers.clone();
        let shown = |board: &Handle| {
            let mut open = open_now(board);
            open.retain(|held| state.inbox.shows_held(&held.id));
            open
        };
        let mut open = shown(&board);
        let keyed = keyed_panel(ui, &open, state);
        if chord(ui, keyed.is_some()) && IN_APP_BUTTON {
            if let Some(id) = keyed.as_deref() {
                answer(lines, &board, id, Done::Reply(Reply::PASS), to_host);
                open = shown(&board);
            }
        }
        Panels {
            board,
            open,
            keyed,
            spacing: ui.spacing().item_spacing.y,
            typing: false,
            focus: None,
        }
    }

    pub fn any(&self) -> bool {
        !self.open.is_empty()
    }

    /// Whether a question or an approval of this chat is held.
    pub fn has(&self, chat: &str) -> bool {
        self.open.iter().any(|held| held.shows(chat))
    }

    /// The panels of the held chats that are not `listed`, under their names.
    pub fn loose(
        &mut self,
        ui: &mut Ui,
        lines: &[Line],
        look: &Look,
        to_host: &HostChannel,
        listed: impl Fn(&Held) -> bool,
    ) {
        let loose = self.open.iter().filter(|held| !listed(held));
        let loose: Vec<(String, String)> = loose
            .map(|held| (held.id.clone(), held.headline()))
            .collect();
        for (id, name) in loose {
            ui.add_space(LIST_TOP_PAD);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(name)
                        .size(13.0)
                        .strong()
                        .color(look.tokens.text_primary),
                );
            });
            self.draw(ui, &id, lines, look, to_host);
        }
    }

    /// The panel under the row of a chat.
    pub fn under(
        &mut self,
        ui: &mut Ui,
        chat: &str,
        lines: &[Line],
        look: &Look,
        to_host: &HostChannel,
    ) {
        let held = self.open.iter().find(|held| held.shows(chat));
        if let Some(id) = held.map(|held| held.id.clone()) {
            self.draw(ui, &id, lines, look, to_host);
        }
    }

    fn draw(&mut self, ui: &mut Ui, id: &str, lines: &[Line], look: &Look, to_host: &HostChannel) {
        let keyed = self.keyed.as_deref() == Some(id);
        let rows = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, self.spacing);
        let drawn = unfold(ui, &self.board, id, look, keyed);
        ui.spacing_mut().item_spacing.y = rows;
        self.typing |= drawn.typing;
        if drawn.focused {
            self.focus = Some(id.to_string());
        }
        if let Some(done) = drawn.done {
            answer(lines, &self.board, id, done, to_host);
        }
    }

    pub fn end(self, state: &mut DeckUi) {
        state.answer_typing = self.typing;
        state.answer_focus = self.focus;
    }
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
