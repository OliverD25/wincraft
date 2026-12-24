//! A track of the map: its stages as cards with arrows between them. A done
//! stage is small and green, the one of now is larger and filled, what comes
//! is an outline. A track with more cards than fit goes on in the next row.

use std::sync::Arc;

use egui::epaint::Shadow;
use egui::{
    pos2, vec2, Color32, CursorIcon, Galley, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    Ui,
};

use crate::core::theme::{self, Tokens};

use super::super::page::{lines, select};
use super::super::scale::Tips;
use super::draw::{fold, name_of, Pen, RADIUS};
use super::points::tick;
use super::view::{Card, Kind};
use super::{words, Act, Stop};

const ARROW: egui::Vec2 = vec2(22.0, 12.0);
const GAP: f32 = 5.0;
/// From one card to the next.
const BETWEEN: f32 = 2.0 * GAP + ARROW.x;
/// Above the cards, and between two rows of them.
const OVER: f32 = 16.0;
/// A row with the stage of now is at least this high.
const ROW: f32 = 158.0;
/// The sign "You are here" stands this far over its card.
const PILL_OVER: f32 = 10.0;
const PILL: f32 = 20.0;
/// How wide one part gets: a track of two cards does not fill the page.
const UNIT: f32 = 180.0;
const BAR: f32 = 5.0;
pub const BAR_GAP: f32 = 4.0;
/// More points than this are one bar.
pub const PIECES: usize = 12;

/// The measures of a kind of card.
struct Form {
    /// How many parts of the row it takes, and its least width.
    grow: f32,
    least: f32,
    /// Left and right, above, and below.
    pad: (f32, f32, f32),
    name: (f32, f32),
    goal: (f32, f32, usize),
}

fn form(kind: Kind) -> Form {
    let small = Form {
        grow: 1.0,
        least: 96.0,
        pad: (12.0, 10.0, 10.0),
        name: (13.0, 17.0),
        goal: (12.0, 16.0, 3),
    };
    match kind {
        Kind::Done | Kind::Later => small,
        Kind::Next => Form {
            grow: 1.35,
            least: 128.0,
            ..small
        },
        Kind::Now => Form {
            grow: 2.0,
            least: 170.0,
            pad: (16.0, 18.0, 16.0),
            name: (16.0, 21.0),
            goal: (13.0, 18.0, 4),
        },
    }
}

/// A card laid out for its width.
struct Laid {
    /// Each with the space above it.
    texts: Vec<(f32, Arc<Galley>)>,
    /// The words that did not fit.
    cut: bool,
    height: f32,
}

/// Draws the cards of a track; whether the goal of the `shown` stage is cut
/// or left out on its card.
pub fn track(
    ui: &mut Ui,
    track: usize,
    cards: &[Card],
    shown: Option<(&Card, bool)>,
    pen: &mut Pen,
) -> bool {
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let mut from = 0;
    let mut cut = false;
    while from < cards.len() {
        // A row that goes on starts with the arrow from the row above.
        let start = if from == 0 { 0.0 } else { ARROW.x + GAP };
        let room = width - start;
        let least: Vec<f32> = cards[from..]
            .iter()
            .map(|card| least(&painter, card, room))
            .collect();
        let count = fits(&least, room);
        let row = &cards[from..from + count];
        let wide = widths(row, &least[..count], room);
        let laid: Vec<Laid> = row
            .iter()
            .zip(&wide)
            .map(|(card, wide)| lay(&painter, card, *wide, pen.tokens))
            .collect();
        let highest = laid.iter().map(|laid| laid.height).fold(0.0, f32::max);
        let has_now = row.iter().any(|card| card.kind == Kind::Now);
        let height = if has_now {
            ROW.max(highest + 2.0 * PILL_OVER)
        } else {
            highest
        };
        ui.add_space(if from == 0 { OVER } else { OVER / 2.0 });
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let middle = rect.center().y;
        let mut x = rect.left() + start;
        for (at, ((card, wide), laid)) in row.iter().zip(wide).zip(laid).enumerate() {
            if from + at > 0 {
                let end = x - GAP;
                arrow(&painter, pos2(end - ARROW.x, middle), card.kind, pen.tokens);
            }
            let size = vec2(wide, laid.height);
            let place = Rect::from_min_size(pos2(x, middle - laid.height / 2.0), size);
            let own = shown.filter(|(own, _)| own.id == card.id);
            if own.is_some() {
                let told = matches!(card.kind, Kind::Now | Kind::Next);
                cut |= card.goal.is_some() && (!told || laid.cut);
            }
            let picked = own.is_some_and(|(_, picked)| picked);
            the_card(ui, place, (track, card, picked), laid, pen);
            x += wide + BETWEEN;
        }
        from += count;
    }
    cut
}

/// How wide a card is at least: its longest word stays whole.
fn least(painter: &Painter, card: &Card, room: f32) -> f32 {
    let form = form(card.kind);
    let inside = form.least - 2.0 * form.pad.0;
    let font = name_font(card.kind);
    let long = card
        .name
        .split_whitespace()
        .filter(|word| word.chars().count() as f32 * form.name.0 * 0.45 > inside);
    let wide = long.map(|word| {
        let word = lines::cut(painter, word, font.clone(), Color32::PLACEHOLDER, room);
        word.size().x.ceil() + 1.0
    });
    let widest = wide.fold(inside, f32::max) + 2.0 * form.pad.0;
    widest.min(room)
}

/// How many cards of these least widths fit in a row; one always does.
fn fits(least: &[f32], room: f32) -> usize {
    let mut taken = 0.0;
    let fitting = least.iter().enumerate().take_while(|(at, wide)| {
        taken += **wide + if *at > 0 { BETWEEN } else { 0.0 };
        *at == 0 || taken <= room + 0.5
    });
    fitting.count()
}

/// The widths of a row's cards: the room by their parts, none under its
/// least width.
fn widths(row: &[Card], least: &[f32], room: f32) -> Vec<f32> {
    let grow: Vec<f32> = row.iter().map(|card| form(card.kind).grow).collect();
    let room = room - BETWEEN * (row.len() - 1) as f32;
    let mut fixed = vec![false; row.len()];
    loop {
        let sum = |of: &[f32], is: bool| -> f32 {
            let all = of.iter().zip(&fixed);
            all.filter(|(_, fixed)| **fixed == is).map(|(w, _)| w).sum()
        };
        let parts = sum(&grow, false);
        let unit = if parts > 0.0 {
            ((room - sum(least, true)) / parts).clamp(0.0, UNIT)
        } else {
            0.0
        };
        let mut again = false;
        for at in 0..row.len() {
            if !fixed[at] && grow[at] * unit < least[at] {
                fixed[at] = true;
                again = true;
            }
        }
        if !again {
            let wide = |at: usize| {
                if fixed[at] {
                    least[at]
                } else {
                    grow[at] * unit
                }
            };
            return (0..row.len()).map(wide).collect();
        }
    }
}

fn name_font(kind: Kind) -> egui::FontId {
    let size = form(kind).name.0;
    match kind {
        Kind::Later => theme::regular(size),
        _ => theme::semibold(size),
    }
}

/// A done card's last line starts with a check mark.
fn tick_room(kind: Kind) -> f32 {
    if kind == Kind::Done {
        12.0
    } else {
        0.0
    }
}

fn lay(painter: &Painter, card: &Card, width: f32, tokens: &Tokens) -> Laid {
    let form = form(card.kind);
    let room = width - 2.0 * form.pad.0;
    let mut texts = Vec::new();
    let small = |words: &str, font, colour| fold(painter, words, font, colour, (17.0, room, 2));
    let font = theme::regular(lines::SMALL);
    texts.push((0.0, small(&card.id, font.clone(), tokens.text_secondary)));
    let colour = if card.kind == Kind::Later {
        tokens.text_secondary
    } else {
        tokens.text_primary
    };
    let (_, line) = form.name;
    let name = name_font(card.kind);
    texts.push((
        0.0,
        fold(painter, &card.name, name, colour, (line, room, 3)),
    ));
    let told = matches!(card.kind, Kind::Now | Kind::Next);
    if let Some(goal) = card.goal.as_deref().filter(|_| told) {
        let (size, line, rows) = form.goal;
        let colour = if card.kind == Kind::Now {
            tokens.text_primary
        } else {
            tokens.text_secondary
        };
        let font = theme::regular(size);
        texts.push((4.0, fold(painter, goal, font, colour, (line, room, rows))));
    }
    if !card.foot.is_empty() {
        let (font, colour) = match card.kind {
            Kind::Done => (font, tokens.success),
            Kind::Now => (theme::semibold(lines::SMALL), tokens.text_primary),
            _ => (font, tokens.text_secondary),
        };
        let room = room - tick_room(card.kind);
        let foot = fold(painter, &card.foot, font, colour, (17.0, room, 2));
        texts.push((7.0, foot));
    }
    let high: f32 = texts.iter().map(|(gap, text)| gap + text.size().y).sum();
    let bar = if card.total > 0 { 6.0 + BAR } else { 0.0 };
    Laid {
        cut: texts.iter().any(|(_, text)| text.elided),
        texts,
        height: high + bar + form.pad.1 + form.pad.2,
    }
}

fn the_card(
    ui: &Ui,
    rect: Rect,
    (track, card, picked): (usize, &Card, bool),
    laid: Laid,
    pen: &mut Pen,
) {
    let tokens = pen.tokens;
    let id = name_of(ui, "fleet-stage", track, &card.id);
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter();
    back(ui, rect, card.kind, pen.shadows, tokens);
    if picked && card.kind != Kind::Now || response.hovered() {
        let line = theme::stroke(ui.ctx(), 1.5, tokens.accent);
        painter.rect_stroke(rect, RADIUS, line, StrokeKind::Inside);
    }
    let form = form(card.kind);
    let x = rect.left() + form.pad.0;
    let mut y = rect.top() + form.pad.1;
    let foot = laid.texts.len() - 1;
    for (at, (gap, text)) in laid.texts.into_iter().enumerate() {
        y += gap;
        let next = y + text.size().y;
        let mut x = x;
        if at == foot && card.kind == Kind::Done {
            tick(painter, pos2(x - 3.0, y + 1.5), tokens.success);
            x += tick_room(card.kind);
        }
        select::text(painter, pos2(x, y), text);
        y = next;
    }
    if card.total > 0 {
        let at = Rect::from_min_size(pos2(x, y + 6.0), vec2(rect.width() - 2.0 * form.pad.0, BAR));
        let colour = match card.kind {
            Kind::Now => tokens.accent,
            _ => tokens.success,
        };
        bar(painter, at, (card.met, card.total), colour, tokens);
    }
    if card.kind == Kind::Now {
        pill(painter, rect.left_top() + vec2(14.0, -PILL_OVER), tokens);
    }
    if laid.cut && response.hovered() {
        let goal = card.goal.as_deref().map(|goal| format!("\n{goal}"));
        let whole = format!("{}{}", card.name, goal.unwrap_or_default());
        response.clone().tip(&whole);
    }
    let act = Act::Pick(track, card.id.clone());
    pen.stop(ui, &response, Stop::Stage(track, card.id.clone()), act);
}

/// The card without its words.
fn back(ui: &Ui, rect: Rect, kind: Kind, shadows: bool, tokens: &Tokens) {
    let painter = ui.painter();
    let fill = |colour: Color32, part: f32| theme::mix(tokens.window_bg, colour, part);
    match kind {
        Kind::Done => {
            painter.rect_filled(rect, RADIUS, fill(tokens.success, 0.13));
        }
        Kind::Now => {
            if shadows {
                let shadow = Shadow {
                    offset: [0, 6],
                    blur: 22,
                    spread: 0,
                    color: tokens.accent.gamma_multiply(0.26),
                };
                painter.add(shadow.as_shape(rect, RADIUS));
            }
            painter.rect_filled(rect, RADIUS, fill(tokens.accent, 0.22));
            let line = theme::stroke(ui.ctx(), 2.0, tokens.accent);
            painter.rect_stroke(rect, RADIUS, line, StrokeKind::Outside);
        }
        Kind::Next => {
            let line = theme::line(ui.ctx(), tokens.text_secondary);
            painter.rect_stroke(rect, RADIUS, line, StrokeKind::Inside);
        }
        Kind::Later => {
            let line = theme::line(ui.ctx(), tokens.border);
            let around = around(rect.shrink(line.width / 2.0));
            painter.extend(Shape::dashed_line(&around, line, 4.0, 3.0));
        }
    }
}

/// The edge of a card with its round corners, as one line.
pub fn around(rect: Rect) -> Vec<Pos2> {
    let radius = f32::from(RADIUS);
    let inside = rect.shrink(radius);
    let corners = [
        (inside.right_top(), -0.25_f32),
        (inside.right_bottom(), 0.0),
        (inside.left_bottom(), 0.25),
        (inside.left_top(), 0.5),
    ];
    let mut line: Vec<Pos2> = Vec::new();
    for (centre, start) in corners {
        for step in 0..=5 {
            let angle = (start + 0.25 * step as f32 / 5.0) * std::f32::consts::TAU;
            line.push(centre + radius * egui::Vec2::angled(angle));
        }
    }
    line.extend(line.first().copied());
    line
}

/// One piece for each point, the met ones in colour. Many points, and
/// pieces that would be shorter than their gaps, are one bar.
pub fn bar(
    painter: &Painter,
    rect: Rect,
    (met, total): (usize, usize),
    colour: Color32,
    tokens: &Tokens,
) {
    let faint = lines::faint(tokens, 0.28);
    if total > PIECES || rect.width() < 2.0 * BAR_GAP * total as f32 {
        let part = met as f32 / total as f32;
        let pieces = [(0.0, part, colour)];
        let pieces = if met > 0 { &pieces[..] } else { &[] };
        lines::bar(painter, rect, 3, faint, pieces);
        return;
    }
    let gaps = BAR_GAP * (total - 1) as f32;
    let wide = (rect.width() - gaps) / total as f32;
    for at in 0..total {
        let x = rect.left() + at as f32 * (wide + BAR_GAP);
        let piece = Rect::from_min_size(pos2(x, rect.top()), vec2(wide, rect.height()));
        let colour = if at < met { colour } else { faint };
        painter.rect_filled(piece, 3.0, colour);
    }
}

/// "You are here", over the card's upper edge.
fn pill(painter: &Painter, at: Pos2, tokens: &Tokens) {
    let font = theme::semibold(lines::SMALL);
    let words = lines::cut(painter, words::HERE, font, tokens.window_bg, 300.0);
    let rect = Rect::from_min_size(at, vec2(words.size().x + 18.0, PILL));
    painter.rect_filled(rect, PILL / 2.0, tokens.accent);
    select::text(painter, rect.center() - words.size() / 2.0, words);
}

/// The way to the next stage: a green line to one that is done or now, a
/// pale one in pieces to what comes.
fn arrow(painter: &Painter, at: Pos2, to: Kind, tokens: &Tokens) {
    let place = |x: f32, y: f32| at + vec2(x, y - ARROW.y / 2.0);
    let line = [place(1.0, 6.0), place(19.0, 6.0)];
    let point = [place(14.5, 2.0), place(19.5, 6.0), place(14.5, 10.0)];
    if matches!(to, Kind::Done | Kind::Now) {
        let stroke = Stroke::new(1.5, tokens.success);
        painter.line_segment(line, stroke);
        painter.add(Shape::line(point.to_vec(), stroke));
    } else {
        let stroke = Stroke::new(1.5, tokens.text_disabled);
        painter.extend(Shape::dashed_line(&line, stroke, 3.0, 3.0));
        painter.add(Shape::line(point.to_vec(), stroke));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_takes_the_cards_that_fit() {
        assert_eq!(fits(&[96.0, 96.0, 96.0], 1000.0), 3);
        assert_eq!(fits(&[96.0, 96.0, 96.0], 2.0 * 96.0 + BETWEEN), 2);
        assert_eq!(fits(&[500.0, 96.0], 300.0), 1, "one card is always there");
    }
}
