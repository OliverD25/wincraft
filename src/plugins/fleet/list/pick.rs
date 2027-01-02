//! The right-click menu on a line: opening it, what a pick carries, and what applying a pick does.

use egui::{pos2, Response};
use windows_sys::Win32::Foundation::HWND;

use crate::core::clipboard;
use crate::core::ui_bridge::HostChannel;

use super::super::edit;
use super::super::keep;
use super::super::menu::{Choice, Context, Item};
use super::super::menu_keys;
use super::super::news;
use super::super::note;
use super::super::open_app;
use super::super::quick_number;
use super::super::subs::view::Side;
use super::super::window::{DeckUi, Pick};
use super::start_rename;

/// A menu pick, with what applying it needs.
pub(super) struct Act {
    pub(super) choice: Choice,
    pub(super) pick: Pick,
    /// The chat's window and name, for Open and Copy.
    pub(super) window: Option<isize>,
    pub(super) title: String,
    pub(super) away: Option<super::keep::Away>,
    pub(super) fork: Option<super::super::fork::Fork>,
    /// The group the line is in.
    pub(super) group: Option<String>,
}

/// Opens the menu on a right-click or when the keyboard asked for it,
/// keeps it where it opened, and returns the pick.
pub(super) fn popup(
    response: &Response,
    state: &mut DeckUi,
    pick: &Pick,
    items: &[Item],
    menu: &Context,
) -> Option<Choice> {
    let by_key = state.menu_for.as_ref() == Some(pick);
    let opens = response.secondary_clicked() || by_key;
    if opens {
        state.menu_for = None;
        state.selected = Some(pick.clone());
        state.menu_at = Some(match response.interact_pointer_pos() {
            Some(at) if response.secondary_clicked() => at,
            _ => pos2(response.rect.left() + 40.0, response.rect.bottom()),
        });
    }
    let at = state.menu_at.unwrap_or(response.rect.center());
    menu_keys::popup(response, opens, by_key, at, items, menu)
}

/// Does what a menu pick asks.
pub(super) fn apply(act: Act, state: &mut DeckUi, to_host: &HostChannel) {
    let saved = &mut state.saved;
    let id = match &act.pick {
        Pick::Chat(id) | Pick::Group(id) => id.clone(),
        // The row of a project or a sub-session has a menu of its own
        // (`projects::chosen`, `family::chosen`).
        Pick::Add | Pick::Space(_) => return,
        Pick::HiddenSubs(_) | Pick::Forgotten | Pick::Sub { .. } => return,
    };
    match act.choice {
        Choice::Open => {
            keep::open_by(act.away, act.window, &id, &act.title, to_host);
            super::super::inbox::opened(state, &id);
        }
        Choice::ShowInApp => open_app::show_in_app(&id, &act.title),
        Choice::Favorite(on) => super::super::favorites::choose(state, &id, on),
        Choice::Keep(on) => keep::set(saved, &id, &act.title, on),
        Choice::Icon => super::super::icons::picker::open_chat(state, &id, &act.title),
        Choice::RemoveIcon => super::super::icons::set_chat(saved, &id, None),
        Choice::GroupIcon => super::super::icons::picker::open_group(state, &id, &act.title),
        Choice::RemoveGroupIcon => super::super::icons::set_group(saved, &id, None),
        Choice::Note => note::start(state, &id),
        Choice::RemoveNote => note::remove(saved, &id),
        Choice::QuickAt(at) => quick_number::put(&id, &act.title, act.window, at),
        Choice::RemoveQuick => quick_number::remove(&id),
        Choice::Hide(on) => edit::hide(saved, &id, on),
        Choice::Sub(wanted) => super::super::subs::set(state, &id, wanted),
        Choice::FoldSubs(folded) => {
            super::super::subs::fold::set(state, Side::List, &id, folded);
        }
        Choice::Copy => {
            if !clipboard::put_text(state.window as HWND, &act.title) {
                log::warn!("Fleet: could not open the clipboard");
            }
        }
        Choice::RenameChat => open_app::ask_rename(&id, &act.title, act.window),
        Choice::Fork => act
            .fork
            .iter()
            .for_each(|fork| super::super::fork::open(fork, &id, &act.title)),
        Choice::MoveTo(group) => {
            super::super::own_order::settle(state);
            edit::move_to(&mut state.saved, &id, &group);
        }
        Choice::NewWith => {
            // The new group's name field is on the Chats tab.
            let new = edit::new_group(saved, act.group.as_deref(), Some(&id));
            news::turn_to(state, news::Tab::Chats);
            start_rename(state, &new, edit::NEW_GROUP_NAME);
        }
        Choice::Rename => start_rename(state, &id, &act.title),
        Choice::FoldGroup => edit::fold_group(saved, &id),
        Choice::FoldAll(folded) => edit::fold_all(saved, folded),
        Choice::Colour(colour) => edit::colour(saved, &id, colour),
        Choice::NewGroup => {
            let new = edit::new_group(saved, Some(&id), None);
            start_rename(state, &new, edit::NEW_GROUP_NAME);
        }
        Choice::Step(up) => edit::step_group(saved, &id, up),
        Choice::Ungroup => edit::ungroup(saved, &id),
    }
}
