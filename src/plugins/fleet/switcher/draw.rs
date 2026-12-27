//! The picture of the list: a panel with the rows of the quick jump
//! (`jump::draw`) and a line with the keys. It is drawn without egui and
//! without the graphics card (`core::canvas`), so the list costs no second
//! surface there and nothing at all while it is closed.

use egui::{vec2, Pos2, Rect};

use crate::core::canvas::{shapes, Area, Canvas, Fonts, Weight};
use crate::core::layered::Run;
use crate::core::panel_look as look;
use crate::core::theme::Tokens;

use super::super::icons::draw::{EM, GAP as EMOJI_GAP};
use super::super::icons::FADED;
use super::super::jump::draw::{AGE, GAP, IN, LINE, NAME, NAME_PART, PART, SMALL};
use super::super::labels::time_label;
use super::super::marks;
use super::super::model::Mark;
use super::emoji::{self, Key};
use super::walk::Walk;

/// The list is this much larger than the box of the quick jump: one reads it
/// at a glance, from any program. Every size here and there grows with it.
const LARGER: f32 = 1.25;
const WIDTH: f32 = 640.0;
/// Round the rows, and the line with the keys.
const PAD: f32 = 6.0;
const FOOT: f32 = 30.0;
/// The least space round the panel.
const SIDE: f32 = 16.0;
const THUMB: f32 = 3.0;
/// In place of the age of the session in front.
pub const NOW: &str = "now";

const BIG: usize = 0;
const LITTLE: usize = 1;

/// One session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub project: String,
    pub mark: Mark,
    /// Its emoji, and whether that is another's (then it is faded).
    pub icon: Option<(String, bool)>,
    /// When the user was last there; None for now.
    pub at: Option<u64>,
    pub window: Option<isize>,
}

/// The line with the keys: "Let go of Alt to open".
pub fn keys_line(held: &str) -> String {
    format!("Let go of {held} to open \u{b7} Shift goes back up \u{b7} Esc closes")
}

/// How many rows fit into a work area so high, in its own pixels.
pub fn fits(high: i32, scale: f32, most: usize) -> usize {
    let room = high as f32 / (scale * LARGER) - 2.0 * SIDE - 2.0 * PAD - FOOT;
    ((room / LINE).floor().max(1.0) as usize).min(most)
}

/// `look::panel` of this size. Only its corners differ from pixel to pixel,
/// so a small one is drawn and stretched: that is ten times as fast.
pub fn empty_panel(size: (i32, i32), tokens: &Tokens, scale: f32) -> (Canvas, Area) {
    let edge = look::SHADOW * 2.0 + f32::from(tokens.radius_window) + 4.0;
    let edge = (edge * scale).ceil() as i32 + 2;
    let mut small = Canvas::new(size.0.min(2 * edge + 1), size.1.min(2 * edge + 1));
    let area = look::panel(&mut small, tokens, scale);
    let area = Area {
        w: area.w + (size.0 - small.width) as f32,
        h: area.h + (size.1 - small.height) as f32,
        ..area
    };
    (small.stretched(size), area)
}

/// What stays the same while the list is open.
pub struct Painter {
    /// With `LARGER` in it.
    scale: f32,
    tokens: Tokens,
    fonts: Fonts,
    /// The empty panel, and where it stands on the picture.
    panel: Canvas,
    area: Area,
    /// The icons the last picture had none for yet.
    pub missing: Vec<Key>,
    keys: String,
    app: &'static str,
}

impl Painter {
    /// For a list of `rows` rows on a monitor `wide` pixels wide. `held` are
    /// the names of the held keys, `app` the name in the corner.
    pub fn new(
        rows: usize,
        (wide, scale): (i32, f32),
        tokens: Tokens,
        held: &str,
        app: &'static str,
    ) -> Painter {
        let scale = scale * LARGER;
        let most = wide as f32 / scale - 2.0 * SIDE;
        let width = WIDTH.min(most.max(1.0)) * scale;
        let high = (rows as f32 * LINE + 2.0 * PAD + FOOT) * scale;
        let margin = (look::SHADOW * scale).round();
        let size = (
            (width + 2.0 * margin).round() as i32,
            (high + 2.0 * margin).round() as i32,
        );
        let (mut panel, area) = empty_panel(size, &tokens, scale);
        let line = look::border(&tokens, scale);
        let foot = area.bottom() - FOOT * scale;
        let across = Area::new(area.x + line, foot, area.w - 2.0 * line, line);
        panel.fill(across, 0.0, tokens.border);
        let pixels = |size: f32| (size * scale).round() as i32;
        Painter {
            scale,
            fonts: Fonts::new(&[
                (Weight::Regular, pixels(NAME)),
                (Weight::Regular, pixels(SMALL)),
            ]),
            tokens,
            panel,
            area,
            missing: Vec::new(),
            keys: keys_line(held),
            app,
        }
    }

    fn px(&self, points: f32) -> f32 {
        points * self.scale
    }

    fn row_area(&self, place: usize) -> Area {
        Area::new(
            self.area.x + self.px(PAD),
            self.area.y + self.px(PAD + place as f32 * LINE),
            self.area.w - 2.0 * self.px(PAD),
            self.px(LINE),
        )
    }

    /// The row at a point of the picture.
    pub fn hit(&self, (x, y): (i32, i32), walk: &Walk) -> Option<usize> {
        let (x, y) = (x as f32, y as f32);
        let on = |area: Area| x >= area.x && x < area.right() && y >= area.y && y < area.bottom();
        let place = (0..walk.fits).find(|place| on(self.row_area(*place)))?;
        Some(walk.first + place).filter(|row| *row < walk.count)
    }

    pub fn draw(&mut self, rows: &[Row], walk: &Walk, now: u64) -> Canvas {
        self.missing.clear();
        let mut canvas = self.panel.clone();
        let mut runs = Vec::new();
        // Of all rows, so nothing moves sideways while they scroll.
        let icons = rows.iter().any(|row| row.icon.is_some());
        let shown = rows.iter().enumerate().skip(walk.first).take(walk.fits);
        for (place, (at, row)) in shown.enumerate() {
            let area = self.row_area(place);
            if at == walk.marked {
                let radius = f32::from(self.tokens.radius_row) * self.scale;
                let line = look::border(&self.tokens, self.scale);
                canvas.fill(area, radius, self.tokens.selection_bg);
                canvas.outline(area, radius, line, self.tokens.accent);
            }
            self.row(&mut canvas, &mut runs, area, (row, icons, now));
        }
        self.thumb(&mut canvas, walk);
        self.foot(&mut runs);
        canvas.text(&runs, &self.fonts.list, 1.0);
        canvas
    }

    fn row(&mut self, canvas: &mut Canvas, runs: &mut Vec<Run>, area: Area, of: (&Row, bool, u64)) {
        let (row, icons, now) = of;
        let middle = area.y + area.h / 2.0;
        let mut x = area.x + self.px(IN);
        let square = Rect::from_min_size(Pos2::ZERO, vec2(marks::SIZE, marks::SIZE));
        let mark = shapes::painted(|painter| {
            marks::shape(painter, square, row.mark, &self.tokens, None);
        });
        let top = middle - self.px(marks::SIZE / 2.0);
        canvas.shapes(&mark, (x, top), self.scale);
        x += self.px(marks::SIZE + GAP);
        if let Some((emoji, faded)) = &row.icon {
            self.icon(canvas, (x, middle), emoji, *faded);
        }
        // Its place stays empty without one, so all names start on one line.
        if icons {
            x += self.px(EM + EMOJI_GAP);
        }
        let grey = self.tokens.text_secondary;
        let mut right = area.right() - self.px(IN);
        let age = match row.at {
            Some(at) => time_label(Some(at), now),
            None => NOW.to_string(),
        };
        let age = self.words(&age, LITTLE, grey, (0.0, middle), self.px(AGE));
        runs.push(Run {
            x: right.round() as i32 - age.width,
            ..age
        });
        right -= self.px(AGE + GAP);

        let room = (right - x).max(1.0);
        let most = room * (1.0 - NAME_PART);
        let mut project = self.words(&row.project, LITTLE, grey, (x, middle), most);
        let beside = if row.project.is_empty() {
            0.0
        } else {
            self.px(PART) + project.width as f32
        };
        let colour = self.tokens.text_primary;
        let name = self.words(&row.title, BIG, colour, (x, middle), room - beside);
        project.x = name.x + name.width + self.px(PART).round() as i32;
        runs.push(name);
        if !row.project.is_empty() {
            runs.push(project);
        }
    }

    /// A line of text from `left`, its middle at `middle`, cut to `room`.
    fn words(
        &self,
        text: &str,
        font: usize,
        colour: egui::Color32,
        (left, middle): (f32, f32),
        room: f32,
    ) -> Run {
        // A name can have a line break in it.
        let text = text.replace(['\r', '\n', '\t'], " ");
        let text = self.fonts.fit(&text, font, room as i32);
        let high = self.fonts.measure(&text, font).1 as f32;
        let top = (middle - high / 2.0).round() as i32;
        self.fonts
            .run(&text, font, colour, left.round() as i32, top)
    }

    fn icon(&mut self, canvas: &mut Canvas, (left, middle): (f32, f32), emoji: &str, faded: bool) {
        let side = self.px(EM);
        let bitmap = match emoji::get(emoji, side.round().max(1.0) as u32) {
            Ok(Some(bitmap)) => bitmap,
            Ok(None) => return,
            Err(key) => {
                if !self.missing.contains(&key) {
                    self.missing.push(key);
                }
                return;
            }
        };
        let at = (
            (left + (side - bitmap.width as f32) / 2.0).round() as i32,
            (middle - bitmap.height as f32 / 2.0).round() as i32,
        );
        let opacity = if faded { FADED } else { 1.0 };
        canvas.bitmap(&bitmap.rgba, bitmap.width, at, opacity);
    }

    /// Where the rows that show stand among all, when there are more.
    fn thumb(&self, canvas: &mut Canvas, walk: &Walk) {
        if walk.count <= walk.fits {
            return;
        }
        let part = |rows: usize| rows as f32 / walk.count as f32;
        let track = walk.fits as f32 * self.px(LINE);
        let high = (track * part(walk.fits)).max(self.px(LINE));
        let steps = (walk.count - walk.fits) as f32;
        let down = (track - high) * walk.first as f32 / steps;
        let width = self.px(THUMB);
        let area = Area::new(
            self.area.right() - (self.px(PAD) + width) / 2.0,
            self.area.y + self.px(PAD) + down,
            width,
            high,
        );
        canvas.fill(area, width / 2.0, self.tokens.text_disabled);
    }

    fn foot(&self, runs: &mut Vec<Run>) {
        let grey = self.tokens.text_secondary;
        let middle = self.area.bottom() - self.px(FOOT / 2.0);
        let (left, right) = (
            self.area.x + self.px(PAD + IN),
            self.area.right() - self.px(PAD + IN),
        );
        let app = self.words(self.app, LITTLE, grey, (0.0, middle), right - left);
        let app = Run {
            x: right.round() as i32 - app.width,
            ..app
        };
        let room = right - left - app.width as f32 - self.px(PART);
        runs.push(self.words(&self.keys, LITTLE, grey, (left, middle), room));
        runs.push(app);
    }
}
