//! The keyboard while the Tasks page has it. Up and Down, Home and End move
//! over the tasks, or over the steps and what stands around them. Enter
//! opens a task, continues, or presses what the keys are on. On a step it
//! ticks it and goes on, and on a ticked one it takes the tick back; Space
//! does the same (the user, 2026-12-27). W opens
//! the note, C copies (again: the next text), O opens a file or a link of
//! the step (again: the next one), the Menu key or Shift+F10 opens the menu
//! of that file, R copies a line about the step or the task for a remark in
//! the chat, N and P open the next and the task before, F5 reads the lists
//! again. Esc goes from the task to the
//! list, and from the list to the left. Left and Right go to the page
//! beside it. A key held down ticks only once.

use egui::{Event, Key, Ui};

use crate::core::ui_bridge::HostChannel;

use super::super::super::keys::step;
use super::super::super::tasks::progress::{self, Stand};
use super::super::super::window::DeckUi;
use super::super::super::{chat_tabs, keys};
use super::super::keys::{go, turn, LINE, SCREEN};
use super::act::{perform, Act};
use super::remark::Of;
use super::{pieces, Shown, Stop};

/// The key was pressed this frame, not held down, and without Ctrl, Shift
/// or Alt.
fn fresh(ui: &Ui, wanted: Key) -> bool {
    ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(event, Event::Key { key, pressed: true, repeat: false, modifiers, .. }
                if *key == wanted && modifiers.is_none())
        })
    })
}

/// The keys of one frame. `over`: the task lies over the list.
pub(in crate::plugins::fleet) fn keys(
    ui: &Ui,
    state: &mut DeckUi,
    to_host: &HostChannel,
    now: u64,
    over: bool,
) {
    let esc = fresh(ui, Key::Escape);
    let Some(shown) = super::shown(state, now) else {
        if esc {
            go(ui, state, false);
        }
        return;
    };
    if esc && shown.number.is_none() {
        go(ui, state, false);
        return;
    }
    if !over && turn(ui, state) {
        return;
    }
    // With tabs over the page they read the Menu key, for their own menu too.
    if (over || !chat_tabs::shows(state)) && keys::menu_pressed(ui, state) {
        file_menu(state, now);
    }
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
    let walk = &mut state.page.walk;
    if pressed(Key::PageDown) {
        walk.scroll += SCREEN;
    }
    if pressed(Key::PageUp) {
        walk.scroll -= SCREEN;
    }
    let act = if esc {
        Some(Act::All)
    } else if fresh(ui, Key::F5) {
        Some(Act::Read)
    } else if pressed(Key::ArrowUp) || pressed(Key::ArrowDown) {
        moved(state, &shown, pressed(Key::ArrowUp))
    } else if pressed(Key::Home) || pressed(Key::End) {
        end(state, pressed(Key::End))
    } else {
        press(ui, state, &shown)
    };
    if let Some(act) = act {
        let at = ui.input(|i| i.time);
        perform(act, &shown, (now, at), state, to_host);
        ui.ctx().request_repaint();
    }
}

/// Asks for the menu of the file the key O opens next; a web page has none.
/// False when the keys are on no step that names a file.
pub(in crate::plugins::fleet) fn file_menu(state: &mut DeckUi, now: u64) -> bool {
    state.page.walk.menu_for = next_file(state, now);
    state.page.walk.menu_for.is_some()
}

fn next_file(state: &mut DeckUi, now: u64) -> Option<pieces::To> {
    let shown = super::shown(state, now)?;
    let Stop::Step(key) = place(state, &shown)? else {
        return None;
    };
    let body = state.tasks.body(&shown.project, shown.number?)?;
    let step = body.steps().find(|step| step.key == key)?;
    let mut all = pieces::opens(step);
    let next = state.page.walk.next_open;
    let next = if next < all.len() { next } else { 0 };
    all.rotate_left(next);
    all.into_iter().find(|to| !to.is_web())
}

/// Where the keys are: the place they were moved to, else the framed step.
fn place(state: &mut DeckUi, shown: &Shown) -> Option<Stop> {
    if let Some(at) = &state.page.walk.at {
        return Some(at.clone());
    }
    let number = shown.number?;
    let body = state.tasks.body(&shown.project, number)?;
    let walk = state.tasks.walk(&shown.project.path, number);
    let step = progress::current(&body, walk)?;
    Some(Stop::Step(step.key.clone()))
}

fn moved(state: &mut DeckUi, shown: &Shown, up: bool) -> Option<Act> {
    let place = place(state, shown);
    let walk = &mut state.page.walk;
    let next = step(&walk.stops, place.as_ref(), up)?;
    if Some(&next) == place.as_ref() {
        // Nothing more to go to: on to what is only read.
        walk.scroll += if up { -LINE } else { LINE };
        return None;
    }
    Some(Act::On(next))
}

/// Home and End: the first or the last task or step, not the links around.
fn end(state: &DeckUi, last: bool) -> Option<Act> {
    let main = |stop: &&Stop| {
        !matches!(
            stop,
            Stop::Check | Stop::File | Stop::Chat | Stop::Why | Stop::Hide
        )
    };
    let mut stops = state.page.walk.stops.iter().filter(main);
    let stop = if last {
        stops.next_back()
    } else {
        stops.next()
    };
    stop.cloned().map(Act::On)
}

fn press(ui: &Ui, state: &mut DeckUi, shown: &Shown) -> Option<Act> {
    let (enter, space) = (fresh(ui, Key::Enter), fresh(ui, Key::Space));
    if shown.number.is_some() {
        for (key, forward) in [(Key::N, true), (Key::P, false)] {
            if fresh(ui, key) {
                return Some(Act::Next(forward));
            }
        }
    }
    if shown.number.is_none() && shown.rows.len() > 1 && fresh(ui, Key::S) {
        return Some(Act::Order);
    }
    if fresh(ui, Key::R) {
        return remark(state, shown).map(Act::Remark);
    }
    let (wrong, copy) = (fresh(ui, Key::W), fresh(ui, Key::C));
    let open = fresh(ui, Key::O);
    if !(enter || space || wrong || copy || open) {
        return None;
    }
    let place = place(state, shown)?;
    if let Stop::Step(key) = &place {
        return on_step(state, shown, key, (enter || space, wrong, copy, open));
    }
    if !(enter || space) {
        return None;
    }
    let act = match place {
        Stop::Check => Act::Check,
        Stop::Continue => Act::Open(state.tasks.continues(&shown.project)?),
        Stop::Row(number) => Act::Open(number),
        Stop::File => Act::File,
        Stop::Chat => Act::Chat,
        Stop::Choice(name) => Act::Choose(name),
        Stop::End if super::task::ended(shown, state) => Act::Report,
        Stop::End => Act::Mark,
        Stop::Why => Act::Why,
        Stop::Hide => Act::Hide,
        Stop::Step(_) => return None,
    };
    Some(act)
}

/// What R is about: the framed step of a task, else the task; in the list
/// the task the keys are on.
fn remark(state: &mut DeckUi, shown: &Shown) -> Option<Of> {
    if let Some(number) = shown.number {
        return Some((number, super::task::framed(shown, state)));
    }
    match state.page.walk.at {
        Some(Stop::Row(number)) => Some((number, None)),
        Some(Stop::Continue) => Some((state.tasks.continues(&shown.project)?, None)),
        _ => None,
    }
}

fn on_step(
    state: &mut DeckUi,
    shown: &Shown,
    key: &str,
    (tick, wrong, copy, open): (bool, bool, bool, bool),
) -> Option<Act> {
    let number = shown.number?;
    let body = state.tasks.body(&shown.project, number)?;
    let step = body.steps().find(|step| step.key == key)?;
    let key = key.to_string();
    if tick {
        let walk = state.tasks.walk(&shown.project.path, number);
        return Some(match progress::stand(step, walk) {
            Stand::Yours(_) | Stand::Agent => Act::Undo(key),
            Stand::Open | Stand::Wrong(..) => Act::Done(key),
        });
    }
    if wrong {
        return Some(Act::Wrong(key));
    }
    if open {
        let mut all = pieces::opens(step);
        let next = &mut state.page.walk.next_open;
        let place = if *next < all.len() { *next } else { 0 };
        *next = place + 1;
        return (place < all.len()).then(|| Act::Link(all.swap_remove(place)));
    }
    let all = pieces::copies(step);
    let next = state.page.walk.next_copy;
    let next = if next < all.len() { next } else { 0 };
    let words = all.get(next).filter(|_| copy)?;
    Some(Act::Copy(next, words.to_string()))
}
