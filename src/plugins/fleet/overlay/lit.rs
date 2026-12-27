//! The letters of a text that match what is typed, in the accent colour, as
//! the palette shows them.

use std::ops::Range;

use deck_engine::fuzzy;
use egui::text::LayoutJob;
use egui::{Color32, FontId};

use crate::core::theme::Tokens;
use crate::ui::widgets::text;

/// The letters that stand out, by their places: the main run of the match,
/// else that of each typed word.
pub fn lit(words: &str, typed: &str) -> Vec<Range<usize>> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Vec::new();
    }
    if let Some(run) = fuzzy::main_run(typed, words) {
        return vec![run];
    }
    let each = typed.split_whitespace();
    each.filter_map(|word| fuzzy::main_run(word, words))
        .collect()
}

pub fn job(
    words: &str,
    lit: &[Range<usize>],
    font: FontId,
    colour: Color32,
    tokens: &Tokens,
) -> LayoutJob {
    if lit.is_empty() {
        return text::job(words, font, colour, None);
    }
    let mut job = LayoutJob::default();
    let mut buffer = [0u8; 4];
    for (at, letter) in words.chars().enumerate() {
        let is_lit = lit.iter().any(|run| run.contains(&at));
        let colour = if is_lit { tokens.accent } else { colour };
        let format = text::format(font.clone(), colour, None);
        job.append(letter.encode_utf8(&mut buffer), 0.0, format);
    }
    job
}
