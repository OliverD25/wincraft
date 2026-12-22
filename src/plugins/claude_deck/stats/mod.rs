//! ClaudeDeck's Stats tab and the token mark on each chat row. The numbers,
//! the words and the reader behind them are `deck_engine::view::stats`.
//!
//! - `view`: the numbers, names and words the tab shows.
//! - `draw`: drawing the tab.
//! - `bar`: the token mark on a chat row.

pub mod bar;
pub mod draw;

pub use deck_engine::view::stats::{split, RowShares, Spans, Stats as StatsUi};

/// What the tab shows, worked out without drawing.
pub mod view {
    pub use deck_engine::view::stats::bars::*;

    pub const EMPTY: &str = "No Claude Code chats in this time yet.";
}

/// Left picks Today, Right picks 7 days.
pub fn keys(ui: &egui::Ui, stats: &mut StatsUi) {
    ui.ctx().input(|i| {
        if i.key_pressed(egui::Key::ArrowLeft) {
            stats.span = Spans::Today;
        }
        if i.key_pressed(egui::Key::ArrowRight) {
            stats.span = Spans::Week;
        }
    });
}

#[cfg(test)]
mod tests;
