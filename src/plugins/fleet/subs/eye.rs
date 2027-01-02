//! The eye of a sub-session at the right, and the small fork with a number
//! after the name of a chat that has some.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{pos2, vec2, Color32, Galley, Painter, Rect, Shape, Stroke};

use deck_engine::list::subs::Eye;

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::model::ChatLine;
use super::super::rows::put;

const HALF: f32 = 7.0;
const HIGH: f32 = 4.4;
const PUPIL: f32 = 1.9;
const FORK: f32 = 8.0;
const FORK_GAP: f32 = 4.0;
const AFTER: f32 = 6.0;
const SMALL: f32 = 12.0;

/// Open while the sub-session has a line, struck through while it has none,
/// in the accent colour when the user hid it.
pub fn paint(painter: &Painter, rect: Rect, eye: Eye, hovered: bool, tokens: &Tokens) {
    let colour = match (eye.hidden, hovered) {
        (true, _) => tokens.accent,
        (false, true) => tokens.text_primary,
        (false, false) => tokens.text_secondary,
    };
    let middle = rect.center();
    let stroke = Stroke::new(1.2, colour);
    let lid = |up: f32| {
        (-7..=7).map(move |x| {
            let x = x as f32;
            let y = HIGH * (PI * x / (2.0 * HALF)).cos();
            pos2(middle.x + x * up, middle.y - y * up)
        })
    };
    let points = lid(1.0).chain(lid(-1.0)).collect();
    painter.add(Shape::closed_line(points, stroke));
    painter.circle_filled(middle, PUPIL, colour);
    if !eye.open {
        let slash = vec2(HALF - 1.5, -HALF + 1.5);
        painter.line_segment([middle - slash, middle + slash], stroke);
    }
}

/// How many sub-sessions a main chat has, laid out.
pub struct Sign {
    number: Option<Arc<Galley>>,
    /// With the gap after it; 0 for a chat with none.
    pub width: f32,
}

pub fn sign(painter: &Painter, line: &ChatLine, tokens: &Tokens) -> Sign {
    let count = line.subs.count;
    let number = (count > 0).then(|| {
        let font = theme::regular(SMALL);
        let job = text::job(&count.to_string(), font, tokens.text_secondary, None);
        painter.layout_job(job)
    });
    let width = number.as_ref();
    let width = width.map_or(0.0, |number| FORK + FORK_GAP + number.size().x + AFTER);
    Sign { number, width }
}

/// Paints the sign at `left`; returns the width used.
pub fn paint_sign(
    painter: &Painter,
    (left, middle): (f32, f32),
    sign: Sign,
    tokens: &Tokens,
) -> f32 {
    let Some(number) = sign.number else {
        return 0.0;
    };
    fork(
        painter,
        pos2(left, middle - FORK / 2.0),
        tokens.text_secondary,
    );
    put(painter, left + FORK + FORK_GAP, middle, number);
    sign.width
}

fn fork(painter: &Painter, at: egui::Pos2, colour: Color32) {
    let stroke = Stroke::new(1.2, colour);
    let point = |x: f32, y: f32| pos2(at.x + x, at.y + y);
    painter.line_segment([point(1.0, 0.0), point(1.0, FORK)], stroke);
    let branch = [(1.0, 5.0), (4.5, 5.0), (6.4, 4.0), (7.2, 2.2), (7.2, 0.0)];
    let branch = branch.map(|(x, y)| point(x, y)).to_vec();
    painter.add(Shape::line(branch, stroke));
}
