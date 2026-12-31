//! The right-click menu of a tab. Shift+F10 or the Menu key opens it for the
//! picked tab while the right part has the keyboard.

use egui::{Button, Response, Ui};

use super::super::menu::OPEN;
use super::super::menu_keys;
use super::super::window::DeckUi;
use super::face::Face;
use super::rules::Many;
use super::Act;

pub const CLOSE: &str = "Close";
pub const CLOSE_OTHERS: &str = "Close the others";
pub const CLOSE_RIGHT: &str = "Close those at the right";
pub const CLOSE_ALL: &str = "Close all";
pub const KEEP: &str = "Keep open";
pub const PIN: &str = "Pin";
pub const UNPIN: &str = "Unpin";
pub const REOPEN: &str = "Open the closed tab again";
pub const CLOSE_KEYS: &str = "Ctrl+W";
pub const PIN_KEYS: &str = "Ctrl+Shift+P";
pub const REOPEN_KEYS: &str = "Ctrl+Shift+T";

/// Opens the menu of a tab when it was asked for, and gives the pick.
pub fn show(response: &Response, face: &Face, state: &mut DeckUi) -> Option<Act> {
    let slot = face.slot;
    let by_key = state.chat_tabs.menu_for == Some(slot);
    let opens = by_key || response.secondary_clicked();
    if opens {
        state.chat_tabs.menu_for = None;
        state.menu_at = Some(match response.interact_pointer_pos() {
            Some(at) if !by_key => at,
            _ => response.rect.left_bottom(),
        });
    }
    let row = &state.chat_tabs.row;
    let has = |many| !row.many(slot, many).is_empty();
    let (others, right) = (has(Many::Others), has(Many::Right));
    let all = has(Many::All);
    let pin = if face.pinned { UNPIN } else { PIN };
    let pins = face.pinned || face.can_stay && row.can_pin();
    let (keeps, reopens) = (face.preview && face.can_stay, row.can_reopen());
    let opens_app = face.can_stay || face.mark.is_some();
    let at = state.menu_at.unwrap_or(response.rect.left_bottom());
    menu_keys::popup_of(response, opens, by_key, at, |ui| {
        let lines = [
            (CLOSE, CLOSE_KEYS, true, Act::Close(slot)),
            (CLOSE_OTHERS, "", others, Act::CloseMany(slot, Many::Others)),
            (CLOSE_RIGHT, "", right, Act::CloseMany(slot, Many::Right)),
            (CLOSE_ALL, "", all, Act::CloseMany(slot, Many::All)),
            (KEEP, "T", keeps, Act::Keep(slot)),
            (pin, PIN_KEYS, pins, Act::Pin(slot)),
            (OPEN, "Ctrl+Enter", opens_app, Act::Open(slot)),
            (REOPEN, REOPEN_KEYS, reopens, Act::Reopen),
        ];
        rows(ui, lines)
    })
}

fn rows(ui: &mut Ui, lines: [(&str, &str, bool, Act); 8]) -> Option<Act> {
    let mut chosen = None;
    let mut rows = Vec::new();
    for (label, keys, on, act) in lines {
        if matches!(label, KEEP | REOPEN) {
            ui.separator();
        }
        let mut button = Button::new(label);
        if !keys.is_empty() {
            button = button.shortcut_text(keys);
        }
        let row = ui.add_enabled(on, button);
        if row.clicked() {
            chosen = Some(act);
        }
        rows.push(row);
    }
    menu_keys::walk(ui, &rows);
    chosen
}
