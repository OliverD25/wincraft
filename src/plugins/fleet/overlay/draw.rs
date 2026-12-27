//! The frame of a box: at the top middle of the window, a field, what the box
//! holds, and a line with its keys.

use egui::{pos2, vec2, Event, Id, Rect, Sense, Shape, StrokeKind, Ui, UiBuilder};

use crate::core::theme;

use super::super::find::loupe;
use super::super::page::lines;
use super::super::rows::{put, Look};
use super::{focus, Open, Then};

/// From the top of the window, and the least space around the box.
const TOP: f32 = 48.0;
const SIDE: f32 = 16.0;
const FIELD: f32 = 42.0;
const FOOT: f32 = 30.0;
/// Around what the box holds.
const PAD: f32 = 6.0;
const IN: f32 = 16.0;
const LOUPE: f32 = 14.0;
const GAP: f32 = 9.0;
const SIZE: f32 = 14.0;
const SMALL: f32 = 12.0;

/// The field's own id: it is the same one in both boxes.
fn field_id() -> Id {
    Id::new("fleet-box-text")
}

pub fn show(ui: &mut Ui, look: &Look, open: &mut Open) -> Then {
    let tokens = look.tokens;
    let full = ui.max_rect();
    // The whole window: a click beside the box closes it and does no more.
    let outside = ui.interact(full, ui.id().with("outside"), Sense::click());
    let wanted = open.shows.content().width();
    let width = wanted.min(full.width() - 2.0 * SIDE).max(1.0);
    let corner = pos2(
        (full.center().x - width / 2.0).round(),
        full.top() + TOP.min(full.height() * 0.1).round(),
    );
    let painter = ui.painter().clone();
    let (shadow, back) = (painter.add(Shape::Noop), painter.add(Shape::Noop));
    let top = Rect::from_min_size(corner, vec2(width, FIELD));
    let before = open.text.clone();
    field(ui, top, look, open);
    let content = open.shows.content();
    if open.text != before {
        content.typed(&open.text);
    }
    let most = full.bottom() - SIDE - top.bottom() - 2.0 * PAD - FOOT;
    let inner = vec2(width - 2.0 * PAD, most.max(1.0));
    let high = content.height(ui, look, inner).min(inner.y);
    let body = Rect::from_min_size(
        pos2(top.left() + PAD, top.bottom() + PAD),
        vec2(inner.x, high),
    );
    let rect = Rect::from_min_max(corner, pos2(top.right(), body.bottom() + PAD + FOOT));
    let radius = tokens.radius_tile;
    let line = theme::line(ui.ctx(), tokens.border);
    painter.set(shadow, theme::window_shadow(tokens).as_shape(rect, radius));
    painter.set(
        back,
        egui::epaint::RectShape::new(rect, radius, tokens.elevated_bg, line, StrokeKind::Inside),
    );
    let foot = rect.with_min_y(rect.bottom() - FOOT);
    for y in [top.bottom(), foot.top()] {
        painter.hline(rect.x_range().shrink(1.0), y, line);
    }
    let words = lines::cut(
        &painter,
        content.foot(),
        theme::regular(SMALL),
        tokens.text_secondary,
        width - 2.0 * IN,
    );
    put(&painter, foot.left() + IN, foot.center().y, words);
    let mut inside = ui.new_child(UiBuilder::new().id_salt("inside").max_rect(body));
    inside.set_clip_rect(body.intersect(ui.clip_rect()));
    if let Some(act) = content.show(&mut inside, look) {
        return Then::Closes(Some(act));
    }
    let clicked = outside.clicked() || outside.secondary_clicked() || outside.middle_clicked();
    let at = outside.interact_pointer_pos();
    if clicked && !at.is_some_and(|at| rect.contains(at)) {
        return Then::Closes(None);
    }
    Then::Stays
}

/// The field with the magnifier. It gets the events that were held back.
fn field(ui: &mut Ui, rect: Rect, look: &Look, open: &mut Open) {
    let tokens = look.tokens;
    let middle = rect.center().y;
    let left = rect.left() + IN;
    loupe(
        ui.painter(),
        pos2(left + LOUPE / 2.0, middle),
        tokens.text_secondary,
    );
    let room = Rect::from_min_max(
        pos2(left + LOUPE + GAP, rect.top()),
        pos2(rect.right() - IN, rect.bottom()),
    );
    let id = field_id();
    if std::mem::take(&mut open.fresh) {
        egui::TextEdit::store_state(ui.ctx(), id, Default::default());
    }
    focus(ui.ctx(), Some(id));
    let typed: Vec<Event> = std::mem::take(&mut open.typed);
    let count = typed.len();
    let first = ui.input_mut(|i| {
        let first = i.events.len();
        i.events.extend(typed);
        first
    });
    let hint = egui::RichText::new(open.shows.content().hint())
        .font(theme::regular(SIZE))
        .color(tokens.text_disabled);
    let edit = egui::TextEdit::singleline(&mut open.text)
        .id(id)
        .font(theme::regular(SIZE))
        .text_color(tokens.text_primary)
        .hint_text(hint)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center)
        .desired_width(room.width());
    ui.put(room, edit);
    ui.input_mut(|i| {
        let end = (first + count).min(i.events.len());
        i.events.drain(first.min(end)..end);
    });
}
