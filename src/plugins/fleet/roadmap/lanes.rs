//! "Work now": what the agents can take, what they hold, what waits for the
//! user and what was finished this week, in four columns; two, then one,
//! where there is less room.

use std::sync::Arc;

use egui::text::TextWrapping;
use egui::{pos2, vec2, Color32, CursorIcon, Galley, Id, Rect, Sense, Ui, UiBuilder};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::page::{buttons, lines, select};
use super::super::scale::Tips;
use super::draw::Pen;
use super::view::{Item, Lane, Tone};
use super::{words, Stop};

const GAP: f32 = 12.0;
const LEAST: f32 = 172.0;
const TOP: f32 = 3.0;
const PAD: egui::Vec2 = vec2(10.0, 8.0);
const BETWEEN: f32 = 8.0;

/// How many columns a width has room for.
fn columns(width: f32) -> usize {
    let fits = |count: usize| width >= count as f32 * LEAST + (count - 1) as f32 * GAP;
    let count = [4, 2].into_iter().find(|count| fits(*count));
    count.unwrap_or(1)
}

pub fn show(ui: &mut Ui, lanes: &[Lane], pen: &mut Pen) {
    let width = ui.available_width();
    let columns = columns(width);
    let wide = (width - GAP * (columns - 1) as f32) / columns as f32;
    for (row, part) in lanes.chunks(columns).enumerate() {
        if row > 0 {
            ui.add_space(18.0);
        }
        let top = ui.cursor().min;
        let mut bottom = top.y;
        for (at, lane) in part.iter().enumerate() {
            let left = top.x + at as f32 * (wide + GAP);
            let place = Rect::from_min_size(pos2(left, top.y), vec2(wide, 0.0));
            let nth = row * columns + at;
            let made = UiBuilder::new()
                .id_salt(("fleet-lane", nth))
                .max_rect(place);
            let mut column = ui.new_child(made);
            column.spacing_mut().item_spacing = vec2(0.0, 0.0);
            one(&mut column, nth, lane, pen);
            bottom = bottom.max(column.min_rect().bottom());
        }
        ui.allocate_exact_size(vec2(width, bottom - top.y), Sense::hover());
    }
}

fn colour(tone: Tone, tokens: &Tokens) -> Color32 {
    match tone {
        Tone::Ready => tokens.text_secondary,
        Tone::Work => tokens.info,
        Tone::Waits => tokens.warning,
        Tone::Done => tokens.success,
    }
}

fn one(ui: &mut Ui, nth: usize, lane: &Lane, pen: &mut Pen) {
    let tokens = pen.tokens;
    let width = ui.available_width();
    let colour = colour(lane.tone, tokens);
    let painter = ui.painter().clone();
    let (rect, _) = ui.allocate_exact_size(vec2(width, TOP + 8.0 + 17.0), Sense::hover());
    let top = Rect::from_min_size(rect.min, vec2(width, TOP));
    painter.rect_filled(top, 1.5, colour);
    let cut = |words: &str, font, colour, room| lines::cut(&painter, words, font, colour, room);
    let count = lane.count.to_string();
    let font = theme::regular(lines::SIZE);
    let count = cut(&count, font, tokens.text_secondary, 60.0);
    let room = width - count.size().x - 8.0;
    let font = theme::semibold(lines::SIZE);
    let name = cut(lane.name, font, tokens.text_primary, room);
    let y = rect.bottom() - name.size().y;
    let right = rect.right() - count.size().x;
    select::text(&painter, pos2(rect.left(), y), name);
    select::text(&painter, pos2(right, y), count);
    for (at, item) in lane.items.iter().enumerate() {
        ui.add_space(BETWEEN);
        the_task(ui, (nth, at), item, colour, pen);
    }
    if let Some(act) = &lane.more {
        ui.add_space(6.0);
        let size = vec2(width, buttons::SMALL_HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let words = words::more(lane.count - lane.items.len());
        let id = Id::new(("fleet-lane-more", nth));
        let at = rect.left_center() + vec2(PAD.x, 0.0);
        let response = buttons::link(ui, (at, false), &words, tokens.accent, id);
        pen.stop(ui, &response, Stop::More(nth), act.clone());
    }
}

/// The code in the column's colour, then the task's words, on two lines at
/// most.
fn laid(ui: &Ui, item: &Item, colour: Color32, width: f32, tokens: &Tokens) -> Arc<Galley> {
    let font = theme::semibold(lines::SIZE);
    let mut job = text::job(&item.code, font, colour, Some(17.0));
    let gap = if item.code.is_empty() { 0.0 } else { 6.0 };
    let font = theme::regular(lines::SIZE);
    let format = text::format(font, tokens.text_primary, Some(17.0));
    job.append(&item.words, gap, format);
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        max_rows: 2,
        break_anywhere: false,
        overflow_character: Some('\u{2026}'),
    };
    ui.painter().layout_job(job)
}

fn the_task(ui: &mut Ui, (lane, at): (usize, usize), item: &Item, colour: Color32, pen: &mut Pen) {
    let tokens = pen.tokens;
    let width = ui.available_width();
    let room = width - 2.0 * PAD.x;
    let words = laid(ui, item, colour, room, tokens);
    let font = theme::regular(lines::SMALL);
    let note = lines::cut(ui.painter(), &item.note, font, tokens.text_secondary, room);
    let under = if item.note.is_empty() {
        0.0
    } else {
        3.0 + note.size().y
    };
    let size = vec2(width, words.size().y + under + 2.0 * PAD.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter();
    let fill = if response.hovered() {
        theme::mix(tokens.elevated_bg, tokens.text_primary, 0.06)
    } else {
        tokens.elevated_bg
    };
    painter.rect_filled(rect, 8.0, fill);
    let below = rect.min + PAD + vec2(0.0, words.size().y + 3.0);
    let cut = words.elided || note.elided;
    select::text(painter, rect.min + PAD, words);
    select::text(painter, below, note);
    if cut && response.hovered() {
        let note = Some(item.note.as_str()).filter(|note| !note.is_empty());
        let note = note.map(|note| format!("\n{note}")).unwrap_or_default();
        let whole = format!("{} {}{note}", item.code, item.words);
        response.clone().tip(whole.trim_start());
    }
    pen.stop(ui, &response, Stop::Task(lane, at), item.act.clone());
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn a_narrow_page_has_two_columns_then_one() {
        let of = [900.0, 700.0, 360.0, 340.0].map(columns);
        assert_eq!(of, [4, 2, 2, 1]);
    }
}
