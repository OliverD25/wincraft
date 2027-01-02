//! Dragging a chat or group in the list: what shows where it lands, the card at
//! the mouse (`card`), scrolling at the edges and the drop.
//! A favorite moves only inside the Favorites group, and while it is held
//! the rows already show the numbers they would get.

use egui::{vec2, Key, Painter, Pos2, Rect, Ui};

use super::super::drop::{self, Placed, Shows};
use super::super::edit;
use super::super::favorites;
use super::super::group_order;
use super::super::has_quick_numbers;
use super::super::model::Line;
use super::super::order::ALL_ID;
use super::super::own_order;
use super::super::rows::{self, Look};
use super::super::scale;
use super::super::window::{DeckUi, Pick};
use super::card;

/// Near the top or bottom edge, a drag scrolls the list.
const EDGE: f32 = 24.0;
const EDGE_STEP: f32 = 8.0;

/// Where a held line would land.
enum Lands {
    Chat(drop::ChatSpot),
    Group(edit::GroupSpot, f32),
}

impl Lands {
    fn shows(&self) -> Shows {
        match self {
            Lands::Chat(spot) => spot.shows,
            Lands::Group(_, y) => Shows::Line(*y),
        }
    }
}

/// While a chat or group is dragged: the group or the place where it would land,
/// the card at the mouse, scrolling at the edges, and the drop
/// when the button is let go. Esc stops the drag.
pub(super) fn dragging(
    ui: &Ui,
    area: Rect,
    lines: &[Line],
    placed: &[Placed],
    look: &Look,
    state: &mut DeckUi,
) {
    let Some(pick) = state.drag.clone() else {
        return;
    };
    let (down, at, esc) = ui.input(|i| {
        (
            i.pointer.primary_down(),
            i.pointer.latest_pos(),
            i.key_pressed(Key::Escape),
        )
    });
    let at = at.map(|at| scale::from_window(ui, at));
    let Some(at) = at.filter(|_| !esc) else {
        if esc || !down {
            state.drag = None;
            // The Esc that stopped the drag is not the list's.
            state.renamed |= esc;
        }
        return;
    };
    let favorite = match &pick {
        Pick::Chat(key) if state.favorites.contains(key) => Some(key.clone()),
        _ => None,
    };
    if favorite.is_some() {
        favorite_drag(ui, area, (at, down), lines, placed, look, state);
        return;
    }
    let spot = match &pick {
        Pick::Chat(key) => drop::chat_spot(placed, key, at.y).map(Lands::Chat),
        Pick::Group(_) => drop::group_spot(placed, at.y).map(|(spot, y)| Lands::Group(spot, y)),
        Pick::Add | Pick::Space(_) => None,
        Pick::HiddenSubs(_) | Pick::Forgotten | Pick::Sub { .. } => None,
    };
    if !down {
        state.drag = None;
        match (&pick, spot) {
            (Pick::Chat(key), Some(Lands::Chat(to))) => dropped(state, key, to),
            (Pick::Group(id), Some(Lands::Group(spot, _))) => {
                edit::place_group(&mut state.saved, id, &spot)
            }
            _ => {}
        }
        return;
    }
    let painter = scale::over(ui, "cd-drag").with_clip_rect(ui.clip_rect());
    let shows = spot.as_ref().map(Lands::shows);
    if let Some(Shows::Group(top, bottom)) = shows {
        rows::drop_group(
            &painter,
            area.with_min_y(top).with_max_y(bottom),
            look.tokens,
        );
    }
    if let Some(Shows::Line(y)) = shows {
        rows::drop_line(&painter, area, y, look.tokens);
    }
    if let Some(line) = held(lines, &pick) {
        let free = card::kept_free(placed, shows);
        card::draw(&painter, area, (at, free), line, None, look);
    }
    let clip = ui.clip_rect();
    if at.y < clip.top() + EDGE {
        ui.scroll_with_delta(vec2(0.0, EDGE_STEP));
    } else if at.y > clip.bottom() - EDGE {
        ui.scroll_with_delta(vec2(0.0, -EDGE_STEP));
    }
    ui.ctx().request_repaint();
}

fn dropped(state: &mut DeckUi, key: &str, to: drop::ChatSpot) {
    let Some(spot) = to.spot else {
        return;
    };
    if to.group == ALL_ID {
        edit::move_to(&mut state.saved, key, ALL_ID);
    } else if own_order::settle(state) {
        group_order::place(&mut state.saved, key, &to.group, &spot);
    }
}

/// A favorite held by the mouse: the drop line among the favorites, the
/// numbers the rows would get, the card, and the move on release.
fn favorite_drag(
    ui: &Ui,
    area: Rect,
    (at, down): (Pos2, bool),
    lines: &[Line],
    placed: &[Placed],
    look: &Look,
    state: &mut DeckUi,
) {
    let Some(Pick::Chat(key)) = state.drag.clone() else {
        return;
    };
    let key = key.as_str();
    let spot = drop::favorite_spot(placed, at.y);
    if !down {
        state.drag = None;
        if let Some((before, _)) = spot {
            favorites::drop_at(state, key, before.as_deref());
        }
        return;
    }
    let painter = scale::over(ui, "cd-drag").with_clip_rect(ui.clip_rect());
    let mut order = state.favorites.list.clone();
    if let Some((before, y)) = &spot {
        rows::drop_line(&painter, area, *y, look.tokens);
        let from = order.iter().position(|id| id == key);
        if let Some(moving) = from.map(|from| order.remove(from)) {
            let to = before
                .as_ref()
                .and_then(|other| order.iter().position(|id| id == other))
                .unwrap_or(order.len());
            order.insert(to, moving);
        }
    }
    renumber(&painter, area, lines, placed, (&order, key), look);
    let own = order.iter().position(|id| id == key);
    let number = own.and_then(|at| number_at(at, look));
    if let Some(line) = held(lines, &Pick::Chat(key.to_string())) {
        let free = card::kept_free(placed, spot.map(|(_, y)| Shows::Line(y)));
        card::draw(&painter, area, (at, free), line, number, look);
    }
    ui.ctx().request_repaint();
}

/// The number a favorite would have at place `at`, when numbers show.
fn number_at(at: usize, look: &Look) -> Option<usize> {
    let shown = look.settings.quick_numbers && has_quick_numbers();
    (shown && at < favorites::NUMBERED).then_some(at)
}

/// Paints each favorite's badge with the number it would have in `order`.
fn renumber(
    painter: &Painter,
    area: Rect,
    lines: &[Line],
    placed: &[Placed],
    (order, held): (&[String], &str),
    look: &Look,
) {
    for (line, place) in lines.iter().zip(placed) {
        let Line::Chat(c) = line else {
            continue;
        };
        if c.depth != 0 || c.badge.is_none() || c.chat.id == held {
            continue;
        }
        let Some(index) = order.iter().position(|id| *id == c.chat.id) else {
            continue;
        };
        let row = Rect::from_x_y_ranges(area.x_range(), place.top..=place.bottom);
        // The box has a clear colour, and the old number is under it.
        let old = favorites::draw::badge_rect(row);
        painter.rect_filled(old, 4.0, look.tokens.window_bg);
        favorites::draw::badge(painter, row, number_at(index, look), look.tokens);
    }
}

/// The dragged line.
fn held<'a>(lines: &'a [Line], pick: &Pick) -> Option<&'a Line> {
    lines.iter().find(|line| match (line, pick) {
        (Line::Chat(c), Pick::Chat(key)) => c.depth == 0 && !c.hidden && c.chat.id == *key,
        (Line::Group(g), Pick::Group(id)) => g.key == *id,
        _ => false,
    })
}
