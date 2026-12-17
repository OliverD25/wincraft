//! The letter grid of "Put at letter" (QuickJump's card menu) and "Give a
//! Quick access letter" (ClaudeDeck's chat menu): all 26 letters in six
//! columns, each with what holds it now or "free", so the whole alphabet
//! fits without a long list. The own letter has the accent frame. A click
//! or a letter key picks; both plugins draw the same grid from here.

use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Align2, Key, Sense, Stroke, StrokeKind, TextFormat, Ui};

use crate::core::theme::{self, Tokens};

use super::{key_of_slot, Held, FREE, PLACES, SLOTS};

const COLUMNS: usize = 6;
const CELL_W: f32 = 74.0;
const CELL_H: f32 = 44.0;
const GAP: f32 = 4.0;
const PAD_X: f32 = 6.0;
const PAD_Y: f32 = 5.0;
/// What the grid says under the letters.
pub const FOOTER: &str =
    "Press a letter, or click. A taken letter: its window is unpinned (notice with Undo).";

/// One letter of the grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LetterCell {
    /// The letter's place, counted from 0 (A is 10).
    pub slot: usize,
    pub letter: char,
    /// What holds the letter now; None when it is free.
    pub holder: Option<String>,
    /// The letter of the card or chat the menu is for.
    pub own: bool,
}

impl LetterCell {
    /// The line under the letter: the holder's name, or "free".
    pub fn line(&self) -> &str {
        self.holder.as_deref().unwrap_or(FREE)
    }
}

/// The 26 cells, A to Z, from what each place holds; `own` is the place of
/// the card or chat the menu is for.
pub fn cells(held: &[Held], own: Option<usize>) -> Vec<LetterCell> {
    (SLOTS..PLACES)
        .map(|slot| LetterCell {
            slot,
            letter: key_of_slot(slot),
            holder: held
                .iter()
                .find(|held| held.slot == slot)
                .map(|held| held.name.clone()),
            own: own == Some(slot),
        })
        .collect()
}

/// The place of a plain letter key pressed in this pass (no Ctrl, Alt or
/// Shift), for the grid's "press a letter".
pub fn pressed_letter(ctx: &egui::Context) -> Option<usize> {
    ctx.input(|i| {
        if i.modifiers.any() {
            return None;
        }
        (SLOTS..PLACES).find(|&slot| {
            Key::from_name(&key_of_slot(slot).to_string()).is_some_and(|key| i.key_pressed(key))
        })
    })
}

/// Draws the grid under `title` and returns the place picked by a click
/// or a letter key; the own letter cannot be picked.
pub fn letter_grid(ui: &mut Ui, title: &str, cells: &[LetterCell]) -> Option<usize> {
    let tokens = Tokens::get(ui.ctx());
    let mut picked = None;
    ui.label(
        egui::RichText::new(title)
            .font(theme::semibold(12.0))
            .color(tokens.text_secondary),
    );
    let width = COLUMNS as f32 * CELL_W + (COLUMNS - 1) as f32 * GAP;
    let rows = cells.len().div_ceil(COLUMNS);
    let height = rows as f32 * CELL_H + rows.saturating_sub(1) as f32 * GAP;
    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    for (index, cell) in cells.iter().enumerate() {
        let column = (index % COLUMNS) as f32;
        let row = (index / COLUMNS) as f32;
        let rect = egui::Rect::from_min_size(
            pos2(
                area.left() + column * (CELL_W + GAP),
                area.top() + row * (CELL_H + GAP),
            ),
            vec2(CELL_W, CELL_H),
        );
        let response = ui.interact(
            rect,
            ui.id().with(("letter-cell", cell.slot)),
            Sense::click(),
        );
        let (fill, stroke) = if cell.own {
            (tokens.selection_bg, Stroke::new(1.0, tokens.accent))
        } else if response.hovered() {
            (tokens.hover_bg, Stroke::new(1.0, tokens.border))
        } else if cell.holder.is_some() {
            (tokens.hover_bg, Stroke::NONE)
        } else {
            (
                egui::Color32::TRANSPARENT,
                Stroke::new(1.0, theme::with_alpha(tokens.text_primary, 0.06)),
            )
        };
        let painter = ui.painter();
        painter.rect(rect, 5, fill, stroke, StrokeKind::Inside);
        let letter_colour = if cell.own {
            tokens.accent
        } else {
            tokens.text_primary
        };
        painter.text(
            pos2(rect.left() + PAD_X, rect.top() + PAD_Y),
            Align2::LEFT_TOP,
            cell.letter.to_string(),
            theme::semibold(14.0),
            letter_colour,
        );
        let line_colour = if cell.holder.is_some() {
            tokens.text_secondary
        } else {
            tokens.text_disabled
        };
        let mut job = LayoutJob::single_section(
            cell.line().to_string(),
            TextFormat::simple(theme::regular(12.0), line_colour),
        );
        job.wrap = TextWrapping::truncate_at_width(CELL_W - 2.0 * PAD_X);
        let galley = painter.layout_job(job);
        painter.galley(
            pos2(rect.left() + PAD_X, rect.bottom() - PAD_Y - galley.size().y),
            galley,
            line_colour,
        );
        if let Some(holder) = &cell.holder {
            response.clone().on_hover_text(holder);
        }
        if response.clicked() && !cell.own {
            picked = Some(cell.slot);
        }
    }
    if picked.is_none() {
        picked =
            pressed_letter(ui.ctx()).filter(|&slot| cells.iter().any(|c| c.slot == slot && !c.own));
    }
    ui.add(
        egui::Label::new(
            egui::RichText::new(FOOTER)
                .font(theme::regular(12.0))
                .color(tokens.text_secondary),
        )
        .wrap(),
    );
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_has_all_26_letters_with_their_holder_or_free_and_the_own_marked() {
        let held = vec![
            Held {
                slot: 0,
                name: "Notepad".to_string(),
                session: None,
                window: None,
            },
            Held {
                slot: 11,
                name: "GitHub".to_string(),
                session: None,
                window: None,
            },
            Held {
                slot: 29,
                name: "Terminal".to_string(),
                session: None,
                window: None,
            },
        ];
        let cells = cells(&held, Some(29));
        assert_eq!(cells.len(), 26);
        assert_eq!(cells[0].letter, 'A');
        assert_eq!(cells[0].line(), "free");
        assert_eq!(cells[1].line(), "GitHub", "B");
        assert!(cells[19].own && cells[19].letter == 'T');
        assert_eq!(cells.iter().filter(|cell| cell.own).count(), 1);
        assert!(
            cells.iter().all(|cell| cell.line() != "Notepad"),
            "numbers are not letters"
        );
    }

    #[test]
    fn the_drawn_grid_shows_every_letter_and_holder_with_no_text_on_text() {
        use super::super::painted;
        let held: Vec<Held> = [(11, "GitHub"), (12, "Mail"), (35, "Terminal")]
            .into_iter()
            .map(|(slot, name)| Held {
                slot,
                name: name.to_string(),
                ..Held::default()
            })
            .collect();
        let cells = cells(&held, Some(12));
        let size = vec2(
            COLUMNS as f32 * CELL_W + (COLUMNS - 1) as f32 * GAP + 16.0,
            420.0,
        );
        for texts in painted::texts(size, |ui| {
            letter_grid(ui, "Put at letter", &cells);
        }) {
            let words: Vec<&str> = texts.iter().map(|(text, _)| text.as_str()).collect();
            for letter in 'A'..='Z' {
                let letter = letter.to_string();
                assert!(
                    words.contains(&letter.as_str()),
                    "{letter} missing: {words:?}"
                );
            }
            for name in ["GitHub", "Mail", "Terminal", "Put at letter"] {
                assert!(words.contains(&name), "{name} missing: {words:?}");
            }
            assert_eq!(words.iter().filter(|text| **text == FREE).count(), 23);
            assert!(
                words.iter().all(|text| !text.contains('\u{2026}')),
                "cut: {words:?}"
            );
            assert_eq!(painted::overlaps(&texts), Vec::<(String, String)>::new());
            assert_eq!(painted::off_screen(&texts, size), Vec::<String>::new());
        }
    }
}
