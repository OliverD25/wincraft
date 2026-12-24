//! The band with the goal of now: how much of it is done as a ring, its name
//! and sentence, and how many tasks are done and wait for the user.

use std::sync::Arc;

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{pos2, vec2, Galley, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};

use super::super::page::{lines, select};
use super::draw::{fold, RADIUS};
use super::view::Goal;
use super::words;

const RING: f32 = 64.0;
const RING_LINE: f32 = 7.0;
const GOAL_PAD: egui::Vec2 = vec2(20.0, 16.0);
const GOAL_GAP: f32 = 18.0;
/// The flag before "Goal now", with the space after it.
const FLAG: f32 = 13.0;
const FLAG_ROOM: f32 = FLAG + 5.0;
/// With less room for the goal's words the numbers go under them.
const GOAL_WORDS: f32 = 240.0;
/// A line of them there.
const NUMBER: f32 = 26.0;

/// The band with the goal: the ring, its name and sentence, and the counts.
pub fn show(ui: &mut Ui, goal: &Goal, tokens: &Tokens) {
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let numbers = [
        goal.done.map(|(done, all)| {
            (
                format!("{done} of {all}"),
                words::TASKS_DONE,
                tokens.text_primary,
            )
        }),
        (goal.waits > 0).then(|| {
            let word = if goal.waits == 1 {
                words::WAITS
            } else {
                words::WAIT
            };
            (goal.waits.to_string(), word, tokens.warning)
        }),
    ];
    let small = |words: &str| {
        let font = theme::regular(lines::SMALL);
        lines::cut(&painter, words, font, tokens.text_secondary, 200.0)
    };
    let numbers: Vec<(Arc<Galley>, Arc<Galley>)> = numbers
        .into_iter()
        .flatten()
        .map(|(count, word, colour)| {
            let font = theme::semibold(19.0);
            (
                lines::cut(&painter, &count, font, colour, 200.0),
                small(word),
            )
        })
        .collect();
    let wide = |(count, word): &(Arc<Galley>, Arc<Galley>)| count.size().x.max(word.size().x);
    let ring = goal.done.map_or(0.0, |_| RING + GOAL_GAP);
    let aside: f32 = numbers.iter().map(|n| wide(n) + 2.0 * GOAL_GAP).sum();
    let room = width - 2.0 * GOAL_PAD.x - ring;
    let beside = room - aside >= GOAL_WORDS;
    let room = if beside { room - aside } else { room };
    let mut texts = vec![{
        let font = theme::semibold(lines::SMALL);
        (
            0.0,
            fold(
                &painter,
                words::GOAL,
                font,
                tokens.accent,
                (16.0, room - FLAG_ROOM, 1),
            ),
        )
    }];
    if !goal.name.is_empty() {
        let font = theme::semibold(19.0);
        let name = fold(
            &painter,
            &goal.name,
            font,
            tokens.text_primary,
            (25.0, room, 3),
        );
        texts.push((1.0, name));
    }
    if let Some(words) = &goal.words {
        let font = theme::regular(lines::SIZE);
        let words = fold(
            &painter,
            words,
            font,
            tokens.text_secondary,
            (18.0, room, 4),
        );
        texts.push((3.0, words));
    }
    let high: f32 = texts.iter().map(|(gap, text)| gap + text.size().y).sum();
    // Under the words: in one line, or each in its own.
    let number_wide =
        |(count, word): &(Arc<Galley>, Arc<Galley>)| count.size().x + 5.0 + word.size().x;
    let together: f32 = numbers.iter().map(|n| number_wide(n) + GOAL_GAP).sum();
    let apart = together - GOAL_GAP > room;
    let under = match numbers.len() {
        0 => 0.0,
        _ if beside => 0.0,
        count if apart => NUMBER * count as f32,
        _ => NUMBER,
    };
    let least = if ring > 0.0 { RING } else { 0.0 };
    let height = (high + under).max(least) + 2.0 * GOAL_PAD.y;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    band(&painter, rect, tokens);
    let left = rect.left() + GOAL_PAD.x;
    if let Some((done, all)) = goal.done {
        let centre = pos2(left + RING / 2.0, rect.center().y);
        the_ring(&painter, centre, (done, all), tokens);
    }
    let x = left + ring;
    let mut y = rect.center().y - (high + under) / 2.0;
    let flag = Rect::from_min_size(pos2(x, y + 1.0), vec2(FLAG, FLAG));
    icons::paint(&painter, flag, Icon::Flag, tokens.accent);
    for (at, (gap, text)) in texts.into_iter().enumerate() {
        y += gap;
        let next = y + text.size().y;
        let after = if at == 0 { FLAG_ROOM } else { 0.0 };
        select::text(&painter, pos2(x + after, y), text);
        y = next;
    }
    let line = theme::line(ui.ctx(), tokens.border);
    if beside {
        let mut right = rect.right() - GOAL_PAD.x;
        for number in numbers.iter().rev() {
            let wide = wide(number);
            let middle = right - wide / 2.0;
            let (count, word) = number;
            let high = count.size().y + word.size().y;
            let top = rect.center().y - high / 2.0;
            let at = pos2(middle - count.size().x / 2.0, top);
            select::text(&painter, at, Arc::clone(count));
            let at = pos2(middle - word.size().x / 2.0, top + count.size().y);
            select::text(&painter, at, Arc::clone(word));
            right -= wide + GOAL_GAP;
            painter.vline(right, (top - 2.0)..=(top + high + 2.0), line);
            right -= GOAL_GAP;
        }
        return;
    }
    let (left, mut x, mut bottom) = (x, x, y + NUMBER);
    for (count, word) in numbers {
        let after = x + count.size().x + 5.0;
        let end = after + word.size().x + GOAL_GAP;
        let base = |text: &Galley, drop: f32| bottom - text.size().y - drop;
        select::text(&painter, pos2(x, base(&count, 0.0)), Arc::clone(&count));
        select::text(&painter, pos2(after, base(&word, 3.0)), word);
        if apart {
            bottom += NUMBER;
            x = left;
        } else {
            x = end;
        }
    }
}

/// How much of the goal's tasks is done, as a ring with the number in it. It
/// says 100% only when all are done.
fn the_ring(painter: &Painter, centre: Pos2, (done, all): (u32, u32), tokens: &Tokens) {
    let radius = RING / 2.0 - 5.0;
    let track = Stroke::new(RING_LINE, lines::faint(tokens, 0.25));
    painter.circle_stroke(centre, radius, track);
    let part = done as f32 / all.max(1) as f32;
    let at = |turn: f32| {
        let angle = (turn - 0.25) * std::f32::consts::TAU;
        centre + radius * egui::Vec2::angled(angle)
    };
    if part >= 1.0 {
        painter.circle_stroke(centre, radius, Stroke::new(RING_LINE, tokens.accent));
    } else if part > 0.0 {
        let steps = ((part * 64.0).ceil() as usize).max(2);
        let line = (0..=steps).map(|step| at(part * step as f32 / steps as f32));
        painter.add(Shape::line(
            line.collect(),
            Stroke::new(RING_LINE, tokens.accent),
        ));
        for end in [0.0, part] {
            painter.circle_filled(at(end), RING_LINE / 2.0, tokens.accent);
        }
    }
    let percent = u64::from(done) * 100 / u64::from(all.max(1));
    let font = theme::semibold(15.0);
    let words = lines::cut(
        painter,
        &format!("{percent}%"),
        font,
        tokens.text_primary,
        RING,
    );
    select::text(painter, centre - words.size() / 2.0, words);
}

/// The goal's back: a fifth of the accent at the left, which is gone at
/// seven tenths of the width.
fn band(painter: &Painter, rect: Rect, tokens: &Tokens) {
    let from = theme::mix(tokens.window_bg, tokens.accent, 0.2);
    painter.rect_filled(rect, RADIUS, tokens.elevated_bg);
    let end = rect.left() + rect.width() * 0.7;
    let colour = |x: f32| {
        let part = ((x - rect.left()) / (end - rect.left())).clamp(0.0, 1.0);
        theme::mix(from, tokens.elevated_bg, part)
    };
    // The left corners as the rounded back has them, a hair inside of it.
    let inside = rect.shrink(0.5);
    let radius = f32::from(RADIUS) - 0.5;
    let mut edge = vec![pos2(end, inside.bottom()), pos2(end, inside.top())];
    for (y, start) in [
        (inside.top() + radius, -0.25_f32),
        (inside.bottom() - radius, -0.5),
    ] {
        for step in 0..=6 {
            let angle = (start - 0.25 * step as f32 / 6.0) * std::f32::consts::TAU;
            let centre = pos2(inside.left() + radius, y);
            edge.push(centre + radius * egui::Vec2::angled(angle));
        }
    }
    let mut mesh = Mesh::default();
    mesh.vertices.extend(edge.iter().map(|pos| Vertex {
        pos: *pos,
        uv: WHITE_UV,
        color: colour(pos.x),
    }));
    for at in 1..edge.len() as u32 - 1 {
        mesh.add_triangle(0, at, at + 1);
    }
    painter.add(Shape::mesh(mesh));
}
