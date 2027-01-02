//! The sub-sessions of the picked chat under its title, on every page: a
//! line with their number and the icons of the three views, and a row for
//! each; or only small buttons, with the icons at the end of their first
//! line. An arrow at the start folds them to the line with their number
//! (`fold`).

use egui::{pos2, Rect, ScrollArea, Sense, Ui, UiBuilder};

use crate::core::ui_bridge::HostChannel;

use super::super::list;
use super::super::model::Line;
use super::super::note;
use super::super::rows::{self, Look};
use super::super::sizes;
use super::super::window::{DeckUi, Pick};
use super::lay::{head_high, Block, PAD_RIGHT};
use super::view::{self, Side, View};
use super::{fold, has_keys, note_area};

/// The bar at the row of the picked one while the keyboard is elsewhere.
const BAR: f32 = 3.0;

fn pick_of(line: &Line) -> Option<Pick> {
    match line {
        Line::Chat(row) => Some(Pick::Chat(row.chat.id.to_string())),
        _ => None,
    }
}

/// Draws the block in `rect`, between the title and the names of the pages.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    block: &Block,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    note_area(ui, state, Some(rect));
    let list = &block.family;
    let view = look.settings.subs_right;
    let as_line = block.folded || view != View::Buttons;
    let head = rect.with_max_y(rect.top() + head_high(look));
    let mut below = rect;
    if as_line {
        below.min.y = head.bottom();
    }
    // The picked line went, or another chat is shown now.
    let picks = |pick: &Pick| {
        list.rows
            .iter()
            .any(|line| pick_of(line).as_ref() == Some(pick))
    };
    // The key → unfolds them for the next frame, and then they have it.
    let folded = fold::is_folded(state, Side::Right, &list.main);
    if folded || !state.selected.as_ref().is_some_and(picks) {
        state.subs.focused = false;
    }
    let right = rect.right() - PAD_RIGHT;
    let about = (list.main.as_str(), list.rows.len(), block.inside);
    if block.folded {
        fold::at_right(ui, head, about, as_line, look, state);
        view::icons(ui, (right, rect.top()), look, state);
        return;
    }
    let whole = ui.max_rect();
    let mut part = ui.new_child(UiBuilder::new().id_salt("fleet-subs").max_rect(below));
    part.set_clip_rect(below.intersect(ui.clip_rect()));
    let shown = ScrollArea::vertical()
        .id_salt(("fleet-subs", &list.main))
        .auto_shrink(false)
        .show(&mut part, |ui| all(ui, block, whole, look, state, to_host));
    sizes::scrolled(&part, shown);
    fold::at_right(ui, head, about, as_line, look, state);
    view::icons(ui, (right, rect.top()), look, state);
}

fn all(
    ui: &mut Ui,
    block: &Block,
    whole: Rect,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let had_keys = has_keys(state);
    let before = state.selected.clone();
    let as_buttons = look.settings.subs_right == View::Buttons;
    let size = egui::vec2(ui.available_width(), block.inner);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(area);
    let from = area.min.to_vec2();
    let note = block.note.map(|note| note.translate(from));
    let mut resting = None;
    let mut menu_found = false;
    let mut hit = false;
    let picked = state.selected.clone();
    // Picked elsewhere, the row comes into view here too, once.
    let another = picked != state.subs.seen;
    state.subs.spots.clear();
    for (line, place) in block.family.rows.iter().zip(&block.places) {
        let row = place.translate(from);
        let pick = pick_of(line);
        if let Some(pick) = pick.clone().filter(|_| as_buttons) {
            state.subs.spots.push((pick, row, 0));
        }
        let is_picked = pick.is_some() && pick == picked;
        menu_found |= had_keys && pick.is_some() && pick == state.menu_for;
        if is_picked && another && !had_keys {
            ui.scroll_to_rect(row, None);
        }
        if !ui.is_rect_visible(row) {
            if had_keys {
                sizes::picked(ui, row, is_picked, &mut state.scroll_to_selected);
                note::end_hidden(ui, row, line, state);
            }
            continue;
        }
        let Line::Chat(chat) = line else {
            continue;
        };
        if list::single(ui, &painter, (row, note), chat, look, state, to_host) {
            resting = Some((row, &chat.chat, chat.note.as_deref()));
        }
        let eye = rows::eye_rect(row, look.settings);
        let on_eye = !as_buttons && ui.rect_contains_pointer(eye);
        hit |= ui.rect_contains_pointer(row) && !on_eye;
        if is_picked && !had_keys && !as_buttons {
            let bar = row.with_max_x(row.left() + BAR);
            painter.rect_filled(bar, 0.0, look.tokens.accent);
        }
    }
    state.subs.seen.clone_from(&state.selected);
    if hit && ui.input(|i| i.pointer.any_click()) {
        if !had_keys {
            super::picked_by_mouse(state, before);
        }
        // The row that was clicked has the keyboard, not the page under it.
        state.page.focused = false;
        state.subs.focused = true;
    }
    if had_keys && !menu_found {
        state.menu_for = None;
    }
    list::hover_panel(ui, resting, whole, look, state);
}

/// The top left corner of the block in the right part.
pub fn place(page: Rect, title: f32, high: f32) -> Rect {
    let top = page.top() + title;
    Rect::from_min_max(pos2(page.left(), top), pos2(page.right(), top + high))
}
