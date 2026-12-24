//! The strip under the goal: the stage of now with its sentence, a bar with
//! a piece for each of its points, and the names of the other stages of
//! now. It is flat, in the colour of work and with a line at its left edge,
//! so nobody takes it for the goal above it.

use std::sync::Arc;

use egui::{pos2, vec2, Color32, CornerRadius, Galley, Id, Painter, Pos2, Rect, Sense, Ui, Vec2};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};

use super::super::page::{buttons, lines, select};
use super::super::scale::Tips;
use super::cards::{self, bar};
use super::draw::{fold, Pen, GAP, RADIUS};
use super::view::{Card, Now};
use super::{words, Act, Stop};

/// The line at the left edge.
const EDGE: f32 = 3.0;
const PAD: Vec2 = vec2(17.0, 9.0);
const SIGN: f32 = 14.0;
const SIGN_GAP: f32 = 6.0;
const NAME: f32 = 15.0;
const NAME_LINE: f32 = 20.0;
/// With less room for the words the bar goes under them.
const WORDS: f32 = 240.0;
const PIECE: f32 = 13.0;
/// A bar that is not in pieces.
const WHOLE: f32 = 130.0;
const BAR: f32 = 6.0;
/// The bar with its count, under the words.
const UNDER: f32 = 22.0;
/// A line of "Also now".
const ALSO: f32 = 20.0;
const DOT: &str = "\u{b7}";

/// The colour of work, a little stronger: small letters of the plain colour
/// are too pale on the strip in the light theme.
fn ink(tokens: &Tokens) -> Color32 {
    theme::mix(tokens.info, tokens.text_primary, 0.15)
}

/// `all`: the stages of now by their track, first the one that is told.
pub fn show(ui: &mut Ui, all: &[Now], pen: &mut Pen) {
    let Some(((track, card), others)) = all.split_first() else {
        return;
    };
    let tokens = pen.tokens;
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let inside = width - EDGE - 2.0 * PAD.x;
    let small = |words: &str, strong: bool, colour, room| {
        let font = if strong {
            theme::semibold(lines::SMALL)
        } else {
            theme::regular(lines::SMALL)
        };
        lines::cut(&painter, words, font, colour, room)
    };
    let count = (card.total > 0).then(|| small(&card.foot, true, tokens.text_primary, inside));
    let long = |count: &Arc<Galley>| {
        let bar = if card.total > cards::PIECES {
            WHOLE
        } else {
            card.total as f32 * (PIECE + cards::BAR_GAP) - cards::BAR_GAP
        };
        bar.min(inside - GAP - count.size().x).max(0.0)
    };
    let aside = count.as_ref().map_or(0.0, |count| {
        long(count) + GAP + count.size().x + 2.0 * PAD.x
    });
    let beside = inside - aside >= WORDS;
    let room = if beside { inside - aside } else { inside };
    let label = small(words::STAGE_NOW, true, ink(tokens), inside);
    let before = SIGN + SIGN_GAP + label.size().x + 10.0;
    let font = theme::semibold(NAME);
    let named = |room: f32, rows| {
        let line = (NAME_LINE, room, rows);
        fold(
            &painter,
            &card.name,
            font.clone(),
            tokens.text_primary,
            line,
        )
    };
    let one = named((room - before).max(1.0), 1);
    let in_line = !one.elided;
    let name = if in_line { one } else { named(room, 3) };
    let goal = card.goal.as_deref();
    let goal = goal.map(|goal| small(goal, false, tokens.text_secondary, room));
    let first = if in_line { 0.0 } else { label.size().y + 1.0 };
    let high = first + name.size().y + goal.as_ref().map_or(0.0, |goal| 1.0 + goal.size().y);
    let under = if count.is_some() && !beside {
        UNDER
    } else {
        0.0
    };
    let also = Also::lay(&painter, others, inside, pen);
    let height = high + under + also.height() + 2.0 * PAD.y;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let corners = CornerRadius {
        nw: 0,
        sw: 0,
        ne: RADIUS,
        se: RADIUS,
    };
    let fill = theme::mix(tokens.window_bg, tokens.info, 0.13);
    painter.rect_filled(rect, corners, fill);
    let edge = Rect::from_min_size(rect.min, vec2(EDGE, height));
    painter.rect_filled(edge, 0.0, tokens.info);

    let x = rect.left() + EDGE + PAD.x;
    let mut y = rect.top() + PAD.y;
    // The label stands on the line of the name's letters.
    let line = if in_line { NAME_LINE } else { label.size().y };
    let sign = pos2(x, y + (line - SIGN) / 2.0);
    let sign = Rect::from_min_size(sign, Vec2::splat(SIGN));
    icons::paint(&painter, sign, Icon::MapPin, tokens.info);
    let at = pos2(
        x + SIGN + SIGN_GAP,
        y + (line - label.size().y) / 2.0 + if in_line { 1.0 } else { 0.0 },
    );
    select::text(&painter, at, label);
    y += first;
    let place = |at: Pos2, text: &Galley| Rect::from_min_size(at, text.size());
    let at = pos2(if in_line { x + before } else { x }, y);
    whole(ui, "name", place(at, &name), name.elided, &card.name);
    y += name.size().y;
    select::text(&painter, at, name);
    if let Some((shown, goal)) = goal.zip(card.goal.as_deref()) {
        let at = pos2(x, y + 1.0);
        whole(ui, "goal", place(at, &shown), shown.elided, goal);
        y = at.y + shown.size().y;
        select::text(&painter, at, shown);
    }
    if let Some(count) = count {
        let long = long(&count);
        let (left, middle) = if beside {
            let right = rect.right() - PAD.x - count.size().x;
            (right - GAP - long, rect.top() + PAD.y + high / 2.0)
        } else {
            y += UNDER;
            (x, y - UNDER / 2.0 + 2.0)
        };
        let at = Rect::from_min_size(pos2(left, middle - BAR / 2.0), vec2(long, BAR));
        bar(&painter, at, (card.met, card.total), tokens.info, tokens);
        let at = pos2(at.right() + GAP, middle - count.size().y / 2.0);
        select::text(&painter, at, count);
    }
    let picked = (*track, card.id.as_str());
    also.show(ui, pos2(x, y), picked, pen);
}

/// The whole of a text that was cut, while the mouse is on it.
fn whole(ui: &Ui, part: &str, rect: Rect, cut: bool, words: &str) {
    if cut {
        let id = ui.id().with(("fleet-stage-now", part));
        ui.interact(rect, id, Sense::hover()).tip(words);
    }
}

/// "Also now: Supplier prices \u{b7} Search pages", on as many lines as the
/// names need.
struct Also<'a> {
    label: Arc<Galley>,
    dot: Arc<Galley>,
    /// The stage, its name, and where it stands: from the left, and the line.
    names: Vec<(usize, &'a Card, Arc<Galley>, f32, usize)>,
    lines: usize,
}

impl<'a> Also<'a> {
    fn lay(painter: &Painter, others: &[Now<'a>], room: f32, pen: &Pen) -> Self {
        let font = theme::regular(lines::SMALL);
        let small = |words: &str, colour| lines::cut(painter, words, font.clone(), colour, room);
        let label = small(words::ALSO_NOW, pen.tokens.text_secondary);
        let dot = small(DOT, pen.tokens.text_secondary);
        let (mut x, mut line) = (label.size().x + GAP, 0);
        let mut names = Vec::new();
        for (at, (track, card)) in others.iter().enumerate() {
            let name = small(&card.name, ink(pen.tokens));
            let gap = if at > 0 {
                dot.size().x + 2.0 * GAP
            } else {
                0.0
            };
            if x + gap + name.size().x > room {
                (x, line) = (0.0, line + 1);
            } else {
                x += gap;
            }
            let after = x + name.size().x;
            names.push((*track, *card, name, x, line));
            x = after;
        }
        Self {
            label,
            dot,
            lines: if names.is_empty() { 0 } else { line + 1 },
            names,
        }
    }

    fn height(&self) -> f32 {
        match self.lines {
            0 => 0.0,
            lines => 3.0 + lines as f32 * ALSO,
        }
    }

    fn show(self, ui: &Ui, at: Pos2, told: (usize, &str), pen: &mut Pen) {
        if self.lines == 0 {
            return;
        }
        let painter = ui.painter();
        let middle = |line: usize| at.y + 3.0 + (line as f32 + 0.5) * ALSO;
        let top = |text: &Galley, line| middle(line) - text.size().y / 2.0;
        let place = pos2(at.x, top(&self.label, 0));
        select::text(painter, place, self.label);
        for (nth, (track, card, name, x, line)) in self.names.into_iter().enumerate() {
            if nth > 0 && x > 0.0 {
                let left = at.x + x - GAP - self.dot.size().x;
                let place = pos2(left, top(&self.dot, line));
                select::text(painter, place, Arc::clone(&self.dot));
            }
            let cut = name.elided;
            let id: Id = ui.id().with(("fleet-also-now", told, track, &card.id));
            let place = pos2(at.x + x, middle(line));
            let response = buttons::link_of(ui, (place, false), name, ink(pen.tokens), id);
            let act = Act::Pick(track, card.id.clone());
            pen.stop(ui, &response, Stop::Also(nth), act);
            if cut {
                response.tip(&card.name);
            }
        }
    }
}
