//! Keeps egui's picture of drawn letters small.
//!
//! egui draws every letter once into one picture, for each size and place
//! between two pixels, and never takes one out. The picture is as wide as the
//! graphics card allows, 16,384 pixels on most, doubles its height when it is
//! full, and starts again only when it is nearly square: at about 1 GB. An
//! app that runs for days only grows: 17 MB, then 34, then 67, and the
//! graphics driver keeps a copy (seen on 2026-12-26). In a picture of `SIDE`
//! egui starts again at 80 %, so it never takes more than 17 MB.

use egui::{Context, RawInput};

/// Room for about 10,000 letters at 175 %; a full window shows about 1,500
/// different ones. No picture of WinCraft itself is larger.
const SIDE: usize = 2048;

/// For every window of `ctx`. They share the picture, and egui starts it
/// again when two windows name different sizes, so none may be left out.
pub fn keep_small(ctx: &Context) {
    ctx.add_plugin(Small);
}

struct Small;

impl egui::Plugin for Small {
    fn debug_name(&self) -> &'static str {
        "small picture of letters"
    }

    fn input_hook(&mut self, _: &Context, input: &mut RawInput) {
        input.max_texture_side = Some(SIDE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &Context, size: f32) -> [usize; 2] {
        // What a graphics card says.
        let input = RawInput {
            max_texture_side: Some(32 * 1024),
            ..RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let letters: String = ('!'..='~').chain('\u{410}'..='\u{44f}').collect();
            let font = egui::FontId::proportional(size);
            ui.label(egui::RichText::new(letters).font(font));
        });
        // There is no graphics card in a test to give it to.
        output.textures_delta.clear();
        ctx.fonts(|fonts| fonts.font_image_size())
    }

    #[test]
    fn the_picture_of_letters_stays_small_whatever_is_drawn() {
        let ctx = Context::default();
        keep_small(&ctx);
        let mut again = 0;
        let mut before = 0;
        for step in 0..400 {
            let [wide, high] = frame(&ctx, 10.0 + step as f32 * 0.25);
            assert!(wide == SIDE && high <= SIDE, "{wide} x {high}");
            again += usize::from(high < before);
            before = high;
        }
        assert!(
            again > 0,
            "the picture never got full, so this shows nothing"
        );
    }
}
