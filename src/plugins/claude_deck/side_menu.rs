//! A submenu of a right-click menu that never covers the menu itself.
//!
//! egui opens a submenu to the right of its row and pushes it back inside
//! the window when it does not fit, so in a narrow ClaudeDeck it lay over
//! the menu's own items and the user could not reach them (2026-12-14).
//! When the submenu does not fit to the right, its items open under the
//! row instead, indented, like the mini mode's View row. The submenu's
//! width is remembered from the first time it opened.

use egui::{Id, Rangef, Ui};

const OPEN_RIGHT: &str = "\u{23f5}";
const OPEN_DOWN: &str = "\u{23f7}";

#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    /// The submenu's width when it last opened at the side.
    width: Option<f32>,
    /// Whether its items are shown under the row.
    open: bool,
}

/// Whether a submenu `width` wide fits to the right of `menu`, inside
/// `window`, without covering the menu.
pub fn fits_right(menu: Rangef, window: Rangef, width: Option<f32>) -> bool {
    width.is_none_or(|width| menu.max + width <= window.max)
}

/// Whether the submenu at `sub` lies over the menu at `menu`.
pub fn covers(menu: Rangef, sub: Rangef) -> bool {
    sub.min < menu.max - 1.0 && sub.max > menu.min + 1.0
}

/// A row titled `title` that opens `add` at the side, or under the row
/// when there is no room at the side. Returns what `add` returned.
pub fn show<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> Option<R>) -> Option<R> {
    let id = Id::new(("claude-deck-side-menu", title));
    let mut memory: Memory = ui.ctx().data(|data| data.get_temp(id)).unwrap_or_default();
    let menu = ui.max_rect().x_range();
    let window = ui.ctx().content_rect().x_range();
    let picked = if fits_right(menu, window, memory.width) {
        let mut picked = None;
        ui.menu_button(title, |ui| {
            picked = add(ui);
            let sub = ui.min_rect().x_range();
            memory.width = Some(sub.span());
            if covers(menu, sub) {
                memory.open = true;
                ui.ctx().request_repaint();
            }
        });
        picked
    } else {
        let arrow = if memory.open { OPEN_DOWN } else { OPEN_RIGHT };
        if ui.add(egui::Button::new(title).right_text(arrow)).clicked() {
            memory.open = !memory.open;
        }
        if memory.open {
            ui.indent(id, add).inner
        } else {
            None
        }
    };
    ui.ctx().data_mut(|data| data.insert_temp(id, memory));
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(min: f32, max: f32) -> Rangef {
        Rangef::new(min, max)
    }

    #[test]
    fn a_submenu_opens_at_the_side_only_when_it_fits() {
        let window = range(0.0, 1020.0);
        // The real menu of 2026-12-14: 260 to 630, a submenu 410 wide.
        assert!(!fits_right(range(260.0, 630.0), window, Some(410.0)));
        assert!(fits_right(range(260.0, 630.0), window, Some(300.0)));
        assert!(fits_right(range(260.0, 630.0), window, None));
    }

    #[test]
    fn a_submenu_pushed_over_the_menu_covers_it() {
        let menu = range(260.0, 630.0);
        assert!(covers(menu, range(274.0, 686.0)));
        assert!(!covers(menu, range(630.0, 900.0)));
        assert!(!covers(menu, range(0.0, 260.0)));
    }
}
