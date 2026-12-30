//! The three keys with Enter on a picked chat: Enter gives the keyboard to
//! the right part, which shows the chat, Ctrl+Enter opens the chat, and
//! Ctrl+Shift+Enter shows it in the Claude app's main window. Where there is
//! no right part for a chat, Enter opens it too.

use egui::{Event, Key, Ui};

use crate::core::agents;
use crate::core::ui_bridge::HostChannel;

use super::page::{self, walk, Page};
use super::window::DeckUi;
use super::{keep, maximize, open_app, parts, servers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enter {
    Part,
    Open,
    InApp,
}

/// Which of the three, from the keys held with Enter.
pub fn of(command: bool, shift: bool) -> Enter {
    match (command, shift) {
        (true, true) => Enter::InApp,
        (true, false) => Enter::Open,
        _ => Enter::Part,
    }
}

/// The Enter of this frame.
pub fn pressed(ui: &Ui) -> Option<Enter> {
    ui.input(|i| {
        i.key_pressed(Key::Enter)
            .then(|| of(i.modifiers.command, i.modifiers.shift))
    })
}

/// Enter without Ctrl, and not a repeat of a key held down.
pub fn fresh(ui: &Ui) -> bool {
    ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(event, Event::Key { key: Key::Enter, pressed: true, repeat: false, modifiers, .. }
                if !modifiers.command)
        })
    })
}

/// The Enter of this frame is a key held down.
pub fn repeats(ui: &Ui) -> bool {
    ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(
                event,
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    repeat: true,
                    ..
                }
            )
        })
    })
}

/// Whether the right part shows this chat, or can be shown with it.
pub fn has_part(ui: &Ui, state: &DeckUi, id: &str, mini: bool) -> bool {
    !mini && state.chats.iter().any(|chat| chat.id == id) && has_room(ui, state)
}

/// Whether the right part shows, or can be shown.
pub fn has_room(ui: &Ui, state: &DeckUi) -> bool {
    // A maximized window is not made wider.
    state.page.shown
        || !(maximize::is(state.window) || state.full.is_some())
        || ui.ctx().content_rect().width() >= parts::TWO
}

/// The keyboard goes to the right part; a hidden one shows first.
pub fn to_part(ui: &Ui, state: &mut DeckUi) {
    let repeat = repeats(ui);
    parts::to_part(ui, state, (true, repeat));
}

/// The chat in the Claude app's main window, when the app can show it.
pub fn show_in_app(state: &DeckUi, id: &str) {
    let chat = state.chats.iter().find(|chat| chat.id == id);
    let chat = chat.filter(|chat| chat.terminal.is_none() && chat.away.is_none());
    if let Some(chat) = chat.filter(|_| agents::chat_link(id).is_some()) {
        open_app::show_in_app(&chat.id, &chat.title);
    }
}

/// Ctrl+Enter and Ctrl+Shift+Enter while the right part has the keyboard,
/// for the chat shown there. A text field keeps them.
pub fn on_page(ui: &Ui, state: &mut DeckUi, to_host: &HostChannel) {
    let Some(asked) = pressed(ui).filter(|asked| *asked != Enter::Part) else {
        return;
    };
    let of_a_project = walk::is_from_tab(state) && page::on(state) == Page::Tasks;
    if of_a_project || ui.ctx().text_edit_focused() {
        return;
    }
    let Some(chat) = page::shown_chat(state) else {
        let away = page::away_shown(state);
        if let Some((server, _)) = away.filter(|_| asked == Enter::Open) {
            let target = state.selected.as_ref();
            let target = target.and_then(|pick| state.servers.target(pick));
            let folder = target.and_then(|target| target.folder.as_deref());
            servers::open_terminal(&server, folder);
        }
        return;
    };
    match asked {
        Enter::Open => keep::open(&chat, to_host),
        Enter::InApp => show_in_app(state, &chat.id),
        Enter::Part => {}
    }
}
