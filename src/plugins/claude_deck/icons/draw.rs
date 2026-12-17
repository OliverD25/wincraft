//! Painting the emoji: on a chat row after the status mark, in a group's
//! header where the colour dot would be, in mini mode beside the mark and
//! in the mini hover panel before the name. Sizes are the design page's:
//! an 18 px place for a 15 px emoji on a row, 13 px in a group header.

use egui::{pos2, vec2, Painter, Pos2, Rect};

use crate::core::emoji_bitmap;
use crate::core::theme::{self, Tokens};

use super::{Slot, FADED};

/// The emoji's place on a chat row and in mini mode.
pub const EM: f32 = 18.0;
/// The space after it, the row's gap between parts.
pub const GAP: f32 = 5.0;
/// The emoji's place in a group header.
pub const GROUP_EM: f32 = 15.0;

/// Paints `emoji` in the middle of `rect`, faded when it is inherited.
pub fn paint(painter: &Painter, rect: Rect, emoji: &str, faded: bool, tokens: &Tokens) {
    let opacity = if faded { FADED } else { 1.0 };
    let fallback = (theme::regular(rect.height() * 0.8), tokens.text_primary);
    emoji_bitmap::paint(painter, rect, emoji, opacity, fallback);
}

/// The width a row's emoji takes, its gap included: none while no chat
/// in the list has one.
pub fn row_width(slot: &Slot) -> f32 {
    if slot.has_place() {
        EM + GAP
    } else {
        0.0
    }
}

/// Paints a row's emoji at `left`, centred on the height `middle` (the
/// status mark's middle), and returns the width it takes.
pub fn row(painter: &Painter, left: f32, middle: f32, slot: &Slot, tokens: &Tokens) -> f32 {
    if let Some(emoji) = slot.emoji() {
        let rect = Rect::from_min_size(pos2(left, middle - EM / 2.0), vec2(EM, EM));
        paint(painter, rect, emoji, slot.faded(), tokens);
    }
    row_width(slot)
}

/// Paints a group's emoji at `left`, centred on `middle`; returns its width.
pub fn group(painter: &Painter, left: f32, middle: f32, emoji: &str, tokens: &Tokens) -> f32 {
    let rect = Rect::from_min_size(
        pos2(left, middle - GROUP_EM / 2.0),
        vec2(GROUP_EM, GROUP_EM),
    );
    paint(painter, rect, emoji, false, tokens);
    GROUP_EM
}

/// Paints an emoji whose place has its top-left corner at `at`, in mini
/// mode and the hover panel.
pub fn at(painter: &Painter, at: Pos2, slot: &Slot, tokens: &Tokens) {
    if let Some(emoji) = slot.emoji() {
        paint(
            painter,
            Rect::from_min_size(at, vec2(EM, EM)),
            emoji,
            slot.faded(),
            tokens,
        );
    }
}
