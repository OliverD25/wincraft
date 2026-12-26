//! A headless egui screen: runs frames of the drawing code with chosen
//! input and reads back what was painted, with no window.

use egui::{pos2, vec2, Event, Rect, Shape, Ui};

use super::canvas::Canvas;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::theme::{self, Tokens};

pub const WIDTH: f32 = 360.0;
pub const HEIGHT: f32 = 600.0;

pub struct Screen {
    pub ctx: egui::Context,
    time: f64,
    pub size: egui::Vec2,
    /// The window has the keyboard.
    pub focused: bool,
    /// Paints each frame, for a picture of it.
    pub canvas: Option<Canvas>,
}

/// What one frame painted.
pub struct Painted {
    pub shapes: usize,
    pub texts: Vec<String>,
    /// Where each text was painted, on the screen.
    pub rects: Vec<(String, Rect)>,
    /// The filled boxes: a row that is picked, a field.
    pub boxes: Vec<(Rect, egui::Color32)>,
    /// The outline of the box painted last, over everything before it.
    pub top_line: (Rect, egui::Color32),
    /// How many corners the shapes of each of them have.
    pub corners: Vec<usize>,
    /// Where each picture (a mesh with a texture of its own, such as an
    /// emoji) was painted.
    pub images: Vec<Rect>,
    /// The texts cut at the left or the right by the part they are in.
    pub cut: Vec<String>,
    seen: Seen,
    /// The smallest letters, in the points of their part.
    pub smallest: f32,
    /// When the frame asks for the next one; `MAX` when it does not.
    pub next: std::time::Duration,
    /// How the mouse looks.
    pub cursor: egui::CursorIcon,
    /// What the frame asks of the window.
    pub commands: Vec<egui::ViewportCommand>,
}

impl Painted {
    /// Texts drawn over one another.
    pub fn clashes(&self) -> Vec<(String, String)> {
        let over = |a: &Rect, b: &Rect| {
            let both = a.intersect(*b);
            both.width() > 1.5 && both.height() > 1.5
        };
        let mut all = Vec::new();
        for (at, (one, lines)) in self.seen.iter().enumerate() {
            for (other, more) in &self.seen[at + 1..] {
                if lines.iter().any(|a| more.iter().any(|b| over(a, b))) {
                    all.push((one.clone(), other.clone()));
                }
            }
        }
        all
    }

    pub fn has(&self, words: &str) -> bool {
        self.texts.iter().any(|text| text.contains(words))
    }

    /// The middle of the text that is `words`, else of the first text
    /// that contains them.
    pub fn at(&self, words: &str) -> egui::Pos2 {
        let (_, rect) = self
            .rects
            .iter()
            .find(|(text, _)| text == words)
            .or_else(|| self.rects.iter().find(|(text, _)| text.contains(words)))
            .unwrap_or_else(|| panic!("{words:?} not painted: {:?}", self.texts));
        rect.center()
    }
}

/// The texts that can be seen, with the place of each line of letters.
type Seen = Vec<(String, Vec<Rect>)>;

fn collect(shape: &Shape, clip: Rect, pixels: f32, seen: &mut Seen, out: &mut Painted) {
    match shape {
        Shape::Vec(inner) => {
            for shape in inner {
                collect(shape, clip, pixels, seen, out);
            }
        }
        Shape::Text(text) => {
            out.shapes += 1;
            out.texts.push(text.galley.text().to_string());
            let rect = text.galley.rect.translate(text.pos.to_vec2());
            assert_eq!(
                text.galley.pixels_per_point,
                pixels,
                "{:?} is not laid out for the window's pixels",
                text.galley.text()
            );
            for section in &text.galley.job.sections {
                out.smallest = out.smallest.min(section.format.font_id.size);
            }
            // The letters alone, without the space around a line.
            let lines = text.galley.rows.iter().map(|row| {
                let letters = row.visuals.mesh_bounds;
                letters.translate(text.pos.to_vec2() + row.pos.to_vec2())
            });
            let lines: Vec<Rect> = lines
                .filter(|line| {
                    line.is_positive() && line.top() < clip.bottom() && line.bottom() > clip.top()
                })
                .collect();
            let leaves =
                |line: &Rect| line.left() < clip.left() - 1.5 || line.right() > clip.right() + 1.5;
            if lines.iter().any(leaves) {
                out.cut.push(text.galley.text().to_string());
            }
            seen.push((
                text.galley.text().to_string(),
                lines.iter().map(|line| line.intersect(clip)).collect(),
            ));
            out.rects.push((text.galley.text().to_string(), rect));
            let rows = text.galley.rows.iter();
            let corners = rows.map(|row| row.visuals.mesh.vertices.len());
            out.corners.push(corners.sum());
        }
        Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
            out.shapes += 1;
            let mut rect = Rect::NOTHING;
            for vertex in &mesh.vertices {
                rect.extend_with(vertex.pos);
            }
            out.images.push(rect);
        }
        Shape::Rect(filled) => {
            out.shapes += 1;
            out.boxes.push((filled.rect, filled.fill));
            out.top_line = (filled.rect, filled.stroke.color);
        }
        _ => out.shapes += 1,
    }
}

impl Screen {
    pub fn new(mode: ThemeChoice) -> Self {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx, ThemeName::Classic, mode);
        Self {
            ctx,
            time: 1.0,
            size: vec2(WIDTH, HEIGHT),
            focused: true,
            canvas: None,
        }
    }

    /// A screen of another size, for a menu that needs room beside it.
    pub fn sized(mode: ThemeChoice, size: egui::Vec2) -> Self {
        Self {
            size,
            ..Self::new(mode)
        }
    }

    pub fn tokens(&self) -> Tokens {
        Tokens::get(&self.ctx)
    }

    pub fn frame(&mut self, events: Vec<Event>, mut draw: impl FnMut(&mut Ui)) -> Painted {
        self.time += 0.1;
        let scale = self.canvas.as_ref().map_or(1.0, |canvas| canvas.scale);
        let viewport = egui::ViewportInfo {
            native_pixels_per_point: Some(scale),
            ..Default::default()
        };
        let input = egui::RawInput {
            viewports: std::iter::once((egui::ViewportId::ROOT, viewport)).collect(),
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.size)),
            time: Some(self.time),
            events,
            focused: self.focused,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| draw(ui));
        if let Some(canvas) = &mut self.canvas {
            canvas.take(&output.textures_delta);
        }
        output.textures_delta.clear();
        let mut painted = Painted {
            shapes: 0,
            texts: Vec::new(),
            rects: Vec::new(),
            boxes: Vec::new(),
            top_line: (Rect::NOTHING, egui::Color32::TRANSPARENT),
            corners: Vec::new(),
            images: Vec::new(),
            cut: Vec::new(),
            seen: Seen::new(),
            smallest: f32::INFINITY,
            next: output.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
            cursor: output.platform_output.cursor_icon,
            commands: output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .clone(),
        };
        let mut seen = Seen::new();
        for clipped in &output.shapes {
            collect(
                &clipped.shape,
                clipped.clip_rect,
                output.pixels_per_point,
                &mut seen,
                &mut painted,
            );
        }
        painted.seen = seen;
        if let Some(canvas) = &mut self.canvas {
            let primitives = self.ctx.tessellate(output.shapes, output.pixels_per_point);
            canvas.draw(&primitives, self.size);
        }
        painted
    }

    /// Frames with nothing pressed, to let the layout settle.
    pub fn settle(&mut self, draw: &mut impl FnMut(&mut Ui)) -> Painted {
        let mut last = self.frame(Vec::new(), &mut *draw);
        for _ in 0..2 {
            last = self.frame(Vec::new(), &mut *draw);
        }
        last
    }

    /// A left click at `at`: the pointer moves there in one frame, then
    /// the button goes down and up in the next.
    pub fn click(&mut self, at: egui::Pos2, draw: &mut impl FnMut(&mut Ui)) -> Painted {
        self.pointer(at, egui::PointerButton::Primary, draw)
    }

    fn pointer(
        &mut self,
        at: egui::Pos2,
        button: egui::PointerButton,
        draw: &mut impl FnMut(&mut Ui),
    ) -> Painted {
        self.frame(vec![Event::PointerMoved(at)], &mut *draw);
        self.frame(vec![Event::PointerMoved(at)], &mut *draw);
        let press = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![press(true)], &mut *draw);
        self.frame(vec![press(false)], &mut *draw)
    }
}
