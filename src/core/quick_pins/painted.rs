//! For tests: draws a Quick access screen with no window and reads back
//! every text it painted and where, to find text that is cut short with
//! "…", lies on other text, or runs off the screen.

use egui::{pos2, Rect, Shape, Ui, Vec2};

use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::theme;

/// One painted text and its box on the screen.
pub type Text = (String, Rect);

fn collect(shape: &Shape, out: &mut Vec<Text>) {
    match shape {
        Shape::Vec(inner) => inner.iter().for_each(|shape| collect(shape, out)),
        Shape::Text(text) => out.push((
            text.galley.text().to_string(),
            text.galley.rect.translate(text.pos.to_vec2()),
        )),
        _ => {}
    }
}

/// The texts of the last of three frames of `draw` on a screen of `size`,
/// in every theme, light and dark; the layout settles in the first two.
pub fn texts(size: Vec2, mut draw: impl FnMut(&mut Ui)) -> Vec<Vec<Text>> {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    let mut all = Vec::new();
    for name in ThemeName::ALL {
        for mode in [ThemeChoice::Light, ThemeChoice::Dark] {
            theme::apply(&ctx, name, mode);
            let mut texts = Vec::new();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| draw(ui));
                output.textures_delta.clear();
                texts.clear();
                for clipped in &output.shapes {
                    collect(&clipped.shape, &mut texts);
                }
            }
            all.push(texts);
        }
    }
    all
}

/// Every pair of texts whose boxes cross by more than a pixel each way.
pub fn overlaps(texts: &[Text]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (index, (one, a)) in texts.iter().enumerate() {
        for (other, b) in &texts[index + 1..] {
            let cross = a.intersect(*b);
            if cross.width() > 1.0 && cross.height() > 1.0 {
                found.push((one.clone(), other.clone()));
            }
        }
    }
    found
}

/// Texts that are not wholly on a screen of `size`.
pub fn off_screen(texts: &[Text], size: Vec2) -> Vec<String> {
    let screen = Rect::from_min_size(pos2(0.0, 0.0), size).expand(0.5);
    texts
        .iter()
        .filter(|(_, rect)| !screen.contains_rect(*rect))
        .map(|(text, _)| text.clone())
        .collect()
}
