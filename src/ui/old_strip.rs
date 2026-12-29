//! The red strip at the top of a window of an old copy: "This is an old
//! Fleet: 0.24.2. You used 0.25.0 before." with a button that puts the
//! newest one in place. It stays as long as the copy is old, and cannot be
//! closed: a balloon that went by was missed (the user, 2026-12-29: "some
//! red strip at the app top"). `core::old_copy` says which copy is old.

use std::sync::Arc;
use std::time::Duration;

use egui::{pos2, vec2, Color32, CursorIcon, Galley, Painter, Rect, Sense, StrokeKind, Ui};

use crate::core::old_copy::{self, Mine};
use crate::core::other_install;
use crate::core::theme;
use crate::ui::widgets::text;

pub const HEIGHT: f32 = 34.0;
/// The same red in every theme: white on it has a contrast of 5.6.
pub const RED: Color32 = Color32::from_rgb(0xc4, 0x2b, 0x1c);
const PAD: f32 = 12.0;
const GAP: f32 = 12.0;
const SIZE: f32 = 13.0;
const BUTTON_H: f32 = 24.0;
const BUTTON_PAD: f32 = 10.0;
const BUSY: &str = "Downloading\u{2026}";
/// The strip looks this often whether a download ended.
const LOOK_EVERY: Duration = Duration::from_millis(500);

/// How high the strip is now: 0 for a copy that is not old.
pub fn height() -> f32 {
    if old_copy::mine().is_some() {
        HEIGHT
    } else {
        0.0
    }
}

fn lay(painter: &Painter, words: &str, strong: bool, colour: Color32) -> Arc<Galley> {
    let font = if strong {
        theme::semibold(SIZE)
    } else {
        theme::regular(SIZE)
    };
    painter.layout_job(text::job(words, font, colour, None))
}

/// The first of `words` that is no wider than `room`, else the last.
fn fitting(painter: &Painter, words: &[&str], colour: Color32, room: f32) -> Arc<Galley> {
    let mut laid = lay(painter, words[0], true, colour);
    for shorter in &words[1..] {
        if laid.size().x <= room {
            break;
        }
        laid = lay(painter, shorter, true, colour);
    }
    laid
}

/// Draws the strip in `rect` for an old copy, and says whether its button
/// was clicked. A narrow window gets shorter words.
pub fn show(ui: &mut Ui, rect: Rect) -> bool {
    let Some(mine) = old_copy::mine() else {
        return false;
    };
    let busy = other_install::is_installing();
    if busy {
        ui.ctx().request_repaint_after(LOOK_EVERY);
    }
    draw(ui, rect, &mine, busy)
}

fn draw(ui: &mut Ui, rect: Rect, mine: &Mine, busy: bool) -> bool {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, RED);
    let inner = rect.shrink2(vec2(PAD, 0.0));
    let (line, short) = (mine.line(), mine.short());

    let button_words: &[&str] = match (busy, mine.installed_is_newer) {
        (true, _) => &[BUSY],
        (false, true) => &[old_copy::OPEN_INSTALLED, "Open"],
        (false, false) => &[old_copy::INSTALL_NEWEST, "Install"],
    };
    let whole = lay(&painter, &short, true, Color32::WHITE).size().x;
    let label = fitting(
        &painter,
        button_words,
        RED,
        inner.width() - whole - GAP - 2.0 * BUTTON_PAD,
    );
    let size = vec2(label.size().x + 2.0 * BUTTON_PAD, BUTTON_H);
    let middle = rect.center().y;
    let button = Rect::from_min_size(pos2(inner.right() - size.x, middle - BUTTON_H / 2.0), size);
    let words = fitting(
        &painter,
        &[&line, &mine.title(), &short],
        Color32::WHITE,
        button.left() - GAP - inner.left(),
    );
    painter.galley(
        pos2(inner.left(), middle - words.size().y / 2.0),
        words,
        Color32::PLACEHOLDER,
    );

    let sense = if busy { Sense::hover() } else { Sense::click() };
    let mut response = ui.interact(button, ui.id().with("old-copy-button"), sense);
    if !busy {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    painter.rect_filled(button, 4.0, Color32::WHITE);
    if response.hovered() || response.has_focus() {
        painter.rect_stroke(
            button.expand(2.0),
            5.0,
            egui::Stroke::new(1.0, Color32::WHITE),
            StrokeKind::Middle,
        );
    }
    painter.galley(
        button.center() - label.size() / 2.0,
        label,
        Color32::PLACEHOLDER,
    );
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::old_copy::tests::as_old;

    #[test]
    fn white_on_the_red_is_easy_to_read() {
        let part = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        let light = 0.2126 * part(RED.r()) + 0.7152 * part(RED.g()) + 0.0722 * part(RED.b());
        assert!(1.05 / (light + 0.05) >= 4.5);
    }

    #[test]
    fn it_takes_room_only_in_an_old_copy() {
        assert_eq!(height(), 0.0);
        as_old(false, || assert_eq!(height(), HEIGHT));
    }
}
