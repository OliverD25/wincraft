//! Pictures of the headless screen. The painting is in the crate
//! `test-canvas`, so that it is optimised in a debug build too.

use std::path::Path;

use egui::Color32;

use crate::core::layered::Image;

pub use test_canvas::Canvas;

/// Saves a card's picture on a plain background.
pub fn save_card(path: &Path, image: &Image, behind: Color32) {
    test_canvas::save_card(path, image.width as usize, &image.pixels, behind);
}
