//! The note about a step that looks wrong: one line in the step's frame.
//! Enter saves it and goes on, Ctrl+Enter also sends the report, Esc
//! cancels. While it has the keyboard no other key of the window acts.

use egui::{vec2, Key, Margin, StrokeKind, Ui};

use crate::core::theme;

use super::super::buttons::{Button, Kind};
use super::super::{lines, select};
use super::act::Act;
use super::{words, Face, WalkUi};

/// The most letters of a note.
const LIMIT: usize = 400;
const SIZE: f32 = 14.0;

pub(super) fn show(ui: &mut Ui, face: &Face, chat: bool, walk: &mut WalkUi) -> Option<Act> {
    let tokens = face.tokens;
    let note = walk.note.as_mut()?;
    ui.add_space(10.0);
    let hint = egui::RichText::new(words::NOTE_HINT)
        .font(theme::regular(SIZE))
        .color(tokens.text_disabled);
    let frame = egui::Frame::NONE
        .fill(tokens.sunken_bg())
        .corner_radius(4.0)
        .inner_margin(Margin::symmetric(10, 7));
    let field = frame.show(ui, |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut note.text)
                .id_salt(("fleet-walk-note", note.step.as_str()))
                .font(theme::regular(SIZE))
                .text_color(tokens.text_primary)
                .hint_text(hint)
                .frame(egui::Frame::NONE)
                .margin(Margin::ZERO)
                .char_limit(LIMIT)
                .desired_width(f32::INFINITY),
        )
    });
    // It marks its own text.
    select::control(&field.inner);
    let changed = field.inner.changed();
    let line = theme::line(ui.ctx(), tokens.accent);
    let rect = field.response.rect;
    ui.painter()
        .rect_stroke(rect, 4.0, line, StrokeKind::Inside);
    let had = field.inner.has_focus() || field.inner.lost_focus();
    if face.keys && !field.inner.has_focus() {
        field.inner.request_focus();
    }
    if !had && face.keys {
        // It opens: the text of an older note goes on at its end.
        if let Some(mut edit) = egui::TextEdit::load_state(ui.ctx(), field.inner.id) {
            let end = egui::text::CCursor::new(note.text.chars().count());
            let end = egui::text::CCursorRange::one(end);
            edit.cursor.set_char_range(Some(end));
            edit.store(ui.ctx(), field.inner.id);
        }
    }
    let mut act = None;
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        let save = Button::new(words::SAVE, words::ENTER, Kind::Main);
        if save.add(ui, tokens).clicked() {
            act = Some(Act::Save(false));
        }
        let send = if chat { words::SEND } else { words::SEND_ALONE };
        let send = Button::new(send, words::SEND_KEY, Kind::Wrong);
        if send.add(ui, tokens).clicked() {
            act = Some(Act::Save(true));
        }
        let font = theme::regular(lines::SMALL);
        let grey = tokens.text_secondary;
        let cancels = lines::cut(ui.painter(), words::CANCELS, font, grey, 200.0);
        let size = vec2(cancels.size().x, send.size(ui.painter()).y);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let at = rect.left_center() - vec2(0.0, cancels.size().y / 2.0);
        ui.painter().galley(at, cancels, egui::Color32::PLACEHOLDER);
    });
    walk.typing = face.keys;
    if changed {
        walk.keep_note();
    }
    if face.keys {
        let (enter, ctrl, esc) = ui.input(|i| {
            (
                i.key_pressed(Key::Enter),
                i.modifiers.command,
                i.key_pressed(Key::Escape),
            )
        });
        if esc {
            act = Some(Act::Cancel);
        } else if enter {
            act = Some(Act::Save(ctrl));
        }
    }
    act
}
