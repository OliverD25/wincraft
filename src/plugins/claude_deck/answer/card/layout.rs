//! The answer card's pen: where the next line goes, and the rows and
//! buttons the card is made of.

use egui::Color32;

use super::super::form::Focus;
use super::super::held::Press;
use super::{Hit, View, BODY, BOX, ROW_GAP, ROW_H, SEMI, SMALL};

/// The most lines an option's label and its meaning take.
const LABEL_LINES: usize = 4;
const MORE_LINES: usize = 8;
/// The room above and below a row's words.
const ROW_PAD: f32 = 5.0;
use crate::core::canvas::{Area, Canvas, Fonts};
use crate::core::layered::Run;
use crate::core::notice::card::{wrap, BUTTON_H, BUTTON_PAD, ON_ACCENT};
use crate::core::panel_look as look;
use crate::core::theme::Tokens;

pub(super) struct Pen<'a> {
    pub(super) canvas: Canvas,
    pub(super) fonts: &'a Fonts,
    pub(super) runs: Vec<Run>,
    pub(super) areas: Vec<(Area, Hit)>,
    pub(super) tokens: &'a Tokens,
    pub(super) scale: f32,
    pub(super) left: f32,
    pub(super) right: f32,
    pub(super) y: f32,
}

impl Pen<'_> {
    pub(super) fn px(&self, logical: f32) -> f32 {
        logical * self.scale
    }

    pub(super) fn line(&self, index: usize) -> f32 {
        self.fonts.measure("Ag", index).1 as f32
    }

    pub(super) fn text(&mut self, text: &str, index: usize, colour: Color32, x: f32, y: f32) {
        let run = self
            .fonts
            .run(text, index, colour, x.round() as i32, y.round() as i32);
        self.runs.push(run);
    }

    /// Wrapped lines under what was drawn so far.
    pub(super) fn para(&mut self, text: &str, index: usize, colour: Color32, lines: usize) {
        let room = (self.right - self.left).round() as i32;
        for line in wrap(self.fonts, text, index, room, lines) {
            self.text(&line, index, colour, self.left, self.y);
            self.y += self.line(index);
        }
    }

    fn hovered(view: &View, hit: Hit) -> bool {
        view.hover == Some(hit)
    }

    /// An option row, the "Other" row: a rounded row with its words, and
    /// under them, for an option, what it means. An option's label and
    /// meaning wrap; the "Other" line stays one line.
    pub(super) fn row(
        &mut self,
        words: &str,
        more: Option<&str>,
        hit: Hit,
        state: RowState,
        view: &View,
    ) {
        let mut x = self.left + self.px(8.0);
        let digit_x = x;
        if state.digit.is_some() {
            x += self.px(14.0);
        }
        let box_x = x;
        if state.check.is_some() {
            x += self.px(BOX + 8.0);
        }
        let room = (self.right - self.px(8.0) - x).round() as i32;
        let label = if more.is_some() {
            wrap(self.fonts, words, BODY, room, LABEL_LINES)
        } else {
            vec![self.fonts.fit(words, BODY, room)]
        };
        let meaning = more
            .filter(|text| !text.trim().is_empty())
            .map(|text| wrap(self.fonts, text, SMALL, room, MORE_LINES))
            .unwrap_or_default();
        let (body, small) = (self.line(BODY), self.line(SMALL));
        let mut inner = label.len() as f32 * body;
        if !meaning.is_empty() {
            inner += self.px(2.0) + meaning.len() as f32 * small;
        }
        let height = self.px(ROW_H).max(inner + 2.0 * self.px(ROW_PAD));
        let area = Area::new(self.left, self.y, self.right - self.left, height);
        let radius = f32::from(self.tokens.radius_row) * self.scale;
        let fill = if state.chosen {
            self.tokens.accent_tint
        } else if Self::hovered(view, hit) {
            self.tokens.hover_bg
        } else {
            self.tokens.panel_bg
        };
        self.canvas.fill(area, radius, fill);
        if state.focused {
            let width = look::border(self.tokens, self.scale) * 2.0;
            self.canvas
                .outline(area, radius, width, self.tokens.focus_ring);
        }
        let top = area.y + (height - inner) / 2.0;
        // The digit and the box sit by the label's first line.
        let mid = top + body / 2.0;
        if let Some(digit) = state.digit {
            let label = digit.to_string();
            self.text(
                &label,
                SMALL,
                self.tokens.text_secondary,
                digit_x,
                mid - small / 2.0,
            );
        }
        if let Some(ticked) = state.check {
            let square = Area::new(box_x, mid - self.px(BOX) / 2.0, self.px(BOX), self.px(BOX));
            if ticked {
                self.canvas.fill(square, self.px(3.0), self.tokens.accent);
                let s = self.px(1.0);
                self.canvas.polyline(
                    &[
                        (square.x + 3.0 * s, square.y + 7.0 * s),
                        (square.x + 6.0 * s, square.y + 10.0 * s),
                        (square.x + 11.0 * s, square.y + 4.0 * s),
                    ],
                    self.px(1.6),
                    ON_ACCENT,
                );
            } else {
                self.canvas.outline(
                    square,
                    self.px(3.0),
                    look::border(self.tokens, self.scale),
                    self.tokens.text_secondary,
                );
            }
        }
        let colour = if state.dim {
            self.tokens.text_secondary
        } else {
            self.tokens.text_primary
        };
        let mut y = top;
        for line in &label {
            self.text(line, BODY, colour, x, y);
            y += body;
        }
        y += self.px(2.0);
        for line in &meaning {
            self.text(line, SMALL, self.tokens.text_secondary, x, y);
            y += small;
        }
        self.areas.push((area, hit));
        self.y += height + self.px(ROW_GAP);
    }

    /// A button whose right edge is at `right`; returns its left edge.
    pub(super) fn button(
        &mut self,
        words: &str,
        hit: Hit,
        right: f32,
        kind: Button,
        view: &View,
    ) -> f32 {
        let (w, h) = self.fonts.measure(words, SEMI);
        let width = w as f32 + 2.0 * self.px(BUTTON_PAD);
        let area = Area::new(right - width, self.y, width, self.px(BUTTON_H));
        let radius = self.px(4.0);
        let focused = matches!(hit, Hit::Press(press) if focus_of(press) == view.held.focus());
        let (fill, text) = match kind {
            Button::Main => (self.tokens.accent, ON_ACCENT),
            Button::Danger => (self.tokens.danger, Color32::WHITE),
            Button::Plain | Button::Off => (self.tokens.panel_bg, self.tokens.text_primary),
        };
        let fill = if Self::hovered(view, hit) && kind == Button::Plain {
            self.tokens.hover_bg
        } else {
            fill
        };
        self.canvas.fill(area, radius, fill);
        if matches!(kind, Button::Plain | Button::Off) {
            self.canvas.outline(
                area,
                radius,
                look::border(self.tokens, self.scale),
                self.tokens.border,
            );
        }
        if focused {
            self.canvas.outline(
                area.inset(-self.px(2.0)),
                radius + self.px(2.0),
                look::border(self.tokens, self.scale) * 2.0,
                self.tokens.focus_ring,
            );
        }
        let text = if kind == Button::Off {
            self.tokens.text_disabled
        } else {
            text
        };
        self.text(
            words,
            SEMI,
            text,
            area.x + self.px(BUTTON_PAD),
            area.y + (area.h - h as f32) / 2.0,
        );
        if kind != Button::Off {
            self.areas.push((area, hit));
        }
        area.x - self.px(8.0)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct RowState {
    pub(super) chosen: bool,
    pub(super) focused: bool,
    pub(super) dim: bool,
    pub(super) digit: Option<usize>,
    /// A check box, ticked or not; None for a single choice.
    pub(super) check: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Button {
    Main,
    Danger,
    Plain,
    /// Shown but not pressable yet.
    Off,
}

pub(super) fn focus_of(press: Press) -> Focus {
    match press {
        Press::Option(at) => Focus::Option(at),
        Press::Other => Focus::Other,
        Press::Back => Focus::Back,
        Press::Next => Focus::Next,
        Press::InApp => Focus::InApp,
        Press::Allow => Focus::Allow,
        Press::Deny => Focus::Deny,
    }
}
