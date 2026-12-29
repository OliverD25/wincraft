//! The red strip of an old copy in mini mode: the column is too narrow for
//! the sentence, so it says "Old", and the sentence is its tooltip. A click
//! gives the full list back, where the strip has its button.

use egui::{Align2, Color32, CursorIcon, Rect, Sense, Ui};

use crate::core::old_copy;
use crate::core::theme;
use crate::ui::old_strip::RED;

use super::scale::Tips;

const HEIGHT: f32 = 20.0;
const WORD: &str = "Old";
const TEXT: f32 = 12.0;

/// The room it takes under the button to the full list.
pub fn mini_room() -> f32 {
    if old_copy::mine().is_some() {
        HEIGHT
    } else {
        0.0
    }
}

/// Draws it in `rect`. True when it was clicked.
pub fn mini(ui: &mut Ui, rect: Rect) -> bool {
    let Some(mine) = old_copy::mine() else {
        return false;
    };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, RED);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        WORD,
        theme::semibold(TEXT),
        Color32::WHITE,
    );
    ui.interact(rect, ui.id().with("cd-mini-old"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .tip(format!("{} Click for the full list.", mine.line()))
        .clicked()
}
