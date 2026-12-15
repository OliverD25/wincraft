//! The answer card's picture: the shared card's header ("WinCraft ·
//! ClaudeDeck" and the ×), the chat that asks, then the question with its
//! options, check boxes and "Other" line, or the command to approve; the
//! countdown, "Answer in the app" and the buttons. Drawn twice: once to
//! measure, once at the size it needs.

use egui::Color32;

use super::approval::{Approval, DENY, RISKY_LINE};
use super::form::{Focus, Form};
use super::held::{countdown, Asked, Held, Press};
use super::{IN_APP, IN_APP_BUTTON};
use crate::core::canvas::{Area, Canvas, Fonts, Weight};
use crate::core::layered::Run;
use crate::core::notice::card::{
    header, header_height, wrap, BUTTON_H, BUTTON_PAD, MARK, ON_ACCENT, PAD_BOTTOM, PAD_TOP, PAD_X,
};
use crate::core::panel_look as look;
use crate::core::theme::Tokens;

pub const WIDTH: f32 = 380.0;
const ROW_H: f32 = 28.0;
const ROW_GAP: f32 = 4.0;
const BOX: f32 = 14.0;
/// The words an empty "Other" line shows.
pub const OTHER_EMPTY: &str = "Other: type your own answer";

const SMALL: usize = 0;
const SEMI: usize = 1;
const BODY: usize = 2;

/// A part of the card a click can be on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Close,
    Press(Press),
    Body,
}

/// Where the card's parts are, in its own pixels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parts {
    pub areas: Vec<(Area, Hit)>,
}

impl Parts {
    pub fn hit(&self, x: i32, y: i32) -> Hit {
        let (x, y) = (x as f32, y as f32);
        self.areas
            .iter()
            .find(|(area, _)| x >= area.x && x < area.right() && y >= area.y && y < area.bottom())
            .map_or(Hit::Body, |(_, hit)| *hit)
    }

    #[cfg(test)]
    pub fn area(&self, hit: Hit) -> Option<Area> {
        self.areas
            .iter()
            .find(|(_, at)| *at == hit)
            .map(|(area, _)| *area)
    }
}

/// What the card shows now.
pub struct View<'a> {
    pub held: &'a Held,
    pub now: u64,
    /// The card has the keyboard: the digits and the keys line show.
    pub keyboard: bool,
    /// The part under the mouse.
    pub hover: Option<Hit>,
}

/// The keys line while the card has the keyboard.
pub fn keys_line(held: &Held) -> String {
    match &held.asked {
        Asked::Question(form) => {
            let count = form.question().map_or(0, |q| q.options.len());
            let multi = form.question().is_some_and(|q| q.multi);
            format!(
                "Keys: 1-{count} {}, {} your own words, Tab moves, Enter sends, Esc gives the keyboard back",
                if multi { "tick" } else { "pick" },
                count + 1
            )
        }
        Asked::Approval(_) => {
            "Keys: 1 Allow once, 2 Deny, Tab moves, Enter presses, Esc gives the keyboard back"
                .to_string()
        }
    }
}

/// The words of the "Other" line.
pub fn other_words(form: &Form, focused: bool) -> String {
    let typed = form.pick().map(|pick| pick.other.as_str()).unwrap_or("");
    let caret = if focused { "|" } else { "" };
    if typed.is_empty() && !focused {
        OTHER_EMPTY.to_string()
    } else {
        format!("Other: {typed}{caret}")
    }
}

/// The words under the options: what the option under the mouse or the
/// keyboard would mean.
fn more_of<'a>(form: &'a Form, view: &View) -> Option<&'a str> {
    let at = match (view.hover, form.focus) {
        (Some(Hit::Press(Press::Option(at))), _) => at,
        (_, Focus::Option(at)) => at,
        _ => return None,
    };
    form.question()?.options.get(at)?.more()
}

/// The picture and where its parts are.
pub fn render(view: &View, scale: f32, tokens: &Tokens) -> (Canvas, Parts) {
    let fonts = Fonts::new(&[
        (Weight::Regular, (12.0 * scale).round() as i32),
        (Weight::Semibold, (13.0 * scale).round() as i32),
        (Weight::Regular, (13.0 * scale).round() as i32),
    ]);
    let (_, _, height) = draw(view, scale, tokens, &fonts, None);
    let (canvas, parts, _) = draw(view, scale, tokens, &fonts, Some(height));
    (canvas, parts)
}

struct Pen<'a> {
    canvas: Canvas,
    fonts: &'a Fonts,
    runs: Vec<Run>,
    areas: Vec<(Area, Hit)>,
    tokens: &'a Tokens,
    scale: f32,
    left: f32,
    right: f32,
    y: f32,
}

impl Pen<'_> {
    fn px(&self, logical: f32) -> f32 {
        logical * self.scale
    }

    fn line(&self, index: usize) -> f32 {
        self.fonts.measure("Ag", index).1 as f32
    }

    fn text(&mut self, text: &str, index: usize, colour: Color32, x: f32, y: f32) {
        let run = self
            .fonts
            .run(text, index, colour, x.round() as i32, y.round() as i32);
        self.runs.push(run);
    }

    /// Wrapped lines under what was drawn so far.
    fn para(&mut self, text: &str, index: usize, colour: Color32, lines: usize) {
        let room = (self.right - self.left).round() as i32;
        for line in wrap(self.fonts, text, index, room, lines) {
            self.text(&line, index, colour, self.left, self.y);
            self.y += self.line(index);
        }
    }

    fn hovered(view: &View, hit: Hit) -> bool {
        view.hover == Some(hit)
    }

    /// An option row, the "Other" row: a rounded row with its words.
    fn row(&mut self, words: &str, hit: Hit, state: RowState, view: &View) {
        let area = Area::new(self.left, self.y, self.right - self.left, self.px(ROW_H));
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
        let mut x = area.x + self.px(8.0);
        let mid = area.y + area.h / 2.0;
        if let Some(digit) = state.digit {
            let label = digit.to_string();
            let h = self.line(SMALL);
            self.text(&label, SMALL, self.tokens.text_secondary, x, mid - h / 2.0);
            x += self.px(14.0);
        }
        if let Some(ticked) = state.check {
            let square = Area::new(x, mid - self.px(BOX) / 2.0, self.px(BOX), self.px(BOX));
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
            x += self.px(BOX + 8.0);
        }
        let room = (area.right() - self.px(8.0) - x).round() as i32;
        let words = self.fonts.fit(words, BODY, room);
        let colour = if state.dim {
            self.tokens.text_secondary
        } else {
            self.tokens.text_primary
        };
        let h = self.line(BODY);
        self.text(&words, BODY, colour, x, mid - h / 2.0);
        self.areas.push((area, hit));
        self.y += self.px(ROW_H + ROW_GAP);
    }

    /// A button whose right edge is at `right`; returns its left edge.
    fn button(&mut self, words: &str, hit: Hit, right: f32, kind: Button, view: &View) -> f32 {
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
struct RowState {
    chosen: bool,
    focused: bool,
    dim: bool,
    digit: Option<usize>,
    /// A check box, ticked or not; None for a single choice.
    check: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Main,
    Danger,
    Plain,
    /// Shown but not pressable yet.
    Off,
}

fn focus_of(press: Press) -> Focus {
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

fn draw(
    view: &View,
    scale: f32,
    tokens: &Tokens,
    fonts: &Fonts,
    height: Option<f32>,
) -> (Canvas, Parts, f32) {
    let margin = (look::SHADOW * scale).round();
    let panel_w = WIDTH * scale;
    let panel_h = height.unwrap_or(1200.0 * scale);
    let mut canvas = Canvas::new(
        (panel_w + 2.0 * margin).round() as i32,
        (panel_h + 2.0 * margin).round() as i32,
    );
    // The measuring pass skips the panel and its shadow, the slow part.
    let panel = if height.is_some() {
        look::panel(&mut canvas, tokens, scale)
    } else {
        Area::new(margin, margin, panel_w, panel_h)
    };
    if view.keyboard && height.is_some() {
        let radius = f32::from(tokens.radius_window) * scale;
        canvas.outline(panel, radius, look::border(tokens, scale), tokens.accent);
    }
    let mut pen = Pen {
        canvas,
        fonts,
        runs: Vec::new(),
        areas: Vec::new(),
        tokens,
        scale,
        left: panel.x + PAD_X * scale,
        right: panel.right() - PAD_X * scale,
        y: 0.0,
    };
    let close = header(
        &mut pen.canvas,
        fonts,
        &mut pen.runs,
        panel,
        tokens,
        scale,
        "ClaudeDeck",
    );
    pen.areas.push((close, Hit::Close));
    pen.y = panel.y + PAD_TOP * scale + header_height(fonts, scale) + pen.px(8.0);
    title(&mut pen, view);
    match (&view.held.asked, view.held.end) {
        (_, Some((end, _))) => {
            let words = end.words().unwrap_or("");
            pen.para(words, BODY, tokens.text_secondary, 2);
        }
        (Asked::Question(form), None) => question(&mut pen, form, view),
        (Asked::Approval(approval), None) => approve(&mut pen, approval, view),
    }
    pen.y += pen.px(PAD_BOTTOM) - pen.px(4.0);
    let used = pen.y - panel.y;
    let Pen {
        mut canvas,
        runs,
        areas,
        ..
    } = pen;
    canvas.text(&runs, &fonts.list, 1.0);
    (canvas, Parts { areas }, used)
}

/// The mark, "<chat> asks you", and "1 of 3" at the right.
fn title(pen: &mut Pen, view: &View) {
    let held = view.held;
    let tokens = pen.tokens;
    let square = Area::new(pen.left, pen.y + pen.px(2.0), pen.px(MARK), pen.px(MARK));
    let paint = if held.approval() {
        super::super::notice::approval_mark
    } else {
        super::super::notice::asks_mark
    };
    paint(&mut pen.canvas, square, tokens);
    let step = match &held.asked {
        Asked::Question(form) if held.end.is_none() => form.step_label(),
        _ => None,
    };
    let step_w = step
        .as_deref()
        .map_or(0.0, |s| pen.fonts.measure(s, SMALL).0 as f32 + pen.px(8.0));
    let x = pen.left + pen.px(MARK + 8.0);
    let room = (pen.right - x - step_w).round() as i32;
    let words = pen.fonts.fit(&held.headline(), SEMI, room);
    let y = pen.y;
    pen.text(&words, SEMI, tokens.text_primary, x, y);
    if let Some(step) = step {
        let w = pen.fonts.measure(&step, SMALL).0 as f32;
        pen.text(
            &step,
            SMALL,
            tokens.text_secondary,
            pen.right - w,
            y + pen.px(1.0),
        );
    }
    pen.y += pen.line(SEMI) + pen.px(6.0);
}

fn question(pen: &mut Pen, form: &Form, view: &View) {
    let tokens = pen.tokens;
    let Some(question) = form.question() else {
        return;
    };
    let pick = form.pick().cloned().unwrap_or_default();
    pen.para(&question.text, BODY, tokens.text_primary, 3);
    pen.y += pen.px(6.0);
    for (at, option) in question.options.iter().enumerate() {
        let state = RowState {
            chosen: pick.chosen.contains(&at),
            focused: view.keyboard && form.focus == Focus::Option(at),
            dim: false,
            digit: view.keyboard.then_some(at + 1),
            check: question.multi.then(|| pick.chosen.contains(&at)),
        };
        pen.row(&option.label, Hit::Press(Press::Option(at)), state, view);
    }
    let focused = form.focus == Focus::Other;
    let state = RowState {
        chosen: pick.other_on && !pick.other.trim().is_empty(),
        focused: focused && view.keyboard,
        dim: pick.other.is_empty() && !focused,
        digit: view.keyboard.then_some(question.options.len() + 1),
        check: None,
    };
    pen.row(
        &other_words(form, focused && view.keyboard),
        Hit::Press(Press::Other),
        state,
        view,
    );
    if question
        .options
        .iter()
        .any(|option| option.more().is_some())
    {
        let start = pen.y;
        if let Some(more) = more_of(form, view) {
            pen.para(more, SMALL, tokens.text_secondary, 2);
        }
        pen.y = start + 2.0 * pen.line(SMALL) + pen.px(4.0);
    }
    footer(pen, view);
    let mut right = pen.right;
    let mut any = false;
    if let Some(label) = form.next_label() {
        let kind = if form.can_next() {
            Button::Main
        } else {
            Button::Off
        };
        right = pen.button(label, Hit::Press(Press::Next), right, kind, view);
        any = true;
    }
    if form.step > 0 {
        pen.button("Back", Hit::Press(Press::Back), right, Button::Plain, view);
        any = true;
    }
    if any {
        pen.y += pen.px(BUTTON_H);
    }
}

fn approve(pen: &mut Pen, approval: &Approval, view: &View) {
    let tokens = pen.tokens;
    pen.para(&approval.tool, SMALL, tokens.text_secondary, 1);
    pen.y += pen.px(2.0);
    let colour = if approval.risky {
        tokens.danger
    } else {
        tokens.text_primary
    };
    pen.para(&approval.command, BODY, colour, 4);
    if approval.risky {
        pen.y += pen.px(2.0);
        pen.para(RISKY_LINE, SMALL, tokens.danger, 1);
    }
    pen.y += pen.px(8.0);
    footer(pen, view);
    let allow = if approval.confirming {
        Button::Danger
    } else {
        Button::Main
    };
    let right = pen.button(
        approval.allow_label(),
        Hit::Press(Press::Allow),
        pen.right,
        allow,
        view,
    );
    pen.button(DENY, Hit::Press(Press::Deny), right, Button::Plain, view);
    pen.y += pen.px(BUTTON_H);
}

/// The keys line, the countdown and "Answer in the app".
fn footer(pen: &mut Pen, view: &View) {
    let tokens = pen.tokens;
    if view.keyboard {
        pen.para(&keys_line(view.held), SMALL, tokens.text_secondary, 2);
        pen.y += pen.px(4.0);
    }
    let line = countdown(view.held.ends, view.now);
    let y = pen.y;
    pen.text(&line, SMALL, tokens.text_secondary, pen.left, y);
    if IN_APP_BUTTON {
        let (w, h) = pen.fonts.measure(IN_APP, SMALL);
        let hit = Hit::Press(Press::InApp);
        let colour = if view.hover == Some(hit) || view.held.focus() == Focus::InApp {
            tokens.accent_hover
        } else {
            tokens.accent
        };
        let x = pen.right - w as f32;
        pen.text(IN_APP, SMALL, colour, x, y);
        let area = Area::new(
            x - pen.px(4.0),
            y - pen.px(4.0),
            w as f32 + pen.px(8.0),
            h as f32 + pen.px(8.0),
        );
        pen.areas.push((area, hit));
    }
    pen.y += pen.line(SMALL) + pen.px(10.0);
}

#[cfg(test)]
mod tests;
