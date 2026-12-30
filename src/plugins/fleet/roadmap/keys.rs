//! The keyboard while the page Roadmap has it. Up and Down go through what
//! can be opened, from the board's button to the tasks of "Work now"; Home
//! and End go to the first and the last. Enter or Space opens it, or shows
//! the points of a stage. From a name in "Also now" the keys stay there: the
//! stage that stood in the strip has that place then, so Enter goes back. Page Up and Page Down scroll, F5 reads the files
//! again. Left, Right and Esc are the right part's (`page::keys`).

use egui::{Key, Ui};

use crate::core::ui_bridge::HostChannel;

use super::super::enter;
use super::super::keys::step;
use super::super::page::keys::{LINE, SCREEN};
use super::super::window::DeckUi;
use super::{perform, Stop};

pub fn keys(ui: &Ui, state: &mut DeckUi, to_host: &HostChannel) {
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
    if pressed(Key::F5) {
        state.page.roadmap.read_now();
        state.tasks.read_now();
        ui.ctx().request_repaint();
    }
    let page = &mut state.page.roadmap;
    let stops: Vec<Stop> = page.stops.iter().map(|spot| spot.stop.clone()).collect();
    let (up, down) = (pressed(Key::ArrowUp), pressed(Key::ArrowDown));
    let next = if up || down {
        step(&stops, page.at.as_ref(), up)
    } else if pressed(Key::Home) {
        stops.first().cloned()
    } else if pressed(Key::End) {
        stops.last().cloned()
    } else {
        None
    };
    if pressed(Key::PageDown) {
        page.scroll += SCREEN;
    }
    if pressed(Key::PageUp) {
        page.scroll -= SCREEN;
    }
    if (up || down) && next == page.at {
        // Nothing more to go to: on to what is only read.
        page.scroll += if down { LINE } else { -LINE };
    } else if next.is_some() {
        page.at = next;
        page.scroll_to_stop = true;
    }
    if enter::fresh(ui) || pressed(Key::Space) {
        let mut all = page.stops.iter();
        let on = all.find(|spot| Some(&spot.stop) == page.at.as_ref());
        if let Some(act) = on.map(|spot| spot.act.clone()) {
            let also = page.at.clone().filter(|at| matches!(at, Stop::Also(_)));
            perform(ui, act, state, to_host);
            if also.is_some() {
                state.page.roadmap.at = also;
            }
            ui.ctx().request_repaint();
        }
    }
}
