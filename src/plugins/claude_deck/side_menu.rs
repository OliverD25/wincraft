//! A submenu of a right-click menu that never covers the menu itself.
//!
//! egui opens a submenu to the right of its row and pushes it back inside
//! the window when it does not fit, so in a narrow ClaudeDeck it lay over
//! the menu's own items and the user could not reach them (2026-12-14).
//! When the submenu does not fit to the right, it flies out to the left of
//! the menu, as Windows menus do (decided 2026-12-16). Only when it fits on
//! neither side, its items open under the row instead, indented, like the
//! mini mode's View row. The submenu's width is remembered from the first
//! time it opened; whether its items are shown under the row is forgotten
//! when the menu closes, so the next menu starts with them folded.
//!
//! egui's `SubMenu::show` always opens to the right, so `flyout` is a copy
//! of its logic that takes the side as a parameter.

use egui::containers::menu::{MenuConfig, MenuState, SubMenu};
use egui::{
    Align, Frame, Id, InnerResponse, Layout, PointerButton, Popup, PopupCloseBehavior, Rangef,
    RectAlign, Response, Ui, UiKind, UiStackInfo, Vec2,
};

const OPEN_RIGHT: &str = "\u{23f5}";
const OPEN_LEFT: &str = "\u{23f4}";
const OPEN_DOWN: &str = "\u{23f7}";

/// Where a submenu opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Under,
}

#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    /// The submenu's width when it last opened at the side.
    width: Option<f32>,
    /// Whether its items are shown under the row.
    open: bool,
    /// The pass the row was last drawn in.
    pass: Option<u64>,
}

/// The memory for a row drawn in `pass`: the items fold again when the row
/// was not drawn in the pass before, as the menu was closed in between.
fn for_pass(memory: Memory, pass: u64) -> Memory {
    let reopened = memory.pass.is_none_or(|last| pass.saturating_sub(last) > 1);
    Memory {
        open: memory.open && !reopened,
        pass: Some(pass),
        ..memory
    }
}

/// The side a submenu `width` wide opens at, so that it stays inside
/// `window` and does not cover `menu`. The side is the right while the
/// width is not known yet.
pub fn side(menu: Rangef, window: Rangef, width: Option<f32>) -> Side {
    let Some(width) = width else {
        return Side::Right;
    };
    if menu.max + width <= window.max {
        Side::Right
    } else if menu.min - width >= window.min {
        Side::Left
    } else {
        Side::Under
    }
}

/// Whether the submenu at `sub` lies over the menu at `menu`.
pub fn covers(menu: Rangef, sub: Rangef) -> bool {
    sub.min < menu.max - 1.0 && sub.max > menu.min + 1.0
}

/// A row titled `title` that opens `add` at the side with room, or under
/// the row when there is no room at either side. Returns what `add`
/// returned.
pub fn show<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> Option<R>) -> Option<R> {
    let id = Id::new(("claude-deck-side-menu", title));
    let memory: Memory = ui.ctx().data(|data| data.get_temp(id)).unwrap_or_default();
    let mut memory = for_pass(memory, ui.ctx().cumulative_pass_nr());
    let menu = ui.max_rect().x_range();
    let window = ui.ctx().content_rect().x_range();
    let picked = match side(menu, window, memory.width) {
        side @ (Side::Right | Side::Left) => {
            let (arrow, align) = if side == Side::Right {
                (OPEN_RIGHT, RectAlign::RIGHT_START)
            } else {
                (OPEN_LEFT, RectAlign::LEFT_START)
            };
            let my_id = ui.next_auto_id();
            let open = MenuState::from_ui(ui, |state, _| {
                state.open_item == Some(SubMenu::id_from_widget_id(my_id))
            });
            let inactive = ui.style().visuals.widgets.inactive;
            if open {
                ui.style_mut().visuals.widgets.inactive = ui.style().visuals.widgets.open;
            }
            let response = ui.add(egui::Button::new(title).right_text(arrow));
            ui.style_mut().visuals.widgets.inactive = inactive;
            flyout(ui, &response, align, |ui| {
                let picked = add(ui);
                let sub = ui.min_rect().x_range();
                memory.width = Some(sub.span());
                if covers(menu, sub) {
                    memory.open = true;
                    ui.ctx().request_repaint();
                }
                picked
            })
            .and_then(|shown| shown.inner)
        }
        Side::Under => {
            let arrow = if memory.open { OPEN_DOWN } else { OPEN_RIGHT };
            if ui.add(egui::Button::new(title).right_text(arrow)).clicked() {
                memory.open = !memory.open;
            }
            if memory.open {
                ui.indent(id, add).inner
            } else {
                None
            }
        }
    };
    ui.ctx().data_mut(|data| data.insert_temp(id, memory));
    picked
}

/// egui's `SubMenu::show` (0.36.1) with the side as a parameter and no
/// other side to fall back to: hover opens it, a click or Enter toggles it,
/// a pick closes the menu, and it stays open while the pointer moves
/// towards it.
fn flyout<R>(
    ui: &Ui,
    button_response: &Response,
    align: RectAlign,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let frame = Frame::menu(ui.style());
    let id = SubMenu::id_from_widget_id(button_response.id);

    let (open_item, menu_id) = MenuState::from_ui(ui, |state, stack| (state.open_item, stack.id));
    let menu_config = MenuConfig::find(ui);

    let menu_root_response = ui.ctx().read_response(menu_id)?;
    let hover_pos = ui.ctx().pointer_hover_pos();
    let menu_rect = menu_root_response.rect - frame.total_margin();
    let is_hovering_menu = hover_pos.is_some_and(|pos| {
        ui.ctx().layer_id_at(pos) == Some(menu_root_response.layer_id) && menu_rect.contains(pos)
    });

    let is_any_open = open_item.is_some();
    let mut is_open = open_item == Some(id);
    let was_open = is_open;
    let mut set_open = None;

    let button_rect = button_response
        .rect
        .expand2(ui.style().spacing.item_spacing / 2.0);
    let is_hovered = hover_pos.is_some_and(|pos| button_rect.contains(pos));

    // Enter and Space toggle an open submenu; a pointer click keeps it open.
    let clicked = button_response.clicked();
    let clicked_by_pointer = button_response.clicked_by(PointerButton::Primary);
    if ui.is_enabled() && is_open && clicked && !clicked_by_pointer {
        set_open = Some(false);
        is_open = false;
    }

    let should_open = ui.is_enabled() && ((!was_open && clicked) || (is_hovered && !is_any_open));
    if should_open {
        set_open = Some(true);
        is_open = true;
        MenuState::from_id(ui.ctx(), menu_id, |state| state.open_item = None);
    }

    let gap = frame.total_margin().sum().x / 2.0 + 2.0;
    let mut response = button_response.clone();
    let expand = Vec2::new(0.0, frame.total_margin().sum().y / 2.0);
    response.interact_rect = response.interact_rect.expand2(expand);

    let popup_response = Popup::from_response(&response)
        .id(id)
        .open(is_open)
        .align(align)
        .align_alternatives(&[])
        .layout(Layout::top_down_justified(Align::Min))
        .gap(gap)
        .style(menu_config.style.clone())
        .frame(frame)
        .close_behavior(PopupCloseBehavior::IgnoreClicks)
        .info(
            UiStackInfo::new(UiKind::Menu)
                .with_tag_value(MenuConfig::MENU_CONFIG_TAG, menu_config.clone()),
        )
        .show(|ui| {
            if button_response.clicked() || button_response.is_pointer_button_down_on() {
                ui.ctx().move_to_top(ui.layer_id());
            }
            content(ui)
        });

    if let Some(popup_response) = &popup_response {
        let is_deepest = MenuState::is_deepest_open_sub_menu(ui.ctx(), id);
        let clicked_outside = is_deepest
            && popup_response.response.clicked_elsewhere()
            && menu_root_response.clicked_elsewhere();
        let clicked_inside = is_deepest
            && !button_response.clicked()
            && ui.ctx().input(|i| i.pointer.any_click())
            && hover_pos.is_some_and(|pos| popup_response.response.interact_rect.contains(pos));
        let click_close = match menu_config.close_behavior {
            PopupCloseBehavior::CloseOnClick => clicked_outside || clicked_inside,
            PopupCloseBehavior::CloseOnClickOutside => clicked_outside,
            PopupCloseBehavior::IgnoreClicks => false,
        };
        if click_close {
            set_open = Some(false);
            ui.close();
        }

        let moving_towards = ui.input(|i| {
            i.pointer
                .is_moving_towards_rect(&popup_response.response.rect)
        });
        if moving_towards {
            ui.request_repaint();
        }
        let hovering_other_entry = is_open
            && !is_hovered
            && !popup_response.response.contains_pointer()
            && !moving_towards
            && is_hovering_menu;

        if popup_response.response.should_close() {
            ui.close();
        }
        if hovering_other_entry {
            set_open = Some(false);
        }
        if ui.will_parent_close() {
            ui.data_mut(|data| data.remove_by_type::<MenuState>());
        }
    }

    if let Some(set_open) = set_open {
        MenuState::from_id(ui.ctx(), menu_id, |state| {
            state.open_item = set_open.then_some(id);
        });
    }
    popup_response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(min: f32, max: f32) -> Rangef {
        Rangef::new(min, max)
    }

    #[test]
    fn a_submenu_opens_at_the_side_with_room_and_under_the_row_when_none_has() {
        let window = range(0.0, 1020.0);
        // The real menu of 2026-12-14: 260 to 630, a submenu 410 wide.
        assert_eq!(side(range(260.0, 630.0), window, Some(410.0)), Side::Under);
        assert_eq!(side(range(500.0, 900.0), window, Some(410.0)), Side::Left);
        assert_eq!(side(range(260.0, 630.0), window, Some(300.0)), Side::Right);
        assert_eq!(side(range(260.0, 630.0), window, None), Side::Right);
        // Room on neither side: the menu is wider than the space left of it.
        assert_eq!(side(range(100.0, 700.0), window, Some(400.0)), Side::Under);
        // A menu at the right edge opens its submenu to the left.
        assert_eq!(side(range(600.0, 1000.0), window, Some(300.0)), Side::Left);
    }

    #[test]
    fn the_items_under_the_row_fold_when_the_menu_closes() {
        let shown = Memory {
            width: Some(410.0),
            open: true,
            pass: Some(10),
        };
        let next = for_pass(shown, 11);
        assert!(next.open, "the menu stays open from pass to pass");
        assert_eq!(next.pass, Some(11));
        let later = for_pass(shown, 40);
        assert!(!later.open, "a menu opened again starts folded");
        assert_eq!(later.width, Some(410.0), "the width is kept");
        assert!(!for_pass(Memory::default(), 5).open);
    }

    #[test]
    fn a_submenu_pushed_over_the_menu_covers_it() {
        let menu = range(260.0, 630.0);
        assert!(covers(menu, range(274.0, 686.0)));
        assert!(!covers(menu, range(630.0, 900.0)));
        assert!(!covers(menu, range(0.0, 260.0)));
    }
}
