//! The list of sub-sessions at the bottom of the right part, under every
//! page: a title that folds it, and a row of the list for each.

use std::sync::Arc;

use egui::{pos2, vec2, CursorIcon, Rect, ScrollArea, Sense, Ui, UiBuilder};

use crate::core::theme;
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::family;
use super::super::list;
use super::super::model::Line;
use super::super::note;
use super::super::rows::{self, chevron, cut, put, Look, CHEVRON};
use super::super::sizes;
use super::super::window::{DeckUi, Pick};
use super::{has_keys, note_area, words, Family};

const TITLE: f32 = 32.0;
const NAME: f32 = 13.0;
const SMALL: f32 = 12.0;
const PAD: f32 = 12.0;
const PAD_RIGHT: f32 = 10.0;
const GAP: f32 = 6.0;
const UNDER: f32 = 6.0;
/// It takes at most this part of the height under the tabs, then it scrolls.
const MOST: f32 = 0.4;
/// The bar at the row of the picked one while the keyboard is elsewhere.
const BAR: f32 = 3.0;

fn height_of(line: &Line, state: &DeckUi, look: &Look) -> f32 {
    let noting = state.noting.as_ref().filter(|_| has_keys(state));
    let noting = noting.map(|noting| noting.id.as_str());
    rows::height(line, false, look.settings.two_lines()) + note::extra(line, noting)
}

/// The list for what the right part shows, and the height it takes of
/// `page`. Nothing for a chat with no sub-sessions.
pub fn room(ui: &Ui, state: &mut DeckUi, page: Rect, look: &Look) -> Option<(Arc<Family>, f32)> {
    let Some(family) = super::family(state, look.now) else {
        state.subs.focused = false;
        note_area(ui, state, None);
        return None;
    };
    if state.saved.subs_folded {
        state.subs.focused = false;
        return Some((family, TITLE));
    }
    let rows: f32 = family
        .rows
        .iter()
        .map(|line| height_of(line, state, look))
        .sum();
    let most = (page.height() * MOST).max(TITLE).floor();
    Some((family, (TITLE + rows + UNDER).min(most)))
}

fn pick_of(line: &Line) -> Option<Pick> {
    match line {
        Line::Chat(row) => Some(Pick::Chat(row.chat.id.to_string())),
        line => family::pick_of(line),
    }
}

/// Draws the list in `rect`, under the page.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    list: &Family,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    note_area(ui, state, Some(rect));
    let tokens = look.tokens;
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, tokens.panel_bg);
    let edge = theme::line(ui.ctx(), tokens.border);
    painter.hline(rect.x_range(), rect.top() + 0.5, edge);
    title(ui, rect, list, look, state);
    if state.saved.subs_folded {
        return;
    }
    // The picked line went, or another chat is shown now.
    let picks = |pick: &Pick| {
        list.rows
            .iter()
            .any(|line| pick_of(line).as_ref() == Some(pick))
    };
    if !state.selected.as_ref().is_some_and(picks) {
        state.subs.focused = false;
    }
    let whole = ui.max_rect();
    let below = rect.with_min_y(rect.top() + TITLE);
    let mut part = ui.new_child(UiBuilder::new().id_salt("fleet-subs").max_rect(below));
    part.set_clip_rect(below.intersect(ui.clip_rect()));
    let shown = ScrollArea::vertical()
        .id_salt(("fleet-subs", &list.main))
        .auto_shrink(false)
        .show(&mut part, |ui| all(ui, list, whole, look, state, to_host));
    sizes::scrolled(&part, shown);
}

fn title(ui: &Ui, rect: Rect, list: &Family, look: &Look, state: &mut DeckUi) {
    let tokens = look.tokens;
    let line = rect.with_max_y(rect.top() + TITLE);
    let id = ui.id().with("fleet-subs-title");
    let response = ui
        .interact(line, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        state.saved.subs_folded = !state.saved.subs_folded;
        ui.ctx().request_repaint();
    }
    let painter = ui.painter().with_clip_rect(line);
    let middle = line.center().y;
    let colour = if response.hovered() {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let left = line.left() + PAD;
    let folded = state.saved.subs_folded;
    chevron(&painter, pos2(left, middle - CHEVRON / 2.0), folded, colour);
    let count = list.count.to_string();
    let count = text::job(&count, theme::regular(SMALL), tokens.text_secondary, None);
    let count = painter.layout_job(count);
    let right = line.right() - PAD_RIGHT - count.size().x;
    put(&painter, right, middle, count);
    let left = left + CHEVRON + GAP;
    let name = words::title(&list.name);
    let name = text::job(&name, theme::semibold(NAME), tokens.text_primary, None);
    let name = cut(&painter, name, right - GAP - left);
    put(&painter, left, middle, name);
}

fn all(
    ui: &mut Ui,
    list: &Family,
    whole: Rect,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let had_keys = has_keys(state);
    let before = state.selected.clone();
    let heights: Vec<f32> = list
        .rows
        .iter()
        .map(|line| height_of(line, state, look))
        .collect();
    let high = heights.iter().sum::<f32>() + UNDER;
    let size = vec2(ui.available_width(), high);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(area);
    let mut top = area.top();
    let mut resting = None;
    let mut menu_found = false;
    let mut hit = false;
    let picked = state.selected.clone();
    // Picked elsewhere, the row comes into view here too, once.
    let another = picked != state.subs.seen;
    for (line, high) in list.rows.iter().zip(heights) {
        let row = Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), high));
        top += high;
        let pick = pick_of(line);
        let is_picked = pick.is_some() && pick == picked;
        menu_found |= had_keys && pick.is_some() && pick == state.menu_for;
        if is_picked && another && !had_keys {
            ui.scroll_to_rect(row, None);
        }
        if !ui.is_rect_visible(row) {
            if had_keys {
                sizes::picked(ui, row, is_picked, &mut state.scroll_to_selected);
                note::end_hidden(line, state);
            }
            continue;
        }
        match line {
            Line::Chat(chat) => {
                if list::single(ui, &painter, row, chat, look, state, to_host) {
                    resting = Some((row, &chat.chat, chat.note.as_deref()));
                }
                let on_eye = ui.rect_contains_pointer(rows::eye_rect(row, look.settings));
                hit |= ui.rect_contains_pointer(row) && !on_eye;
                if is_picked && !had_keys {
                    let bar = row.with_max_x(row.left() + BAR);
                    painter.rect_filled(bar, 0.0, look.tokens.accent);
                }
            }
            Line::Outside(more) => {
                family::outside(ui, &painter, row, more, look, state);
                hit |= ui.rect_contains_pointer(row);
            }
            _ => {}
        }
    }
    state.subs.seen.clone_from(&state.selected);
    if hit && ui.input(|i| i.pointer.any_click()) {
        if !had_keys {
            super::picked_by_mouse(state, before);
        }
        // The row that was clicked has the keyboard, not the page above it.
        state.page.focused = false;
        state.subs.focused = true;
    }
    if had_keys && !menu_found {
        state.menu_for = None;
    }
    list::hover_panel(ui, resting, whole, look, state);
}
