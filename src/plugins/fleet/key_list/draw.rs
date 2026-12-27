//! The groups of keys: the group's name, and under it a line for each key,
//! with the keys in small frames and what they do at the right. Two columns
//! where there is room; a group is never split. A folded group is one line.

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    pos2, vec2, CursorIcon, Galley, Painter, Rect, Response, ScrollArea, Sense, StrokeKind, Ui,
    Vec2,
};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::overlay::{job, lit};
use super::super::page::lines;
use super::super::rows::{chevron, cut, put, Look};
use super::{KeyList, Place, Row};

/// From this width on there are two columns.
const TWO: f32 = 760.0;
const BETWEEN: f32 = 28.0;
const IN: f32 = 10.0;
const HEAD: f32 = 30.0;
const LINE: f32 = 26.0;
/// Over a group that is not the first of its column.
const OVER: f32 = 12.0;
/// The arrow of a line that folds.
const ARROW: f32 = 10.0;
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
    /// A group's line, and how many keys it has.
    Head(Place, usize),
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

/// The lines of a group with their words, at their height.
struct Group {
    place: Place,
    rows: Vec<(usize, Arc<Galley>, f32)>,
}

impl Group {
    fn tall(&self, folded: bool) -> f32 {
        let rows = self.rows.iter().map(|(.., tall)| tall);
        HEAD + if folded { 0.0 } else { rows.sum::<f32>() }
    }
}

/// "The page Roadmap · 7 keys".
pub fn folded(place: Place, count: usize) -> String {
    let keys = if count == 1 { "key" } else { "keys" };
    format!("{} \u{b7} {count} {keys}", place.title())
}

fn shorter(high: &[f32]) -> usize {
    let columns = 0..high.len();
    let column = columns.min_by(|a, b| high[*a].total_cmp(&high[*b]));
    column.unwrap_or(0)
}

/// Between two groups. Folded lines stand close together.
fn over(high: f32, after_folded: bool, folded: bool) -> f32 {
    if high == 0.0 || after_folded && folded {
        0.0
    } else {
        OVER
    }
}

/// Where all stands in a `room`, and how high it is.
pub fn placed(painter: &Painter, look: &Look, list: &mut KeyList, room: Vec2) -> (Vec<Item>, f32) {
    let tokens = look.tokens;
    let wide = room.x;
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
    // Of all keys, so that the words stay where they are when one unfolds.
    let widest = list.rows.iter().map(|row| keys_width(painter, row));
    let words_at = IN + widest.fold(0.0, f32::max).min(each * 0.45) + GAP;
    let row = |at: &usize| {
        let row = &list.rows[*at];
        let lit = lit(&row.does, &list.text);
        let font = theme::regular(WORDS);
        let mut words = job(&row.does, &lit, font, tokens.text_primary, tokens);
        words.wrap.max_width = (each - words_at - IN).max(1.0);
        let words = painter.layout_job(words);
        let tall = LINE.max(words.size().y + 7.0);
        (*at, words, tall)
    };
    let groups = found.chunk_by(|a, b| list.rows[*a].place == list.rows[*b].place);
    let groups: Vec<Group> = groups
        .map(|group| Group {
            place: list.rows[group[0]].place,
            rows: group.iter().map(row).collect(),
        })
        .collect();
    if !list.is_searched() && !list.folds.has_columns(columns) {
        choose_columns(list, &groups, (columns, room.y));
    }
    let mut high = vec![(0.0_f32, false); columns];
    let mut items = Vec::new();
    for group in groups {
        let place = group.place;
        let column = if list.is_searched() {
            shorter(&high.iter().map(|(high, _)| *high).collect::<Vec<_>>())
        } else {
            list.folds.column(place)
        };
        let folded = list.is_folded(place);
        let (above, after_folded) = high[column];
        let x = column as f32 * (each + BETWEEN);
        let mut y = above + over(above, after_folded, folded);
        let mut add = |what: What, tall: f32| {
            let at = Rect::from_min_size(pos2(x, y), vec2(each, tall));
            items.push(Item { at, what });
            y += tall;
        };
        add(What::Head(place, group.rows.len()), HEAD);
        for (at, words, tall) in group.rows.into_iter().filter(|_| !folded) {
            add(What::Row(at, words_at, words), tall);
        }
        high[column] = (y, folded);
    }
    let total = high.into_iter().map(|(high, _)| high).fold(0.0, f32::max);
    (items, total)
}

/// The column of each group, from their heights as the box opens. The folded
/// lines stand together in the shorter column, and the hotkeys at the end of
/// the last one. Where the hotkeys have no room, they are a folded line too.
fn choose_columns(list: &mut KeyList, groups: &[Group], (columns, room): (usize, f32)) {
    let mut high = vec![0.0_f32; columns];
    let mut all = Vec::new();
    let is_line =
        |group: &&Group| list.folds.can_fold(group.place) && group.place != Place::Outside;
    let is_outside = |group: &&Group| group.place == Place::Outside;
    for group in groups
        .iter()
        .filter(|one| !is_line(one) && !is_outside(one))
    {
        let column = shorter(&high);
        high[column] += over(high[column], false, false) + group.tall(false);
        all.push((group.place, column));
    }
    let block = shorter(&high);
    for (at, group) in groups.iter().filter(is_line).enumerate() {
        high[block] += over(high[block], at > 0, true) + group.tall(true);
        all.push((group.place, block));
    }
    let mut folds = false;
    if let Some(outside) = groups.iter().find(is_outside) {
        let last = columns - 1;
        folds = high[last] + over(high[last], false, false) + outside.tall(false) > room;
        all.push((Place::Outside, if folds { block } else { last }));
    }
    list.folds.set_columns(columns, all, folds);
}

/// From the top to the bottom of a group.
pub fn span(items: &[Item], place: Place) -> Option<(f32, f32)> {
    let is_head = |item: &&Item| matches!(item.what, What::Head(..));
    let from = items.iter().position(|item| {
        let What::Head(one, _) = item.what else {
            return false;
        };
        one == place
    })?;
    let mut bottom = items[from].at.bottom();
    for item in items[from + 1..].iter().take_while(|item| !is_head(item)) {
        bottom = item.at.bottom();
    }
    Some((items[from].at.top(), bottom))
}

/// Draws it all. The group whose line was clicked.
pub fn show(ui: &mut Ui, look: &Look, list: &mut KeyList) -> Option<Place> {
    let mut clicked = None;
    let out = ScrollArea::vertical()
        .id_salt("fleet-keys")
        .auto_shrink(false)
        .vertical_scroll_offset(list.scrolled)
        .show_viewport(ui, |ui, view| {
            let from = ui.max_rect().min.to_vec2();
            ui.set_height(list.total);
            for item in &list.items {
                if !view.y_range().intersects(item.at.y_range()) {
                    continue;
                }
                let at = item.at.translate(from);
                match &item.what {
                    What::Head(place, count) if can_fold(list, *place) => {
                        let id = ui.id().with(("fleet-keys", place));
                        let response = ui
                            .interact(at, id, Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        fold_line(ui.painter(), look, list, (*place, *count), (at, &response));
                        if response.clicked() {
                            clicked = Some(*place);
                        }
                    }
                    _ => draw(ui.painter(), look, list, item, at),
                }
            }
        });
    list.scrolled = out.state.offset.y;
    clicked
}

fn can_fold(list: &KeyList, place: Place) -> bool {
    !list.is_searched() && list.folds.can_fold(place)
}

/// The line of a group that can be folded: the arrow, the name, and while it
/// is folded how many keys it has.
fn fold_line(
    painter: &Painter,
    look: &Look,
    list: &KeyList,
    (place, count): (Place, usize),
    (at, response): (Rect, &Response),
) {
    let tokens = look.tokens;
    if list.folds.is_marked(place) {
        let line = theme::line(painter.ctx(), tokens.accent);
        let (radius, fill) = (tokens.radius_row, tokens.selection_bg);
        painter.rect(at, radius, fill, line, StrokeKind::Inside);
    } else if response.hovered() {
        painter.rect_filled(at, tokens.radius_row, tokens.hover_bg);
    }
    let (left, middle) = (at.left() + IN, at.center().y);
    let is_folded = list.folds.is_folded(place);
    let grey = tokens.text_secondary;
    chevron(
        painter,
        pos2(left, middle - ARROW / 2.0 + 1.0),
        is_folded,
        grey,
    );
    let mut words = LayoutJob::default();
    let name = text::format(theme::semibold(WORDS), tokens.text_primary, None);
    words.append(place.title(), 0.0, name);
    if is_folded {
        let all = folded(place, count);
        let rest = text::format(theme::regular(WORDS), grey, None);
        words.append(&all[place.title().len()..], 0.0, rest);
    }
    let words = cut(painter, words, at.right() - IN - left - ARROW - 8.0);
    put(painter, left + ARROW + 8.0, middle, words);
}

fn draw(painter: &Painter, look: &Look, list: &KeyList, item: &Item, at: Rect) {
    let tokens = look.tokens;
    let left = at.left() + IN;
    let middle = at.center().y;
    match &item.what {
        What::Head(place, _) => {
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
