//! A box over the whole window, for the keyboard: the quick jump (`jump`,
//! Ctrl+P) and the list of all keys (`key_list`, F1). Here is what both have:
//! the field at the top, the place, the foot with the keys, and how they open
//! and close.
//!
//! While a box is open, nothing under it sees the keyboard or the mouse.
//! `frame` takes the keys and the mouse out of the input before anything is
//! drawn, and `show`, which draws last, gives them to the box. A text field
//! that had the keyboard is told that it still has it while the rest of the
//! window is drawn, so a name or a note that is being written neither saves
//! nor closes, and goes on when the box is gone.

mod draw;
mod lit;

use egui::{Context, Event, FocusDirection, Id, Key, Modifiers, PointerState, Ui};

use crate::core::ui_bridge::HostChannel;

use super::jump::Jump;
use super::key_list::KeyList;
use super::keys;
use super::rows::Look;
use super::scale;
use super::sizes::Part;
use super::window::DeckUi;
pub use lit::{job, lit};

/// A box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Jump,
    Keys,
}

/// What a key or a click in a box asks of the window. The box closes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Shows a session in Fleet.
    Show(String),
    /// Opens the chat of a session.
    Open(String),
    /// Opens a session in a tab that stays.
    Stay(String),
}

/// What stands in a box under its field.
pub trait Content {
    fn hint(&self) -> &'static str;
    /// How wide the box is where there is room.
    fn width(&self) -> f32;
    fn typed(&mut self, text: &str);
    /// A key that is not for the field, with or without Ctrl.
    fn key(&mut self, key: Key, ctrl: bool) -> Option<Act>;
    /// How high it is in `room`: so wide, and at most so high.
    fn height(&mut self, ui: &Ui, look: &Look, room: egui::Vec2) -> f32;
    fn show(&mut self, ui: &mut Ui, look: &Look) -> Option<Act>;
    fn foot(&self) -> &'static str;
}

enum Shows {
    Jump(Jump),
    Keys(KeyList),
}

impl Shows {
    fn new(which: Which, look: &Look, state: &DeckUi) -> Self {
        match which {
            Which::Jump => Shows::Jump(Jump::new(look, state)),
            Which::Keys => Shows::Keys(KeyList::new(state)),
        }
    }

    fn which(&self) -> Which {
        match self {
            Shows::Jump(_) => Which::Jump,
            Shows::Keys(_) => Which::Keys,
        }
    }

    fn content(&mut self) -> &mut dyn Content {
        match self {
            Shows::Jump(jump) => jump,
            Shows::Keys(list) => list,
        }
    }
}

struct Open {
    shows: Shows,
    text: String,
    /// The field was not drawn yet.
    fresh: bool,
    /// What the field gets in this frame.
    typed: Vec<Event>,
    /// Keys that came after typed letters: they act on what the letters
    /// find, so they wait for the next frame.
    later: Vec<Event>,
    pointer: Option<PointerState>,
    /// The widget that had the keyboard.
    back: Option<Id>,
}

/// The open box, if one is. A closed one keeps nothing.
#[derive(Default)]
pub struct Overlay {
    open: Option<Box<Open>>,
    /// A click asked for this box: it opens in the next frame.
    asked: Option<Which>,
}

impl Overlay {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// Opens a box from a click, once the menu with it is closed.
    pub fn ask(&mut self, which: Which) {
        self.asked = Some(which);
    }

    #[cfg(test)]
    pub fn which(&self) -> Option<Which> {
        self.open.as_ref().map(|open| open.shows.which())
    }

    #[cfg(test)]
    pub fn key_list(&self) -> Option<&KeyList> {
        match &self.open.as_ref()?.shows {
            Shows::Keys(list) => Some(list),
            Shows::Jump(_) => None,
        }
    }

    #[cfg(test)]
    pub fn jump(&self) -> Option<&Jump> {
        match &self.open.as_ref()?.shows {
            Shows::Jump(jump) => Some(jump),
            Shows::Keys(_) => None,
        }
    }

    /// What is typed in the open box.
    pub fn text(&self) -> Option<&str> {
        self.open.as_ref().map(|open| open.text.as_str())
    }
}

/// The key went down, not held down for it.
fn pressed(event: &Event) -> Option<(Key, Modifiers, bool)> {
    match event {
        Event::Key {
            key,
            pressed: true,
            repeat,
            modifiers,
            ..
        } => Some((*key, *modifiers, *repeat)),
        _ => None,
    }
}

/// The box that a key opens, and closes.
fn opens(event: &Event) -> Option<Which> {
    let (key, held, repeat) = pressed(event)?;
    match key {
        _ if repeat || held.shift || held.alt => None,
        Key::P if held.command => Some(Which::Jump),
        Key::F1 if !held.command => Some(Which::Keys),
        _ => None,
    }
}

fn may_open(ui: &Ui, state: &DeckUi, which: Which) -> bool {
    match which {
        Which::Jump => !keys::busy(ui, state, false),
        // Also while a name or a note is being written: it goes on after.
        Which::Keys => {
            !egui::Popup::is_any_open(ui.ctx())
                && state.drag.is_none()
                && !state.chat_tabs.holds_keys()
        }
    }
}

/// Gives the keyboard to a widget, whatever a key did to it in this frame.
fn focus(ctx: &Context, id: Option<Id>) {
    ctx.memory_mut(|memory| {
        memory.move_focus(FocusDirection::None);
        match (id, memory.focused()) {
            (Some(id), has) if has != Some(id) => memory.request_focus(id),
            (None, Some(has)) => memory.surrender_focus(has),
            _ => {}
        }
    });
}

/// The keys of one frame, before it is drawn. Not called in mini mode.
pub(super) fn frame(ui: &Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let mut opened = false;
    let clicked = state.over.asked.take();
    if !state.over.is_open() {
        let which = clicked.or_else(|| ui.input(|i| i.events.iter().find_map(opens)));
        let Some(which) = which.filter(|which| may_open(ui, state, *which)) else {
            return;
        };
        opened = true;
        state.over.open = Some(Box::new(Open {
            shows: Shows::new(which, look, state),
            text: String::new(),
            fresh: true,
            typed: Vec::new(),
            later: Vec::new(),
            pointer: None,
            // The menu that was clicked is gone.
            back: ui
                .memory(|memory| memory.focused())
                .filter(|_| clicked.is_none()),
        }));
    }
    let Some(mut open) = state.over.open.take() else {
        return;
    };
    let mut keys = take_keys(ui);
    if opened {
        let at = keys.iter().position(|event| opens(event).is_some());
        keys.drain(..at.map_or(0, |at| at + 1));
    }
    if let Shows::Jump(jump) = &mut open.shows {
        jump.follow(look, state);
    }
    let mut events = std::mem::take(&mut open.later);
    events.append(&mut keys);
    match read(ui, events, &mut open, (look, state)) {
        Then::Stays => {
            open.pointer = Some(ui.input_mut(|i| std::mem::take(&mut i.pointer)));
            if open.back.is_some() {
                focus(ui.ctx(), open.back);
            } else {
                ui.memory_mut(|memory| memory.move_focus(FocusDirection::None));
            }
            state.over.open = Some(open);
        }
        Then::Closes(act) => close(ui, open.back, act, state, to_host),
    }
}

/// The keys and the letters of this frame, out of its input. F11 stays: it
/// is about the window itself (`full_screen`).
fn take_keys(ui: &Ui) -> Vec<Event> {
    ui.input_mut(|i| {
        let (keys, rest) = std::mem::take(&mut i.events)
            .into_iter()
            .partition(|event| {
                !matches!(event, Event::Key { key: Key::F11, .. })
                    && matches!(
                        event,
                        Event::Key { .. }
                            | Event::Text(_)
                            | Event::Copy
                            | Event::Cut
                            | Event::Paste(_)
                            | Event::Ime(_)
                    )
            });
        i.events = rest;
        keys
    })
}

enum Then {
    Stays,
    Closes(Option<Act>),
}

fn read(ui: &Ui, events: Vec<Event>, open: &mut Open, (look, state): (&Look, &DeckUi)) -> Then {
    let mut events = events.into_iter();
    while let Some(event) = events.next() {
        let Some((key, held, repeat)) = pressed(&event) else {
            if !matches!(event, Event::Key { .. }) {
                open.typed.push(event);
            }
            continue;
        };
        if let Some(which) = opens(&event) {
            if which == open.shows.which() {
                return Then::Closes(None);
            }
            open.shows = Shows::new(which, look, state);
            open.text.clear();
            open.typed.clear();
            open.fresh = true;
            continue;
        }
        if key == Key::Escape {
            return Then::Closes(None);
        }
        // In an empty field they have nothing to do.
        let sides = matches!(key, Key::ArrowLeft | Key::ArrowRight);
        let sides = sides && open.text.is_empty() && !held.command;
        let ours = sides
            || matches!(
                key,
                Key::ArrowUp
                    | Key::ArrowDown
                    | Key::PageUp
                    | Key::PageDown
                    | Key::Home
                    | Key::End
                    | Key::Enter
            );
        if !ours || held.shift || held.alt {
            open.typed.push(event);
        } else if !open.typed.is_empty() {
            open.later = std::iter::once(event).chain(events).collect();
            ui.ctx().request_repaint();
            break;
        } else if key != Key::Enter || !repeat {
            if let Some(act) = open.shows.content().key(key, held.command) {
                return Then::Closes(Some(act));
            }
        }
    }
    Then::Stays
}

/// Draws the open box over all that was drawn in `ui`.
pub(super) fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let Some(mut open) = state.over.open.take() else {
        return;
    };
    if let Some(pointer) = open.pointer.take() {
        ui.input_mut(|i| i.pointer = pointer);
    }
    let full = ui.max_rect();
    let factor = state.sizes.factor(Part::List);
    let then = scale::show_over(ui, "fleet-box", full, factor, |ui| {
        draw::show(ui, look, &mut open)
    });
    match then {
        Then::Stays => state.over.open = Some(open),
        Then::Closes(act) => {
            close(ui, open.back, act, state, to_host);
            ui.ctx().request_repaint();
        }
    }
}

/// The box is gone: the keyboard goes back, and what was asked is done.
fn close(ui: &Ui, back: Option<Id>, act: Option<Act>, state: &mut DeckUi, to_host: &HostChannel) {
    focus(ui.ctx(), back);
    if let Some(act) = act {
        super::jump::perform(act, state, to_host);
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_act: Act {
        Act::Show(_) => to::no(to::LOOKS),
        Act::Open(_) => to::row("chats.open"),
        Act::Stay(_) => to::row("tabs.open"),
    }
}
