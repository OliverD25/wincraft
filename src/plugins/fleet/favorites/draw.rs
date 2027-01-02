//! How favorites look: the number badge at the very left of a row in the
//! Favorites group, and the small star in the group's header. Sizes are
//! the design page's: an 18 px box, radius 4, a 12 px digit.

use std::f32::consts::PI;

use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

use crate::core::app::app;
use crate::core::quick_pins;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::model::ChatLine;
use super::Badge;

pub const BADGE: f32 = 18.0;
const RADIUS: f32 = 4.0;
const DIGIT: f32 = 12.0;
/// The space between the badge and the row's chevron or tree lines.
const GAP: f32 = 5.0;
/// The badge's top in a row: centred in the first 22 px line.
const TOP: f32 = 2.0;
const PAD_LEFT: f32 = 12.0;
pub const STAR: f32 = 11.0;

/// The room a row's badge takes at its left, gap included; 0 for a row
/// with no badge.
pub fn lead(line: &ChatLine) -> f32 {
    room(line.badge.is_some())
}

/// The same, for a line that is no chat's row.
pub fn room(badge: bool) -> f32 {
    if badge {
        BADGE + GAP
    } else {
        0.0
    }
}

/// The row without the badge's room: what the rest of the row is drawn in.
pub fn shifted(row: Rect, line: &ChatLine) -> Rect {
    Rect::from_min_max(pos2(row.left() + lead(line), row.top()), row.max)
}

/// The badge's box in a row.
pub fn badge_rect(row: Rect) -> Rect {
    Rect::from_min_size(
        pos2(row.left() + PAD_LEFT, row.top() + TOP),
        vec2(BADGE, BADGE),
    )
}

/// The row that has its badge at `corner`.
pub fn row_of_badge(corner: Pos2) -> Rect {
    Rect::from_min_size(corner - vec2(PAD_LEFT, TOP), vec2(PAD_LEFT + BADGE, BADGE))
}

/// The Quick access place a favorite's badge names: the one it holds in
/// QuickJump, which can be another one than its place in the list. While
/// QuickJump is off, WinCraft shows the place it will have, and Fleet none.
pub fn place(line: &ChatLine) -> Option<usize> {
    let Badge::Number(at) = line.badge? else {
        return None;
    };
    let held = quick_pins::number_of(&line.chat.id);
    held_or(held, app().has_plugin("quick_jump").then_some(at))
}

fn held_or(held: Option<Option<usize>>, number: Option<usize>) -> Option<usize> {
    held.unwrap_or(number)
}

/// Paints the row's badge: a box with the key of `place`, or nothing for
/// an empty one. Returns the box when it has a number.
pub fn badge(painter: &Painter, row: Rect, place: Option<usize>, tokens: &Tokens) -> Option<Rect> {
    let slot = place?;
    let rect = badge_rect(row);
    painter.rect_filled(rect, RADIUS, tokens.hover_bg);
    painter.rect_stroke(
        rect,
        RADIUS,
        Stroke::new(1.0, tokens.border),
        StrokeKind::Inside,
    );
    let galley = painter.layout_job(text::job(
        &quick_pins::key_of_slot(slot).to_string(),
        theme::regular(DIGIT),
        tokens.text_secondary,
        None,
    ));
    let corner = rect.center() - galley.size() / 2.0;
    painter.galley(pos2(corner.x, corner.y), galley, Color32::PLACEHOLDER);
    Some(rect)
}

/// A five-pointed star filled with the accent colour, its left edge at
/// `left`, centred on `middle`. Returns its width.
pub fn star(painter: &Painter, left: f32, middle: f32, tokens: &Tokens) -> f32 {
    let centre = Pos2::new(left + STAR / 2.0, middle);
    let outer = STAR / 2.0;
    let inner = outer * 0.45;
    let points: Vec<Pos2> = (0..10)
        .map(|at| {
            let radius = if at % 2 == 0 { outer } else { inner };
            let angle = -PI / 2.0 + at as f32 * PI / 5.0;
            centre + vec2(angle.cos(), angle.sin()) * radius
        })
        .collect();
    // The star is not convex, so it is filled as a fan of triangles.
    for at in 0..points.len() {
        let next = points[(at + 1) % points.len()];
        painter.add(Shape::convex_polygon(
            vec![centre, points[at], next],
            tokens.accent,
            Stroke::NONE,
        ));
    }
    STAR
}

#[cfg(test)]
mod tests {
    use super::held_or;

    #[test]
    fn the_badge_names_the_place_the_chat_really_holds() {
        assert_eq!(held_or(Some(Some(4)), Some(0)), Some(4), "a pin took 1");
        assert_eq!(held_or(Some(None), Some(0)), None, "it holds none");
        assert_eq!(held_or(None, Some(0)), Some(0), "WinCraft, QuickJump off");
        assert_eq!(held_or(None, None), None);
    }
}
