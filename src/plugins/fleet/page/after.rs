//! What stands right after a page's name in the row of names: a count, or
//! the flag of a project with no active goal.

use egui::{pos2, vec2, Painter, Pos2, Rect};

use crate::core::theme::Tokens;
use crate::ui::widgets::icons::{self, Icon};

use super::super::news::draw::Badge;

const FLAG: f32 = 13.0;

pub enum After {
    Count(Badge),
    NoGoal,
}

impl After {
    pub fn width(&self) -> f32 {
        match self {
            After::Count(badge) => badge.width,
            After::NoGoal => FLAG,
        }
    }

    /// `at`: the middle of its left end.
    pub fn paint(self, painter: &Painter, at: Pos2, tokens: &Tokens) {
        match self {
            After::Count(badge) => badge.paint(painter, at, tokens.accent),
            After::NoGoal => {
                let corner = pos2(at.x, at.y - FLAG / 2.0);
                let rect = Rect::from_min_size(corner, vec2(FLAG, FLAG));
                icons::paint(painter, rect, Icon::Flag, tokens.accent);
            }
        }
    }
}
