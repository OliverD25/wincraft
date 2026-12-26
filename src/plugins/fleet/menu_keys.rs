//! The keys of a right-click menu (decided for 0.20.183, after the user
//! found that no key worked in it): `↓` and `↑` move between its rows and
//! go round at the ends, `→` or `Enter` on a row with a submenu opens it
//! (`side_menu`), `Enter` picks, `Esc` closes. A right-click opens the menu
//! with no row picked, as in Windows: the first `↓` picks the first row and
//! the first `↑` the last. Opened by the Menu key, its first row is picked
//! at once.
//!
//! egui moves the keyboard between widgets with the arrows only when one of
//! them has it, and then to the nearest widget in that direction, which can
//! be a row of the list behind the menu. So the menu takes the arrows
//! itself, and the list's widget gives the keyboard up when the menu opens.

use crate::core::app::app;
use egui::{FocusDirection, Id, Key, Pos2, Rect, Response, SetOpenCommand, Ui};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::menu::{self, Choice, Context, Item};
use super::scale;

fn first_row_id() -> Id {
    Id::new("fleet-menu-first-row")
}

/// The menu of `response` at `at`; `open` opens it, `by_key` says the Menu
/// key or Shift+F10 asked for it. Returns the pick; a pick closes it.
pub fn popup(
    response: &Response,
    open: bool,
    by_key: bool,
    at: Pos2,
    items: &[Item],
    context: &Context,
) -> Option<Choice> {
    popup_of(response, open, by_key, at, |ui| {
        menu::show(ui, items, context)
    })
}

/// The same menu with rows of its own, which `show` draws; it says what was
/// picked.
pub fn popup_of<T>(
    response: &Response,
    open: bool,
    by_key: bool,
    at: Pos2,
    show: impl FnOnce(&mut Ui) -> Option<T>,
) -> Option<T> {
    if open {
        opened(&response.ctx, by_key);
    }
    let mut chosen = None;
    // Only a pick closes the menu: a submenu shown under its row opens
    // and folds with a click (`side_menu`).
    let popup = egui::Popup::menu(response)
        .open_memory(open.then_some(SetOpenCommand::Bool(true)))
        .at_position(at)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    scale::menu(popup, response.layer_id, Rect::from_pos(at), |ui| {
        chosen = show(ui);
        if chosen.is_some() {
            ui.close();
        }
    });
    chosen
}

/// The menu opens: the widget behind it gives up the keyboard, and the log
/// says whether Fleet has the keyboard at all.
fn opened(ctx: &egui::Context, by_key: bool) {
    let before = ctx.memory(|memory| memory.focused());
    if let Some(id) = before {
        ctx.memory_mut(|memory| memory.surrender_focus(id));
    }
    ctx.data_mut(|data| data.insert_temp(first_row_id(), by_key));
    let focused = ctx.input(|i| i.focused);
    log::info!(
        "Fleet: the menu opens by {}: the window has the keyboard: {focused}, \
         {app} is in front: {}",
        if by_key { "the keyboard" } else { "the mouse" },
        ours_in_front(),
        app = app().name
    );
}

fn ours_in_front() -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.is_null() {
        return false;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(front, &mut pid) };
    pid == unsafe { GetCurrentProcessId() }
}

/// The row after (`down`) or before the row at `at`, round at the ends;
/// the first or the last when no row is picked.
pub fn next_row(at: Option<usize>, count: usize, down: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (at, down) {
        (None, true) => 0,
        (None, false) => count - 1,
        (Some(at), true) => (at + 1) % count,
        (Some(at), false) => (at + count - 1) % count,
    })
}

/// Moves the keyboard between the menu's `rows` with the arrow keys. Rows
/// that are greyed out are skipped.
pub fn walk(ui: &Ui, rows: &[Response]) {
    let rows: Vec<&Response> = rows.iter().filter(|row| row.enabled()).collect();
    // A menu is laid out once with every row greyed out, to learn its size:
    // the row waits for the next time.
    let first = !rows.is_empty()
        && ui
            .ctx()
            .data_mut(|data| data.remove_temp::<bool>(first_row_id()))
            .unwrap_or(false);
    let (down, up, arrow, other) = ui.input(|i| {
        let plain = !i.modifiers.any();
        let pressed = |key| plain && i.key_pressed(key);
        (
            pressed(Key::ArrowDown),
            pressed(Key::ArrowUp),
            [
                Key::ArrowDown,
                Key::ArrowUp,
                Key::ArrowLeft,
                Key::ArrowRight,
            ]
            .into_iter()
            .any(pressed),
            [Key::Enter, Key::Space, Key::ArrowLeft, Key::ArrowRight]
                .into_iter()
                .find(|key| pressed(*key)),
        )
    });
    let focused = ui.memory(|memory| memory.focused());
    let at = focused.and_then(|id| rows.iter().position(|row| row.id == id));
    let target = if first {
        next_row(None, rows.len(), true)
    } else if down || up {
        next_row(at, rows.len(), down)
    } else {
        None
    };
    if let Some(row) = target.and_then(|at| rows.get(at)) {
        row.request_focus();
    } else if let (None, Some(key), None) = (at, other, target) {
        log::info!(
            "Fleet: the menu ignored {key:?}: none of its rows has the keyboard; \
             \u{2193} or \u{2191} picks one"
        );
    }
    if arrow {
        // egui would move the keyboard on by itself, maybe to the list
        // behind the menu.
        ui.memory_mut(|memory| memory.move_focus(FocusDirection::None));
    }
}

#[cfg(test)]
mod tests {
    use super::next_row;

    #[test]
    fn the_arrows_go_round_the_rows_and_start_at_an_end() {
        assert_eq!(next_row(None, 5, true), Some(0));
        assert_eq!(next_row(None, 5, false), Some(4));
        assert_eq!(next_row(Some(1), 5, true), Some(2));
        assert_eq!(next_row(Some(4), 5, true), Some(0));
        assert_eq!(next_row(Some(0), 5, false), Some(4));
        assert_eq!(next_row(None, 0, true), None);
    }
}
