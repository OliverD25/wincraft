//! The line round Fleet's window while it stays on top (stage D14, part 6),
//! so a glance tells it from a window that another one can cover. Windows
//! draws the outer pixel (`reveal`, the window's border colour); the rest
//! is drawn here, over what is at the edge. The line that shows where the
//! keyboard is stands inside it.

use egui::{Color32, CornerRadius, Stroke, StrokeKind, Ui};

use crate::core::theme::Tokens;

use super::reveal::frame_colour;
use super::scale;

/// The corners Windows gives a window.
const CORNER: u8 = 8;
const LINE: f32 = 1.0;
/// A maximized window has no border from Windows.
const ALONE: f32 = 2.0;

/// The colour of the window's border, which Windows draws.
pub(super) fn border(tokens: &Tokens, pinned: bool, has_keyboard: bool) -> Color32 {
    if pinned {
        tokens.on_top()
    } else {
        frame_colour(tokens, has_keyboard)
    }
}

/// Draws the line over the edge of the whole window.
pub(super) fn line(ui: &Ui, tokens: &Tokens, pinned: bool, has_keyboard: bool, maximized: bool) {
    if !pinned {
        return;
    }
    let (width, corner) = if maximized {
        (ALONE, 0)
    } else {
        (LINE, CORNER)
    };
    let full = ui.ctx().content_rect();
    // Over both parts: each is drawn on a layer of its own (`scale`).
    let painter = scale::over(ui, "fleet-on-top").with_clip_rect(full);
    painter.rect_stroke(
        full,
        CornerRadius::same(corner),
        Stroke::new(width, tokens.on_top()),
        StrokeKind::Inside,
    );
    if has_keyboard {
        painter.rect_stroke(
            full.shrink(width),
            CornerRadius::same(corner.saturating_sub(width as u8)),
            Stroke::new(LINE, tokens.accent),
            StrokeKind::Inside,
        );
    }
}
