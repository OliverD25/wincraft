//! The line round a window as four pictures: a strip along the top and one
//! along the bottom, with the round corners, and two thin ones at the sides.
//! Four strips instead of one picture as large as the window: a window on a
//! 4K monitor would need 33 MB for it.

use egui::Color32;

use crate::core::canvas::{Area, Canvas};
use crate::core::monitors::Rect;

/// The line and the corner of a window at 100 %.
const LINE: f32 = 2.0;
const CORNER: f32 = 8.0;

/// What the line round one window looks like. Physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub rect: Rect,
    pub line: i32,
    /// 0 for square corners.
    pub corner: i32,
    pub colour: Color32,
}

impl Look {
    pub fn new(rect: Rect, scale: f32, round: bool, colour: Color32) -> Self {
        let px = |size: f32| (size * scale).round().max(1.0) as i32;
        Self {
            rect,
            line: px(LINE),
            corner: if round { px(CORNER) } else { 0 },
            colour,
        }
    }

    fn size(&self) -> (i32, i32) {
        let [left, top, right, bottom] = self.rect;
        (right - left, bottom - top)
    }

    /// The same pictures do; only the place is another.
    pub fn only_moved(&self, before: &Look) -> bool {
        let at = |look: &Look| Look {
            rect: [0, 0, look.size().0, look.size().1],
            ..*look
        };
        at(self) == at(before)
    }

    /// Where the strips stand: top, bottom, left, right. None for a window
    /// too small for a line.
    pub fn strips(&self) -> Option<[Rect; 4]> {
        let [left, top, right, bottom] = self.rect;
        let (width, height) = self.size();
        let cap = self.corner.max(self.line);
        if width <= 2 * cap || height <= 2 * cap {
            return None;
        }
        Some([
            [left, top, right, top + cap],
            [left, bottom - cap, right, bottom],
            [left, top + cap, left + self.line, bottom - cap],
            [right - self.line, top + cap, right, bottom - cap],
        ])
    }

    /// The picture of one strip.
    pub fn picture(&self, strip: Rect) -> Canvas {
        let (width, height) = self.size();
        let window = Area::new(0.0, 0.0, width as f32, height as f32);
        let (x0, y0) = (strip[0] - self.rect[0], strip[1] - self.rect[1]);
        let mut canvas = Canvas::new(strip[2] - strip[0], strip[3] - strip[1]);
        let line = self.line as f32;
        for y in 0..canvas.height {
            for x in 0..canvas.width {
                let (px, py) = ((x0 + x) as f32 + 0.5, (y0 + y) as f32 + 0.5);
                let inside = -window.distance(px, py, self.corner as f32);
                let cover = (inside + 0.5)
                    .clamp(0.0, 1.0)
                    .min((line + 0.5 - inside).clamp(0.0, 1.0));
                canvas.blend(x, y, self.colour, cover);
            }
        }
        canvas
    }
}
