//! The grey "no window" sign after a chat's name. With "Only open windows"
//! on, the list also shows kept chats and chats that wait for you, and some
//! of them have no window of their own; the sign tells them apart, so a
//! click that opens the main Claude window is no surprise (Principle 1).
//! It shows only while that setting is on, on PC chats; mini mode, server
//! chats and forks in a terminal show none.

use egui::{pos2, vec2, Id, Painter, Rect, Response, Stroke, StrokeKind};

use crate::core::theme::Tokens;

use super::model::ChatLine;
use super::scale::Tips;

pub const TIP: &str = "No window of its own. A click opens it in the main Claude window.";

const SIZE: f32 = 12.0;
const GAP: f32 = 6.0;

/// The width the sign takes with its gap; 0 for a row without it.
pub fn width(line: &ChatLine) -> f32 {
    if line.no_window {
        SIZE + GAP
    } else {
        0.0
    }
}

/// Paints the sign at `left` on the text's `middle`: a small window frame
/// crossed out. Notes its place for the tooltip; returns the width used.
pub fn paint(
    painter: &Painter,
    (left, middle): (f32, f32),
    line: &ChatLine,
    tokens: &Tokens,
) -> f32 {
    if !line.no_window {
        return 0.0;
    }
    let colour = tokens.text_secondary;
    let stroke = Stroke::new(1.0, colour);
    let box_ = Rect::from_min_size(pos2(left, middle - SIZE / 2.0), vec2(SIZE, SIZE));
    let frame = Rect::from_min_max(
        pos2(box_.left() + 1.0, box_.top() + 2.0),
        pos2(box_.right() - 1.0, box_.bottom() - 2.0),
    );
    painter.rect_stroke(frame, 1.5, stroke, StrokeKind::Inside);
    painter.hline(frame.x_range(), frame.top() + 2.5, stroke);
    painter.line_segment(
        [
            pos2(box_.left() + 0.5, box_.bottom() - 0.5),
            pos2(box_.right() - 0.5, box_.top() + 0.5),
        ],
        Stroke::new(1.3, colour),
    );
    painter
        .ctx()
        .data_mut(|data| data.insert_temp(tip_id(&line.chat.id), box_));
    SIZE + GAP
}

fn tip_id(id: &str) -> Id {
    Id::new(("cd-no-window", id))
}

/// The sign's tooltip while the mouse is on it.
pub fn tip(response: &Response, line: &ChatLine) {
    if !line.no_window {
        return;
    }
    let sign = response
        .ctx
        .data(|data| data.get_temp::<Rect>(tip_id(&line.chat.id)));
    let on = sign
        .zip(response.hover_pos())
        .is_some_and(|(rect, at)| rect.contains(at));
    if on {
        response.clone().tip(TIP);
    }
}
