//! The groups of keys: the group's name, and under it a line for each key,
//! with the keys in small frames and what they do at the right. Two columns
//! where there is room; a group is never split.

use std::sync::Arc;

use egui::{pos2, vec2, Galley, Painter, Rect, ScrollArea, StrokeKind, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::overlay::{job, lit};
use super::super::page::lines;
use super::super::rows::{put, Look};
use super::{KeyList, Place, Row};

/// From this width on there are two columns.
const TWO: f32 = 760.0;
const BETWEEN: f32 = 28.0;
const IN: f32 = 10.0;
const HEAD: f32 = 30.0;
const LINE: f32 = 26.0;
/// Over a group that is not the first of its column.
const OVER: f32 = 12.0;
const SMALL: f32 = 12.0;
const WORDS: f32 = 14.0;
const CAP_PAD: f32 = 6.0;
const CAP_HIGH: f32 = 19.0;
const CAP_GAP: f32 = 4.0;
/// Between the widest keys and the words.
const GAP: f32 = 14.0;

pub const HERE: &str = "you are here";

/// "No key matches “zeta”."
pub fn none(text: &str) -> String {
    format!("No key matches \u{201c}{}\u{201d}.", text.trim())
}

/// What stands in a rectangle, from the top left of the box's inside.
pub struct Item {
    at: Rect,
    what: What,
}

enum What {
    Head(Place),
    /// A place in `KeyList::rows`, where its words begin, and the words.
    Row(usize, f32, Arc<Galley>),
    None(Arc<Galley>),
}

fn cap_width(painter: &Painter, key: &str) -> f32 {
    let job = text::job(key, theme::regular(SMALL), egui::Color32::WHITE, None);
    painter.layout_job(job).size().x + 2.0 * CAP_PAD
}

fn keys_width(painter: &Painter, row: &Row) -> f32 {
    let caps = row.keys.iter().map(|key| cap_width(painter, key) + CAP_GAP);
    caps.sum::<f32>() - CAP_GAP
}

/// Where all stands in a room so wide, and how high it is.
pub fn placed(painter: &Painter, look: &Look, list: &KeyList, wide: f32) -> (Vec<Item>, f32) {
    let tokens = look.tokens;
    let found = list.found();
    if found.is_empty() {
        let (font, colour) = (theme::regular(WORDS), tokens.text_secondary);
        let words = lines::cut(painter, &none(&list.text), font, colour, wide - 2.0 * IN);
        let at = Rect::from_min_size(pos2(0.0, 0.0), vec2(wide, HEAD));
        let what = What::None(words);
        return (vec![Item { at, what }], HEAD);
    }
    let columns = if wide >= TWO { 2 } else { 1 };
    let each = (wide - BETWEEN * (columns - 1) as f32) / columns as f32;
    let widest = found
        .iter()
        .map(|at| keys_width(painter, &list.rows[*at]))
        .fold(0.0, f32::max);
    let words_at = IN + widest.min(each * 0.45) + GAP;
    let mut high = vec![0.0_f32; columns];
    let mut items = Vec::new();
    for group in found.chunk_by(|a, b| list.rows[*a].place == list.rows[*b].place) {
        let column = (0..columns).min_by(|a, b| high[*a].total_cmp(&high[*b]));
        let column = column.unwrap_or(0);
        let x = column as f32 * (each + BETWEEN);
        let mut y = high[column];
        if y > 0.0 {
            y += OVER;
        }
        let mut add = |what: What, tall: f32| {
            let at = Rect::from_min_size(pos2(x, y), vec2(each, tall));
            items.push(Item { at, what });
            y += tall;
        };
        add(What::Head(list.rows[group[0]].place), HEAD);
        for at in group {
            let row = &list.rows[*at];
            let lit = lit(&row.does, &list.text);
            let font = theme::regular(WORDS);
            let mut words = job(&row.does, &lit, font, tokens.text_primary, tokens);
            words.wrap.max_width = (each - words_at - IN).max(1.0);
            let words = painter.layout_job(words);
            let tall = LINE.max(words.size().y + 7.0);
            add(What::Row(*at, words_at, words), tall);
        }
        high[column] = y;
    }
    (items, high.into_iter().fold(0.0, f32::max))
}

pub fn show(ui: &mut Ui, look: &Look, list: &mut KeyList) {
    let out = ScrollArea::vertical()
        .id_salt("fleet-keys")
        .auto_shrink(false)
        .vertical_scroll_offset(list.scrolled)
        .show_viewport(ui, |ui, view| {
            let from = ui.max_rect().min.to_vec2();
            ui.set_height(list.total);
            for item in &list.items {
                if view.y_range().intersects(item.at.y_range()) {
                    draw(ui.painter(), look, list, item, item.at.translate(from));
                }
            }
        });
    list.scrolled = out.state.offset.y;
}

fn draw(painter: &Painter, look: &Look, list: &KeyList, item: &Item, at: Rect) {
    let tokens = look.tokens;
    let left = at.left() + IN;
    let middle = at.center().y;
    match &item.what {
        What::Head(place) => {
            let here = list.here.contains(place);
            let colour = if here {
                tokens.accent
            } else {
                tokens.text_primary
            };
            let title = text::job(place.title(), theme::semibold(WORDS), colour, None);
            let wide = put(painter, left, middle, painter.layout_job(title));
            if list.here.first() == Some(place) {
                let grey = tokens.text_secondary;
                let words = text::job(HERE, theme::regular(SMALL), grey, None);
                put(
                    painter,
                    left + wide + 10.0,
                    middle,
                    painter.layout_job(words),
                );
            }
        }
        What::Row(row, words_at, words) => {
            let mut x = left;
            let middle = at.top() + LINE / 2.0;
            for key in &list.rows[*row].keys {
                x += cap(painter, x, middle, key, tokens) + CAP_GAP;
            }
            let first = words.rows.first().map_or(0.0, |row| row.height());
            let top = middle - first / 2.0 - 1.0;
            let to = pos2(at.left() + words_at, top);
            painter.galley(to, Arc::clone(words), tokens.text_primary);
        }
        What::None(words) => {
            put(painter, left, middle, Arc::clone(words));
        }
    }
}

/// A key in its frame; its width.
fn cap(painter: &Painter, x: f32, middle: f32, key: &str, tokens: &Tokens) -> f32 {
    let job = text::job(key, theme::regular(SMALL), tokens.text_secondary, None);
    let words = painter.layout_job(job);
    let size = vec2(words.size().x + 2.0 * CAP_PAD, CAP_HIGH);
    let frame = Rect::from_min_size(pos2(x, middle - size.y / 2.0), size);
    let line = theme::line(painter.ctx(), tokens.border);
    painter.rect(frame, 3.0, tokens.hover_bg, line, StrokeKind::Inside);
    put(painter, frame.left() + CAP_PAD, middle, words);
    size.x
}
