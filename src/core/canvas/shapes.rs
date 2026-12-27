//! egui's shapes and bitmaps on a `Canvas`, so a small mark that is drawn
//! with an egui painter in a window looks the same on a panel without egui.

use egui::epaint::ColorMode;
use egui::{Color32, Context, Id, LayerId, Painter, Rect, Shape, Stroke};

use super::{Area, Canvas};

/// What `paint` draws with an egui painter, as shapes. Nothing is painted
/// and no fonts are read, so `paint` cannot draw text.
pub fn painted(paint: impl FnOnce(&Painter)) -> Vec<Shape> {
    let ctx = Context::default();
    let layer = LayerId::background();
    let layer = LayerId::new(layer.order, Id::new("canvas shapes"));
    paint(&Painter::new(ctx.clone(), layer, Rect::EVERYTHING));
    ctx.graphics(|graphics| {
        let entries = graphics.get(layer).into_iter();
        let entries = entries.flat_map(|list| list.all_entries());
        entries.map(|entry| entry.shape.clone()).collect()
    })
}

impl Canvas {
    /// Draws simple shapes: circles, lines, convex shapes and boxes, `scale`
    /// times as big, their zero point at (x, y). Others are left out.
    pub fn shapes(&mut self, shapes: &[Shape], (x, y): (f32, f32), scale: f32) {
        for shape in shapes {
            self.shape(shape, (x, y), scale);
        }
    }

    fn shape(&mut self, shape: &Shape, (x, y): (f32, f32), scale: f32) {
        let at = |point: &egui::Pos2| (x + point.x * scale, y + point.y * scale);
        match shape {
            Shape::Vec(more) => self.shapes(more, (x, y), scale),
            Shape::Circle(circle) => {
                let (cx, cy) = at(&circle.center);
                let radius = circle.radius * scale;
                let round =
                    |radius: f32| Area::new(cx - radius, cy - radius, 2.0 * radius, 2.0 * radius);
                self.fill(round(radius), radius, circle.fill);
                if !circle.stroke.is_empty() {
                    // egui's line stands on the edge, half on each side.
                    let width = circle.stroke.width * scale;
                    let outer = radius + width / 2.0;
                    self.outline(round(outer), outer, width, circle.stroke.color);
                }
            }
            Shape::LineSegment { points, stroke } => {
                self.line(&points.map(|point| at(&point)), *stroke, scale);
            }
            Shape::Path(path) => {
                let mut points: Vec<(f32, f32)> = path.points.iter().map(at).collect();
                if path.closed && path.fill != Color32::TRANSPARENT {
                    self.convex(&points, path.fill);
                }
                if path.closed {
                    points.extend(points.first().copied());
                }
                if let ColorMode::Solid(colour) = path.stroke.color {
                    self.line(&points, Stroke::new(path.stroke.width, colour), scale);
                }
            }
            Shape::Rect(rect) => {
                let (left, top) = at(&rect.rect.min);
                let size = rect.rect.size() * scale;
                let area = Area::new(left, top, size.x, size.y);
                let radius = f32::from(rect.corner_radius.nw) * scale;
                self.fill(area, radius, rect.fill);
                if !rect.stroke.is_empty() {
                    let width = rect.stroke.width * scale;
                    self.outline(area, radius, width, rect.stroke.color);
                }
            }
            _ => {}
        }
    }

    fn line(&mut self, points: &[(f32, f32)], stroke: Stroke, scale: f32) {
        if !stroke.is_empty() {
            self.polyline(points, stroke.width * scale, stroke.color);
        }
    }

    /// Lays a bitmap of premultiplied RGBA, `width` wide, over the canvas
    /// from (x, y), at `opacity`.
    pub fn bitmap(&mut self, rgba: &[u8], width: usize, (x, y): (i32, i32), opacity: f32) {
        let opacity = opacity.clamp(0.0, 1.0);
        for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
            let (px, py) = (x + (at % width) as i32, y + (at / width) as i32);
            if px < 0 || py < 0 || px >= self.width || py >= self.height || pixel[3] == 0 {
                continue;
            }
            let below = &mut self.pixels[(py * self.width + px) as usize];
            let rest = 1.0 - f32::from(pixel[3]) / 255.0 * opacity;
            let mix = |over: u8, shift: u32| {
                let under = f32::from((*below >> shift) as u8);
                let sum = f32::from(over) * opacity + under * rest;
                (sum.round().clamp(0.0, 255.0) as u32) << shift
            };
            *below = mix(pixel[3], 24) | mix(pixel[0], 16) | mix(pixel[1], 8) | mix(pixel[2], 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::{pos2, vec2};

    use super::*;

    const RED: Color32 = Color32::from_rgb(255, 0, 0);

    fn drawn(paint: impl FnOnce(&Painter)) -> Canvas {
        let mut canvas = Canvas::new(40, 40);
        canvas.shapes(&painted(paint), (0.0, 0.0), 2.0);
        canvas
    }

    fn solid(canvas: &Canvas, x: i32, y: i32) -> bool {
        canvas.pixel(x, y) == 0xFFFF_0000
    }

    #[test]
    fn shapes_stand_where_egui_has_them_twice_as_big() {
        let canvas = drawn(|painter| {
            painter.circle_filled(pos2(5.0, 5.0), 4.0, RED);
            let rect = Rect::from_min_size(pos2(12.0, 2.0), vec2(4.0, 4.0));
            painter.rect_filled(rect, 0.0, RED);
        });
        assert!(solid(&canvas, 10, 10), "the middle of the circle");
        assert!(solid(&canvas, 28, 8), "the middle of the box");
        assert_eq!(canvas.pixel(21, 10), 0, "between them");
    }

    #[test]
    fn rings_and_lines_are_hollow_and_a_closed_shape_is_full() {
        let canvas = drawn(|painter| {
            painter.circle_stroke(pos2(10.0, 10.0), 8.0, Stroke::new(2.0, RED));
            painter.line_segment([pos2(0.0, 19.0), pos2(20.0, 19.0)], Stroke::new(1.0, RED));
        });
        assert_eq!(canvas.pixel(20, 20), 0, "inside the ring");
        assert!(solid(&canvas, 36, 20), "on the ring");
        assert!(solid(&canvas, 20, 38), "on the line");
        let points = vec![pos2(2.0, 2.0), pos2(18.0, 2.0), pos2(10.0, 18.0)];
        let full = Shape::convex_polygon(points, RED, Stroke::NONE);
        let canvas = drawn(|painter| {
            painter.add(full);
        });
        assert!(solid(&canvas, 20, 10));
    }

    #[test]
    fn a_bitmap_lies_over_and_fades() {
        let mut canvas = Canvas::new(4, 4);
        canvas.fill(Area::new(0.0, 0.0, 4.0, 4.0), 0.0, Color32::BLACK);
        let one = [255, 0, 0, 255, 0, 0, 0, 0];
        canvas.bitmap(&one, 2, (1, 1), 1.0);
        assert_eq!(canvas.pixel(1, 1), 0xFFFF_0000);
        assert_eq!(canvas.pixel(2, 1), 0xFF00_0000, "a clear pixel");
        canvas.bitmap(&one, 2, (3, 3), 0.5);
        assert_eq!(canvas.pixel(3, 3), 0xFF80_0000, "half, and cut at the edge");
    }
}
