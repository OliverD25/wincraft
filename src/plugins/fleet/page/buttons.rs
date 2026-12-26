//! The buttons and links of the page: a button with its key, words that
//! are pressed like a link, and the icon that reads the task lists again.

use std::sync::Arc;

use egui::{
    pos2, vec2, Color32, CursorIcon, Galley, Id, Painter, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};

use super::super::motion;
use super::super::scale::Tips;
use super::lines;
use super::select;
use super::words;

pub const HEIGHT: f32 = 26.0;
pub const SMALL_HEIGHT: f32 = 22.0;
/// The way back and the next task, at the top of a task.
pub const LARGE_HEIGHT: f32 = 38.0;
const LARGE: f32 = 16.0;
const PAD: f32 = 14.0;
const SMALL_PAD: f32 = 8.0;
const KEY_GAP: f32 = 8.0;
const ICON: f32 = 13.0;
/// One turn of the icon while the lists are read, in seconds.
const TURN_S: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Filled with the accent: what Enter or Space does.
    Main,
    Plain,
    /// The accent as a line and as letters.
    Accent,
    /// In the colour of what looks wrong.
    Wrong,
}

/// A button's words, with its key after them.
pub struct Button<'a> {
    pub words: &'a str,
    pub key: &'a str,
    pub kind: Kind,
    /// 22 high with small letters.
    pub small: bool,
    /// 38 high with large letters.
    pub large: bool,
    /// Strong letters, as the main button has them.
    pub strong: bool,
}

impl<'a> Button<'a> {
    pub fn new(words: &'a str, key: &'a str, kind: Kind) -> Self {
        Self {
            words,
            key,
            kind,
            small: false,
            large: false,
            strong: kind == Kind::Main,
        }
    }

    pub fn small(words: &'a str, key: &'a str) -> Self {
        Self {
            small: true,
            ..Self::new(words, key, Kind::Plain)
        }
    }

    pub fn large(words: &'a str, key: &'a str, kind: Kind) -> Self {
        Self {
            large: true,
            strong: true,
            ..Self::new(words, key, kind)
        }
    }

    fn colour(&self, tokens: &Tokens) -> Color32 {
        match self.kind {
            Kind::Main => tokens.window_bg,
            Kind::Plain => tokens.text_primary,
            Kind::Accent => tokens.accent,
            Kind::Wrong => tokens.warning,
        }
    }

    fn laid(&self, painter: &Painter, colour: Color32) -> (Arc<Galley>, Option<Arc<Galley>>) {
        let size = if self.large { LARGE } else { lines::SIZE };
        let font = match (self.small, self.strong) {
            (true, _) => theme::regular(lines::SMALL),
            (false, true) => theme::semibold(size),
            (false, false) => theme::regular(size),
        };
        let words = lines::cut(painter, self.words, font, colour, 400.0);
        let key = (!self.key.is_empty()).then(|| {
            let small = if self.large {
                lines::SIZE
            } else {
                lines::SMALL
            };
            let font = theme::regular(small);
            lines::cut(painter, self.key, font, colour.gamma_multiply(0.75), 100.0)
        });
        (words, key)
    }

    pub fn size(&self, painter: &Painter) -> Vec2 {
        let (words, key) = self.laid(painter, Color32::PLACEHOLDER);
        let key = key.map_or(0.0, |key| KEY_GAP + key.size().x);
        let (pad, height) = if self.small {
            (SMALL_PAD, SMALL_HEIGHT)
        } else if self.large {
            (PAD, LARGE_HEIGHT)
        } else {
            (PAD, HEIGHT)
        };
        vec2(2.0 * pad + words.size().x + key, height)
    }

    /// Draws it at a place of its own.
    pub fn put(&self, ui: &Ui, at: egui::Pos2, id: Id, tokens: &Tokens) -> Response {
        let rect = Rect::from_min_size(at, self.size(ui.painter()));
        let response = ui.interact(rect, id, Sense::click());
        self.paint(ui, rect, &response, tokens);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    /// Draws it where the next thing goes.
    pub fn add(&self, ui: &mut Ui, tokens: &Tokens) -> Response {
        let (rect, response) = ui.allocate_exact_size(self.size(ui.painter()), Sense::click());
        self.paint(ui, rect, &response, tokens);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    fn paint(&self, ui: &Ui, rect: Rect, response: &Response, tokens: &Tokens) {
        select::control(response);
        let painter = ui.painter();
        let radius = tokens.radius_row;
        let hovered = response.hovered();
        if self.kind == Kind::Main {
            let fill = if hovered {
                tokens.accent_hover
            } else {
                tokens.accent
            };
            painter.rect_filled(rect, radius, fill);
        } else {
            if hovered {
                painter.rect_filled(rect, radius, tokens.hover_bg);
            }
            let line = match self.kind {
                Kind::Wrong => tokens.warning,
                Kind::Accent => tokens.accent,
                _ => tokens.border,
            };
            let line = theme::line(ui.ctx(), line);
            painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
        }
        let (words, key) = self.laid(painter, self.colour(tokens));
        let mut x = rect.left() + if self.small { SMALL_PAD } else { PAD };
        for part in std::iter::once(words).chain(key) {
            let wide = part.size().x;
            let top = rect.center().y - part.size().y / 2.0;
            painter.galley(pos2(x, top), part, Color32::PLACEHOLDER);
            x += wide + KEY_GAP;
        }
    }
}

/// Small words that are pressed: `at` is their left or, with `right`, their
/// right end, on the middle of the line.
pub fn link(
    ui: &Ui,
    (at, right): (egui::Pos2, bool),
    words: &str,
    colour: Color32,
    id: Id,
) -> Response {
    let font = theme::regular(lines::SMALL);
    let words = lines::cut(ui.painter(), words, font, colour, 400.0);
    link_of(ui, (at, right), words, colour, id)
}

/// The same with words that are laid out already.
pub fn link_of(
    ui: &Ui,
    (at, right): (egui::Pos2, bool),
    words: Arc<Galley>,
    colour: Color32,
    id: Id,
) -> Response {
    let size = words.size();
    let left = if right { at.x - size.x } else { at.x };
    let rect = Rect::from_min_size(pos2(left, at.y - size.y / 2.0), size);
    let response = ui.interact(rect.expand2(vec2(2.0, 3.0)), id, Sense::click());
    select::control(&response);
    ui.painter().galley(rect.min, words, Color32::PLACEHOLDER);
    if response.hovered() {
        let line = theme::line(ui.ctx(), colour);
        ui.painter().hline(rect.x_range(), rect.bottom(), line);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// How wide `link` draws the words.
pub fn link_width(painter: &Painter, words: &str) -> f32 {
    let font = theme::regular(lines::SMALL);
    lines::cut(painter, words, font, Color32::PLACEHOLDER, 400.0)
        .size()
        .x
}

/// The icon that reads the task lists again, in a square button. It turns
/// while they are read, when the marks of the list may move (`clock`).
pub fn refresh(
    ui: &Ui,
    at: egui::Pos2,
    (reading, clock): (bool, Option<f32>),
    tokens: &Tokens,
) -> Response {
    let rect = Rect::from_min_size(at, vec2(SMALL_HEIGHT, SMALL_HEIGHT));
    let response = ui
        .interact(rect, ui.id().with("fleet-read-tasks"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .tip(words::READ_TIP);
    select::control(&response);
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, tokens.radius_row, tokens.hover_bg);
    }
    let line = theme::line(ui.ctx(), tokens.border);
    painter.rect_stroke(rect, tokens.radius_row, line, StrokeKind::Inside);
    let turned = match clock.filter(|_| reading) {
        Some(clock) => {
            ui.ctx().request_repaint_after(motion::STEP);
            motion::turn(clock, TURN_S) * std::f32::consts::TAU
        }
        None => 0.0,
    };
    let turn = egui::emath::Rot2::from_angle(turned);
    let middle = Vec2::splat(ICON / 2.0);
    let stroke = Stroke::new(ICON / 12.0, tokens.text_primary);
    for path in icons::outline(Icon::Refresh, ICON) {
        let points = path
            .into_iter()
            .map(|(x, y)| rect.center() + turn * (vec2(x, y) - middle))
            .collect();
        painter.add(Shape::line(points, stroke));
    }
    response
}

/// The keyboard's mark on a control.
pub fn ring(ui: &Ui, rect: Rect, tokens: &Tokens) {
    ui.painter().rect_stroke(
        rect.expand(2.0),
        6.0,
        theme::stroke(ui.ctx(), 2.0, tokens.focus_ring),
        StrokeKind::Outside,
    );
}
