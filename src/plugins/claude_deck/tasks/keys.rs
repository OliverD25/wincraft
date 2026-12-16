//! The keyboard on the Tasks tab. Up and Down move over the projects,
//! the tasks and the open task's buttons; Home and End go to the first and
//! the last; Esc gives the keyboard back. On a project Right unfolds it,
//! Left folds it, Enter or Space does either. On a task Enter or Space
//! opens or closes its text, Right opens it, Left closes it and, when it
//! was closed, goes to its project. On a button Enter or Space presses it
//! and Left goes back to its task, or to its project for the project's
//! buttons. On the bottom group Right opens it and Left closes it.

use egui::{Key, Ui};

use crate::core::ui_bridge::HostChannel;
use crate::plugins::claude_deck::keys::{step, Asked};
use crate::plugins::claude_deck::window::DeckUi;

use super::draw::press;
use super::Pick;

/// The keys of one frame on the tab. `busy`: a menu has them.
pub(in crate::plugins::claude_deck) fn keys(
    ui: &Ui,
    state: &mut DeckUi,
    to_host: &HostChannel,
    busy: bool,
) -> Asked {
    if busy {
        return Asked::default();
    }
    let (down, up, home, end, left, right, space, enter, esc, mini, quick) = ui.ctx().input(|i| {
        (
            i.key_pressed(Key::ArrowDown),
            i.key_pressed(Key::ArrowUp),
            i.key_pressed(Key::Home),
            i.key_pressed(Key::End),
            i.key_pressed(Key::ArrowLeft),
            i.key_pressed(Key::ArrowRight),
            i.key_pressed(Key::Space),
            i.key_pressed(Key::Enter),
            i.key_pressed(Key::Escape),
            i.modifiers.command && i.key_pressed(Key::M),
            i.modifiers.command && i.key_pressed(Key::Comma),
        )
    });
    let asked = Asked {
        give_back: esc,
        mini,
        quick,
        hide: false,
    };
    let tasks = &mut state.tasks;
    let picks = tasks.picks.clone();
    let next = if up || down {
        step(&picks, tasks.selected.as_ref(), up)
    } else if home {
        picks.first().cloned()
    } else if end {
        picks.last().cloned()
    } else {
        None
    };
    if let Some(next) = next {
        tasks.selected = Some(next);
        tasks.scroll_to_selected = true;
        state.keyboard = true;
        return asked;
    }
    let Some(picked) = tasks.selected.clone().filter(|pick| picks.contains(pick)) else {
        return asked;
    };
    if enter || space {
        press(state, &picked, to_host);
        return asked;
    }
    let tasks = &mut state.tasks;
    match &picked {
        Pick::Project(path) => {
            if left || right {
                tasks.fold(path, left);
            }
        }
        Pick::Task(path, number) => {
            let open = tasks.open.as_ref() == Some(&(path.clone(), *number));
            if (right && !open) || (left && open) {
                tasks.toggle_task(path, *number);
            } else if left {
                tasks.selected = Some(Pick::Project(path.clone()));
                tasks.scroll_to_selected = true;
            }
        }
        Pick::OpenFile(path, number)
        | Pick::OpenChat(path, number)
        | Pick::HideTask(path, number) => {
            if left {
                tasks.selected = Some(Pick::Task(path.clone(), *number));
                tasks.scroll_to_selected = true;
            }
        }
        Pick::ProjectButton(path) | Pick::HiddenToggle(path) | Pick::ShowTask(path, _) => {
            if left {
                tasks.selected = Some(Pick::Project(path.clone()));
                tasks.scroll_to_selected = true;
            }
        }
        Pick::Group => {
            if left || right {
                tasks.group_open = right;
            }
        }
    }
    asked
}
