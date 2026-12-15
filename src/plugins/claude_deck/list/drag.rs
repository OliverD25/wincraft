//! Dragging a chat or group in the list: the drop line, the row lifted under the mouse, scrolling at the edges and the drop.

use egui::epaint::Shadow;
use egui::{pos2, vec2, Id, Key, LayerId, Order, Painter, Pos2, Rect, Ui};

use super::super::drop::{self, Placed};
use super::super::edit;
use super::super::model::Line;
use super::super::rows::{self, GroupState, Look};
use super::super::window::{DeckUi, Pick};

/// A dragged row sits this far right of its place, as on the design page.
const LIFT: f32 = 10.0;
/// Near the top or bottom edge, a drag scrolls the list.
const EDGE: f32 = 24.0;
const EDGE_STEP: f32 = 8.0;

/// While a chat or group is dragged: the drop line where it would land,
/// the row lifted under the mouse, scrolling at the edges, and the drop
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
    let Some(at) = at.filter(|_| !esc) else {
        if esc || !down {
            state.drag = None;
            // The Esc that stopped the drag is not the list's.
            state.renamed |= esc;
        }
        return;
    };
    let spot = match &pick {
        Pick::Chat(_) => drop::chat_spot(placed, at.y).map(|(spot, y)| (Some(spot), None, y)),
        Pick::Group(_) => drop::group_spot(placed, at.y).map(|(spot, y)| (None, Some(spot), y)),
        Pick::Cold | Pick::Add => None,
    };
    if !down {
        state.drag = None;
        match (&pick, spot) {
            (Pick::Chat(key), Some((Some(spot), _, _))) => {
                edit::place_chat(&mut state.saved, key, &spot);
                let now = crate::core::claude_sessions::now_ms();
                state.saved.warm.insert(key.clone(), now);
            }
            (Pick::Group(id), Some((_, Some(spot), _))) => {
                edit::place_group(&mut state.saved, id, &spot)
            }
            _ => {}
        }
        return;
    }
    let layer = LayerId::new(Order::Tooltip, Id::new("cd-drag"));
    let painter = ui.ctx().layer_painter(layer).with_clip_rect(ui.clip_rect());
    if let Some((_, _, y)) = spot {
        rows::drop_line(&painter, area, y, look.tokens);
    }
    lifted(&painter, area, at, lines, &pick, look);
    let clip = ui.clip_rect();
    if at.y < clip.top() + EDGE {
        ui.scroll_with_delta(vec2(0.0, EDGE_STEP));
    } else if at.y > clip.bottom() - EDGE {
        ui.scroll_with_delta(vec2(0.0, -EDGE_STEP));
    }
    ui.ctx().request_repaint();
}

/// The dragged line, drawn raised under the mouse.
fn lifted(painter: &Painter, area: Rect, at: Pos2, lines: &[Line], pick: &Pick, look: &Look) {
    let found = lines
        .iter()
        .enumerate()
        .find(|(_, line)| match (line, pick) {
            (Line::Chat(c), Pick::Chat(key)) => c.depth == 0 && !c.hidden && c.chat.id == *key,
            (Line::Group(g), Pick::Group(id)) => g.key == *id,
            _ => false,
        });
    let Some((index, line)) = found else {
        return;
    };
    let height = rows::body(
        line,
        Rect::from_min_size(
            Pos2::ZERO,
            vec2(1.0, rows::height(line, index == 0, look.settings.text)),
        ),
    )
    .height();
    let rect = Rect::from_min_size(
        pos2(area.left() + LIFT, at.y - height / 2.0),
        vec2(area.width() - LIFT, height),
    );
    let tokens = look.tokens;
    if tokens.shadows {
        let shadow = Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: tokens.palette_shadow,
        };
        painter.add(shadow.as_shape(rect, 4));
    }
    painter.rect_filled(rect, 4.0, tokens.elevated_bg);
    match line {
        Line::Chat(c) => {
            rows::chat(painter, rect, c, look, false, false, None);
        }
        Line::Group(g) => {
            rows::group(painter, rect, g, look, GroupState::default());
        }
        _ => {}
    }
}
