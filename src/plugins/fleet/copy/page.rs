//! The page the window shows in place of its tabs at Fleet's first start,
//! while WinCraft's deck has files on this PC: copy from it, or start
//! empty. Tab and the arrow keys go between the two buttons, Enter or Space
//! presses one, Esc gives the keyboard back and Ctrl+W hides the window, as
//! on the list. Nothing is chosen for the user: the page stays until they
//! do.

use egui::{Align, Key, Layout, Rect, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::text;

use super::super::keys::{hide_pressed, Asked};
use super::LABEL;

pub const TITLE: &str = "Take your list over from WinCraft?";
pub const WORDS: &str = "Fleet can copy your groups, favorites, icons, notes, hidden chats, settings, hotkeys and theme. WinCraft keeps its own.";
pub const EMPTY: &str = "Start empty";
pub const LATER: &str = "You can also copy later: Settings, Chats, Copy from WinCraft.";

const PAD: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Copy,
    Empty,
}

/// Draws the page in `rect`; the button that was pressed.
pub fn show(ui: &mut Ui, rect: Rect, tokens: &Tokens) -> Option<Choice> {
    let room = rect.shrink(PAD);
    let mut page = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("copy-from")
            .max_rect(room)
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut page;
    let line = |size: f32, bold: bool, colour| {
        let font = if bold {
            theme::semibold(size)
        } else {
            theme::regular(size)
        };
        move |words: &str| text::job(words, font.clone(), colour, None)
    };
    text::wrapped(ui, line(16.0, true, tokens.text_primary)(TITLE));
    ui.add_space(8.0);
    text::wrapped(ui, line(14.0, false, tokens.text_secondary)(WORDS));
    ui.add_space(16.0);
    let copy = button::button(ui, LABEL, Kind::Primary);
    ui.add_space(8.0);
    let empty = button::button(ui, EMPTY, Kind::Secondary);
    ui.add_space(16.0);
    text::wrapped(ui, line(12.0, false, tokens.text_secondary)(LATER));

    // The first button has the keyboard, so Enter alone copies.
    if ui.memory(|memory| memory.focused()).is_none() {
        copy.request_focus();
    }
    if copy.clicked() {
        Some(Choice::Copy)
    } else if empty.clicked() {
        Some(Choice::Empty)
    } else {
        None
    }
}

/// The window's keys that work on the page as on the list.
pub fn keys(ui: &Ui) -> Asked {
    ui.input(|input| Asked {
        give_back: input.key_pressed(Key::Escape),
        hide: hide_pressed(&input.events),
        ..Asked::default()
    })
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_choice: Choice {
        Choice::Copy => to::row("start.copy-list"),
        Choice::Empty => to::row("start.empty"),
    }
}
