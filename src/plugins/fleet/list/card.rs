//! The card that follows the mouse while a chat, a favorite or a group is
//! dragged: its mark and its name. It never lies on the place where the
//! line lands, nor on the names beside that place: it is under the mouse,
//! or above it near the bottom edge.

use egui::epaint::Shadow;
use egui::{pos2, vec2, Painter, Pos2, Rect, Vec2};

use super::super::drop::{Kind, Placed, Shows};
use super::super::favorites;
use super::super::icons;
use super::super::marks;
use super::super::model::{ChatLine, GroupLine, Line};
use super::super::rows::{self, cut, put, Look, CHAT_NAME, ROW};
use super::super::sections::{GROUP_NAME, HEADER};
use super::super::MarkStyle;
use crate::core::theme;
use crate::ui::widgets::text;

pub(super) const HEIGHT: f32 = 24.0;
const WIDTH: f32 = 220.0;
/// From the mouse to the card.
const AWAY: f32 = 12.0;
/// From the card to what must stay free, and to the sides of the list.
const AIR: f32 = 3.0;
const PAD: f32 = 8.0;
const GAP: f32 = 5.0;
const DOT: f32 = 8.0;

/// The heights that must stay free: from the name above the drop line to the
/// name below it, or the name of the marked group.
pub(super) fn kept_free(placed: &[Placed], shows: Option<Shows>) -> Option<(f32, f32)> {
    let y = match shows? {
        Shows::Group(top, _) => return Some((top, top + HEADER)),
        Shows::Line(y) => y,
    };
    let above = placed.iter().rev().find(|line| line.bottom <= y + 1.0);
    let below = placed.iter().find(|line| line.top >= y - 1.0);
    let name_end = |line: &Placed| {
        let high = match line.kind {
            Kind::Chat { .. } => ROW,
            Kind::Group { .. } | Kind::Other => HEADER,
        };
        (line.top + high).min(line.bottom)
    };
    Some((
        above.map_or(y, |line| line.top).min(y - 1.0),
        below.map_or(y, name_end).max(y + 1.0),
    ))
}

/// Where the card goes, all of it `inside`.
fn place(at: Pos2, size: Vec2, inside: Rect, free: Option<(f32, f32)>) -> Rect {
    let (top, bottom) = free.unwrap_or((at.y, at.y));
    let clear = |y: f32| y >= bottom + AIR || y + size.y <= top - AIR;
    let or = |y: f32, other: f32| if clear(y) { y } else { other };
    let under = or(at.y + AWAY, bottom + AIR);
    let over = or(at.y - AWAY - size.y, top - AIR - size.y);
    let y = if under + size.y <= inside.bottom() {
        under
    } else if over >= inside.top() {
        over
    } else {
        under.min(inside.bottom() - size.y).max(inside.top())
    };
    let x = (at.x + AWAY).min(inside.right() - AIR - size.x);
    Rect::from_min_size(pos2(x.max(inside.left() + AIR), y), size)
}

/// Draws the card of `line`. A favorite has the number of the place it would
/// land at.
pub(super) fn draw(
    painter: &Painter,
    area: Rect,
    (at, free): (Pos2, Option<(f32, f32)>),
    line: &Line,
    number: Option<usize>,
    look: &Look,
) {
    let inside = Rect::from_x_y_ranges(area.x_range(), painter.clip_rect().y_range());
    let wide = WIDTH.min(inside.width() - 2.0 * AIR);
    let rect = place(at, vec2(wide, HEIGHT), inside, free);
    let tokens = look.tokens;
    if tokens.shadows {
        let shadow = Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: tokens.palette_shadow,
        };
        painter.add(shadow.as_shape(rect, 4));
    }
    painter.rect_filled(rect, 4.0, tokens.elevated_bg);
    let edge = egui::Stroke::new(1.0, tokens.border);
    painter.rect_stroke(rect, 4.0, edge, egui::StrokeKind::Inside);
    match line {
        Line::Chat(line) => chat(painter, rect, line, number, look),
        Line::Group(line) => group(painter, rect, line, look),
        _ => {}
    }
}

fn chat(painter: &Painter, rect: Rect, line: &ChatLine, number: Option<usize>, look: &Look) {
    let tokens = look.tokens;
    let middle = rect.center().y;
    let mut x = rect.left() + PAD;
    if number.is_some() {
        let size = favorites::draw::BADGE;
        let row = favorites::draw::row_of_badge(pos2(x, middle - size / 2.0));
        favorites::draw::badge(painter, row, number, tokens);
        x += size + GAP;
    }
    let mark = pos2(x, middle - marks::SIZE / 2.0);
    let style = match rows::style(look.settings) {
        MarkStyle::ShapesAndWords => MarkStyle::Shapes,
        style => style,
    };
    if line.stand_in {
        if style != MarkStyle::Off {
            let mark = Rect::from_min_size(mark, vec2(marks::SIZE, marks::SIZE));
            marks::stand_in(painter, mark, tokens);
            x += marks::SIZE + GAP;
        }
    } else {
        let used = marks::paint(painter, mark, line.chat.mark, style, tokens, look.clock);
        if used > 0.0 {
            x += used + GAP;
        }
    }
    x += icons::draw::row(painter, x, middle, &line.icon, tokens);
    let font = theme::regular(CHAT_NAME);
    let name = text::job(&line.chat.title, font, tokens.text_primary, None);
    put(
        painter,
        x,
        middle,
        cut(painter, name, rect.right() - PAD - x),
    );
}

fn group(painter: &Painter, rect: Rect, line: &GroupLine, look: &Look) {
    let tokens = look.tokens;
    let middle = rect.center().y;
    let mut x = rect.left() + PAD;
    if let Some(emoji) = &line.icon {
        x += icons::draw::group(painter, x, middle, emoji, tokens) + GAP;
    } else if let Some(colour) = line.colour {
        let dot = Rect::from_min_size(pos2(x, middle - DOT / 2.0), vec2(DOT, DOT));
        painter.rect_filled(dot, 2.0, rows::colour_of(colour, tokens));
        x += DOT + GAP;
    }
    let font = theme::semibold(GROUP_NAME);
    let name = text::job(&line.name, font, tokens.text_primary, None);
    put(
        painter,
        x,
        middle,
        cut(painter, name, rect.right() - PAD - x),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(kind: Kind, top: f32, bottom: f32) -> Placed {
        Placed { kind, top, bottom }
    }

    #[test]
    fn what_stays_free_is_the_line_and_the_names_beside_it() {
        let chat = |top: f32| placed(Kind::Chat { key: None }, top, top + 34.0);
        let head = |top: f32| placed(Kind::Group { id: "g".into() }, top, top + HEADER);
        let lines = [head(0.0), chat(24.0), chat(58.0), head(102.0), chat(126.0)];
        let free = |y| kept_free(&lines, Some(Shows::Line(y)));
        assert_eq!(free(58.0), Some((24.0, 80.0)), "between two chats");
        assert_eq!(free(24.0), Some((0.0, 46.0)), "the first place");
        assert_eq!(free(92.0), Some((58.0, 126.0)), "the last place");
        assert_eq!(free(160.0), Some((126.0, 161.0)), "the end of the list");
        let group = Some(Shows::Group(0.0, 92.0));
        assert_eq!(kept_free(&lines, group), Some((0.0, HEADER)));
        assert_eq!(kept_free(&lines, None), None);
    }

    #[test]
    fn the_card_is_in_the_list_and_off_the_landing_place() {
        let size = vec2(180.0, HEIGHT);
        for wide in [190.0, 240.0, 700.0] {
            let inside = Rect::from_min_size(pos2(10.0, 50.0), vec2(wide, 400.0));
            for x in [0.0, 60.0, wide - 2.0] {
                for y in 50..450 {
                    let at = pos2(10.0 + x, y as f32);
                    for (up, down) in [(40.0, 5.0), (5.0, 40.0), (12.0, 12.0), (90.0, -60.0)] {
                        let free = (at.y - up, at.y + down);
                        let card = place(at, size, inside, Some(free));
                        assert!(inside.contains_rect(card), "{card:?}");
                        let off = card.top() >= free.1 || card.bottom() <= free.0;
                        assert!(off, "{card:?} on {free:?}");
                    }
                }
            }
        }
    }
}
