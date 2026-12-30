//! The keyboard while the page Sessions has it: Up and Down pick a session,
//! Home and End the first and the last. Enter opens it (or the line of the
//! archived ones), A adds it to Fleet, H hides it from the list, or takes that
//! back; N is the older key for the same. Page Up and Page Down scroll. The keys of every page, such as
//! Esc, Left and Right, are in `page::keys`.

use egui::{Key, Ui};

use crate::core::ui_bridge::HostChannel;

use super::super::enter as entered;
use super::super::keys::step;
use super::super::page::keys::SCREEN;
use super::super::window::DeckUi;
use super::page::{acts_of, members, perform, Act};
use super::Stop;

pub(in crate::plugins::fleet) fn keys(ui: &Ui, state: &mut DeckUi, to_host: &HostChannel) {
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
    let own = &mut state.family;
    let (up, down) = (pressed(Key::ArrowUp), pressed(Key::ArrowDown));
    let next = if up || down {
        step(&own.stops, own.at.as_ref(), up)
    } else if pressed(Key::Home) {
        own.stops.first().cloned()
    } else if pressed(Key::End) {
        own.stops.last().cloned()
    } else {
        None
    };
    if pressed(Key::PageDown) {
        own.scroll += SCREEN;
    }
    if pressed(Key::PageUp) {
        own.scroll -= SCREEN;
    }
    if let Some(next) = next {
        own.pick(next);
        own.scroll_to_stop = true;
        ui.ctx().request_repaint();
    }
    let Some(at) = own.at.clone().filter(|at| own.stops.contains(at)) else {
        return;
    };
    let plain = ui.input(|i| i.modifiers.is_none());
    let enter = plain && entered::fresh(ui) || pressed(Key::Space);
    let Stop::Chat(id) = &at else {
        if enter {
            perform(state, &Act::Fold(at), to_host);
            ui.ctx().request_repaint();
        }
        return;
    };
    // A key does only what a button of the row does.
    let wanted = if enter {
        Act::Open(id.clone())
    } else if pressed(Key::A) {
        Act::Add(id.clone())
    } else if pressed(Key::H) || pressed(Key::N) {
        Act::Mark(id.clone())
    } else {
        return;
    };
    let kin = state.family.kin.as_ref();
    let can = kin.is_some_and(|(_, kin)| {
        let mut rows = members(kin).filter(|one| one.chat.id == *id);
        rows.any(|one| acts_of(one).iter().any(|(_, act)| *act == wanted))
    });
    if can {
        perform(state, &wanted, to_host);
        ui.ctx().request_repaint();
    }
}
