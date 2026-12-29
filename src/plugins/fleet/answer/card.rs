//! The answer card's picture: the shared card's header ("WinCraft ·
//! Fleet" and the ×), the chat that asks, then the question with its
//! options, check boxes and "Other" line, or the command to approve; the
//! countdown, "Answer in the app" and the buttons. Drawn twice: once to
//! measure, once at the size it needs. A card taller than the room it
//! may take scrolls its middle part, the question and its options or the
//! command; the header and the buttons stay put.

use super::approval::{Approval, DENY, RISKY_LINE};
use super::form::{Focus, Form};
use super::held::{countdown, Asked, Held, Press};
use super::{DEFAULT_TEXT, DEFAULT_WIDTH, IN_APP_BUTTON};
use crate::core::app::app;
use crate::core::canvas::{Area, Canvas, Fonts, Weight};
use crate::core::notice::card::{
    header, header_height, wrap, BUTTON_H, MARK, PAD_BOTTOM, PAD_TOP, PAD_X,
};
use crate::core::panel_look as look;
use crate::core::theme::Tokens;

/// The text size the card's layout numbers were drawn for; a bigger text
/// size grows every number by the same factor (Principle 6).
const BASE_TEXT: f32 = 13.0;
/// The room kept free at each side of the work area, as in the shared card.
const FROM_EDGE: f32 = 12.0;
/// No text on the card is smaller than this (Principle 6).
const SMALLEST_TEXT: f32 = 12.0;

/// How big the user wants the card: its width in logical pixels and its
/// text size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub width: u32,
    pub text: u32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            text: DEFAULT_TEXT,
        }
    }
}

impl Look {
    /// The factor every layout number grows by.
    pub fn zoom(self) -> f32 {
        self.text as f32 / BASE_TEXT
    }

    /// The small text: one smaller than the main text, never under 12.
    fn small(self) -> f32 {
        (self.text as f32 - 1.0).max(SMALLEST_TEXT)
    }

    /// The scale the card's parts are drawn at on a display of `scale`.
    pub fn drawn_at(self, scale: f32) -> f32 {
        scale * self.zoom()
    }

    /// The same look, no wider than a work area `room` pixels wide leaves
    /// on a display of `scale`, shadow included.
    pub fn within(self, room: i32, scale: f32) -> Self {
        let shadow = 2.0 * look::SHADOW * self.zoom();
        let most = (room as f32 / scale - 2.0 * FROM_EDGE - shadow).max(1.0);
        Self {
            width: self.width.min(most.floor() as u32),
            ..self
        }
    }
}
/// The most lines the question takes before the card scrolls them.
const QUESTION_LINES: usize = 12;
const COMMAND_LINES: usize = 12;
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
    /// How far the middle part is scrolled, and how far it can be, in
    /// logical pixels; both 0 when it fits.
    pub scroll: f32,
    pub max_scroll: f32,
    #[cfg(test)]
    pub texts: Vec<String>,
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
    /// How far the user scrolled the middle part, in logical pixels.
    pub scroll: f32,
    /// Scroll so the part the keys are on shows (after a key).
    pub follow: bool,
    /// The hotkey that gives the card the keyboard; empty for none.
    pub keys: &'a str,
}

/// What the card says until it has the keyboard.
pub fn take_line(keys: &str) -> String {
    format!("{keys}: answer with the keyboard")
}

/// The key of "Answer in the app".
pub const IN_APP_KEY: &str = "Ctrl+Enter";

/// The keys line while the card has the keyboard, where there is room.
#[cfg(test)]
pub fn keys_line(held: &Held) -> String {
    let [full, ..] = keys_lines(held);
    full
}

/// The keys line, then shorter words for a narrow card with large text,
/// where the line must still fit two lines.
fn keys_lines(held: &Held) -> [String; 3] {
    match &held.asked {
        Asked::Question(form) => {
            let count = form.question().map_or(0, |q| q.options.len());
            let multi = form.question().is_some_and(|q| q.multi);
            let pick = if multi { "tick" } else { "pick" };
            let own = count + 1;
            [
                format!("Keys: 1-{count} {pick}, {own} your own words, Tab moves, Enter sends, Esc gives the keyboard back"),
                format!("1-{count} {pick}, {own} own words, Tab moves, Enter sends, Esc leaves"),
                format!("1-{count} {pick}, Enter sends, Esc back"),
            ]
        }
        Asked::Approval(_) => [
            "Keys: 1 Allow once, 2 Deny, Tab moves, Enter presses, Esc gives the keyboard back"
                .to_string(),
            "1 Allow once, 2 Deny, Tab moves, Enter presses, Esc leaves".to_string(),
            "1 Allow, 2 Deny, Esc back".to_string(),
        ],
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

/// The picture and where its parts are. `most` is the tallest the
/// panel may be, in pixels; the middle part scrolls beyond it.
pub fn render(
    view: &View,
    scale: f32,
    look: Look,
    tokens: &Tokens,
    most: Option<f32>,
) -> (Canvas, Parts) {
    let fonts = Fonts::new(&[
        (Weight::Regular, (look.small() * scale).round() as i32),
        (Weight::Semibold, (look.text as f32 * scale).round() as i32),
        (Weight::Regular, (look.text as f32 * scale).round() as i32),
    ]);
    // The layout grows with the text; the width and the scroll stay in
    // the display's own scale.
    let drawn = look.drawn_at(scale);
    let width = look.width as f32 * scale;
    let (_, parts, measure) = draw(view, drawn, width, tokens, &fonts, None);
    let fit = scroll::fit(&measure, &parts, view, (drawn, scale), most);
    let (canvas, mut parts, _) = draw(view, drawn, width, tokens, &fonts, Some(fit));
    parts.scroll = fit.scroll / scale;
    parts.max_scroll = fit.max / scale;
    (canvas, parts)
}

/// The heights of the card's three parts, in pixels: the header and the
/// title, the middle part that may scroll, and the buttons under it.
#[derive(Clone, Copy, Debug, Default)]
struct Measure {
    /// Where the middle part starts on the canvas.
    start: f32,
    top: f32,
    middle: f32,
    bottom: f32,
}

/// How the card is laid out on the second pass.
#[derive(Clone, Copy, Debug)]
struct Fit {
    height: f32,
    /// How much of the middle part shows, and from where.
    window: f32,
    scroll: f32,
    max: f32,
}

fn draw(
    view: &View,
    scale: f32,
    panel_w: f32,
    tokens: &Tokens,
    fonts: &Fonts,
    fit: Option<Fit>,
) -> (Canvas, Parts, Measure) {
    let margin = (look::SHADOW * scale).round();
    let panel_h = fit.map_or(4000.0 * scale, |fit| fit.height);
    let mut canvas = Canvas::new(
        (panel_w + 2.0 * margin).round() as i32,
        (panel_h + 2.0 * margin).round() as i32,
    );
    // The measuring pass skips the panel and its shadow, the slow part.
    let panel = if fit.is_some() {
        look::panel(&mut canvas, tokens, scale)
    } else {
        Area::new(margin, margin, panel_w, panel_h)
    };
    if view.keyboard && fit.is_some() {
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
        app().list_name,
    );
    pen.areas.push((close, Hit::Close));
    pen.y = panel.y + PAD_TOP * scale + header_height(fonts, scale) + pen.px(8.0);
    title(&mut pen, view);
    let start = pen.y;
    match fit.filter(|fit| fit.max > 0.0) {
        Some(fit) => scroll::window(&mut pen, view, fit.window, fit.scroll),
        None => middle(&mut pen, view),
    }
    let middle_h = pen.y - start;
    bottom(&mut pen, view);
    pen.y += pen.px(PAD_BOTTOM) - pen.px(4.0);
    let measure = Measure {
        start,
        top: start - panel.y,
        middle: middle_h,
        bottom: pen.y - start - middle_h,
    };
    let Pen {
        mut canvas,
        runs,
        areas,
        ..
    } = pen;
    canvas.text(&runs, &fonts.list, 1.0);
    let parts = Parts {
        areas,
        #[cfg(test)]
        texts: runs
            .iter()
            .map(|run| String::from_utf16_lossy(&run.text))
            .collect(),
        ..Parts::default()
    };
    (canvas, parts, measure)
}

/// The part that may scroll: the question with its options, or the
/// command; or the words a card says when it ends.
fn middle(pen: &mut Pen, view: &View) {
    match (&view.held.asked, view.held.end) {
        (_, Some((end, _))) => {
            let words = end.words(super::place(view.held)).unwrap_or_default();
            pen.para(&words, BODY, pen.tokens.text_secondary, 2);
        }
        (Asked::Question(form), None) => question(pen, form, view),
        (Asked::Approval(approval), None) => approve(pen, approval),
    }
}

/// The keys line, the countdown and the buttons, under the middle part.
fn bottom(pen: &mut Pen, view: &View) {
    match (&view.held.asked, view.held.end) {
        (_, Some(_)) => {}
        (Asked::Question(form), None) => question_buttons(pen, form, view),
        (Asked::Approval(approval), None) => approve_buttons(pen, approval, view),
    }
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
    // The first message of a chat can be its name. What the chat wants must
    // stay readable, so only the name is cut.
    let (name, ending) = held.headline_parts();
    let ending_w = pen.fonts.measure(ending, SEMI).0;
    let words = format!("{}{ending}", pen.fonts.fit(name, SEMI, room - ending_w));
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
    pen.para(&question.text, BODY, tokens.text_primary, QUESTION_LINES);
    pen.y += pen.px(6.0);
    for (at, option) in question.options.iter().enumerate() {
        let state = RowState {
            chosen: pick.chosen.contains(&at),
            focused: view.keyboard && form.focus == Focus::Option(at),
            dim: false,
            digit: view.keyboard.then_some(at + 1),
            check: question.multi.then(|| pick.chosen.contains(&at)),
        };
        // An option without a meaning still wraps its label.
        let more = Some(option.more().unwrap_or(""));
        pen.row(
            &option.label,
            more,
            Hit::Press(Press::Option(at)),
            state,
            view,
        );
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
        None,
        Hit::Press(Press::Other),
        state,
        view,
    );
}

fn question_buttons(pen: &mut Pen, form: &Form, view: &View) {
    pen.y += pen.px(6.0);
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

fn approve(pen: &mut Pen, approval: &Approval) {
    let tokens = pen.tokens;
    pen.para(&approval.tool, SMALL, tokens.text_secondary, 1);
    pen.y += pen.px(2.0);
    let colour = if approval.risky {
        tokens.danger
    } else {
        tokens.text_primary
    };
    pen.para(&approval.command, BODY, colour, COMMAND_LINES);
    if approval.risky {
        pen.y += pen.px(2.0);
        pen.para(RISKY_LINE, SMALL, tokens.danger, 1);
    }
}

fn approve_buttons(pen: &mut Pen, approval: &Approval, view: &View) {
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
        let room = (pen.right - pen.left).round() as i32;
        let [full, shorter, shortest] = keys_lines(view.held);
        // Two rows at most, and no word alone on the second.
        let fits = |line: &String| {
            let rows = wrap(pen.fonts, line, SMALL, room, 3);
            rows.len() == 1 || rows.len() == 2 && rows[1].contains(' ')
        };
        let line = [full, shorter].into_iter().find(fits).unwrap_or(shortest);
        pen.para(&line, SMALL, tokens.text_secondary, 2);
        // Room for the link's focus frame under the line.
        pen.y += pen.px(8.0);
    } else if !view.keys.is_empty() {
        pen.para(&take_line(view.keys), SMALL, tokens.text_secondary, 1);
        pen.y += pen.px(4.0);
    }
    let place = super::place(view.held);
    let line = countdown(place, view.held.ends, view.now);
    let y = pen.y;
    pen.text(&line, SMALL, tokens.text_secondary, pen.left, y);
    if IN_APP_BUTTON {
        let link = super::in_app(place);
        let (w, h) = pen.fonts.measure(&link, SMALL);
        let key_w = if view.keyboard {
            pen.fonts.measure(IN_APP_KEY, SMALL).0 as f32 + pen.px(8.0)
        } else {
            0.0
        };
        let width = w as f32 + key_w;
        // The focus frame's padding: inside the card's right edge, so the
        // frame ends where the options and buttons do.
        let pad = pen.px(4.0);
        // A narrow card with large text: the link goes under the countdown.
        let taken = pen.fonts.measure(&line, SMALL).0 as f32 + pen.px(12.0) + pad;
        if taken + width > pen.right - pen.left {
            pen.y += pen.line(SMALL) + pen.px(6.0);
        }
        let y = pen.y;
        let hit = Hit::Press(Press::InApp);
        let colour = if view.hover == Some(hit) || view.held.focus() == Focus::InApp {
            tokens.accent_hover
        } else {
            tokens.accent
        };
        let x = pen.right - pad - width;
        pen.text(&link, SMALL, colour, x, y);
        if view.keyboard {
            let at = x + w as f32 + pen.px(8.0);
            pen.text(IN_APP_KEY, SMALL, tokens.text_secondary, at, y);
        }
        let area = Area::new(x - pad, y - pad, width + 2.0 * pad, h as f32 + 2.0 * pad);
        if view.keyboard && view.held.focus() == Focus::InApp {
            pen.canvas.outline(
                area,
                pen.px(4.0),
                look::border(tokens, pen.scale) * 2.0,
                tokens.focus_ring,
            );
        }
        pen.areas.push((area, hit));
    }
    pen.y += pen.line(SMALL) + pen.px(10.0);
}

mod layout;
mod scroll;
use layout::{Button, Pen, RowState};

#[cfg(test)]
mod tests;

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_hit: Hit {
        Hit::Close | Hit::Body => to::no(to::LOOKS),
        Hit::Press(Press::Option(_)) | Hit::Press(Press::Other) | Hit::Press(Press::Allow) | Hit::Press(Press::Deny) => to::row("waits.answer"),
        Hit::Press(Press::Back) | Hit::Press(Press::Next) => to::no(to::LOOKS),
        Hit::Press(Press::InApp) => to::row("chats.open"),
    }
}
