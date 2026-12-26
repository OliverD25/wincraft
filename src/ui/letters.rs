//! Keeps egui's picture of drawn letters small.
//!
//! egui draws every letter once into one picture, for each size and place
//! between two pixels, and never takes one out. The picture is as wide as the
//! graphics card allows, 16,384 pixels on most, doubles its height when it is
//! full, and starts again only when it is nearly square: at about 1 GB. An
//! app that runs for days only grows: 17 MB, then 34, then 67, and the
//! graphics driver keeps copies (seen on 2026-12-26). A picture of `SIDE`
//! never takes more than 17 MB.
//!
//! egui may start the picture again while one window is drawn inside another,
//! as a menu is. The outer window has its letters laid out by then, and would
//! show others in their place. So it starts again here, a little earlier and
//! only between two windows.

use egui::{Context, FullOutput, RawInput};

/// Room for about 10,000 letters at 175 %; a full window shows about 1,500
/// different ones. No picture of WinCraft itself is larger.
const SIDE: usize = 2048;
/// egui starts the picture again when its side changes. Nobody sees this.
const OTHER_SIDE: usize = SIDE - 16;
/// How full it may get here; egui's own rule is 0.8.
const FULL: f32 = 0.6;

/// For every window of `ctx`. They share the picture, and egui starts it
/// again when two windows name different sizes, so none may be left out.
pub fn keep_small(ctx: &Context) {
    ctx.add_plugin(Small {
        side: SIDE,
        drawing: 0,
        drawn: false,
    });
}

struct Small {
    side: usize,
    /// How many windows are being drawn, one inside the other.
    drawing: usize,
    /// There is a picture since the first window.
    drawn: bool,
}

impl egui::Plugin for Small {
    fn debug_name(&self) -> &'static str {
        "small picture of letters"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let between = self.drawing == 0;
        if between && self.drawn && ctx.fonts(|fonts| fonts.font_atlas_fill_ratio()) > FULL {
            self.side = SIDE + OTHER_SIDE - self.side;
            log::info!("the picture of letters is full and starts again");
        }
        self.drawing += 1;
        input.max_texture_side = Some(self.side);
    }

    fn output_hook(&mut self, _: &Context, _: &mut FullOutput) {
        self.drawing = self.drawing.saturating_sub(1);
        self.drawn = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Ui, ViewportId};

    fn draw(ctx: &Context, id: ViewportId, inside: &mut dyn FnMut(&mut Ui)) {
        // What a graphics card says.
        let mut input = RawInput {
            viewport_id: id,
            max_texture_side: Some(32 * 1024),
            ..RawInput::default()
        };
        input.viewports.entry(id).or_default();
        let mut output = ctx.run_ui(input, |ui| inside(ui));
        // There is no graphics card in a test to give it to.
        output.textures_delta.clear();
    }

    fn letters(ui: &mut Ui, size: f32) {
        let letters: String = ('!'..='~').chain('\u{410}'..='\u{44f}').collect();
        let font = egui::FontId::proportional(size);
        ui.label(egui::RichText::new(letters).font(font));
    }

    fn size(ctx: &Context) -> [usize; 2] {
        ctx.fonts(|fonts| fonts.font_image_size())
    }

    #[test]
    fn the_picture_of_letters_stays_small_whatever_is_drawn() {
        let ctx = Context::default();
        keep_small(&ctx);
        let mut again = 0;
        let mut before = 0;
        for step in 0..400 {
            draw(&ctx, ViewportId::ROOT, &mut |ui| {
                letters(ui, 10.0 + step as f32 * 0.25);
            });
            let [wide, high] = size(&ctx);
            assert!(wide <= SIDE && high <= SIDE, "{wide} x {high}");
            again += usize::from(high < before);
            before = high;
        }
        assert!(
            again > 0,
            "the picture never got full, so this shows nothing"
        );
    }

    #[test]
    fn it_never_starts_again_while_a_window_is_drawn_around_another() {
        let ctx = Context::default();
        keep_small(&ctx);
        let mut again = 0;
        for step in 0..400 {
            draw(&ctx, ViewportId::ROOT, &mut |ui| {
                letters(ui, 10.0 + step as f32 * 0.25);
                let outer = size(ui.ctx());
                let ctx = ui.ctx().clone();
                draw(&ctx, ViewportId::from_hash_of("menu"), &mut |ui| {
                    letters(ui, 10.1 + step as f32 * 0.25);
                });
                let inner = size(&ctx);
                assert!(inner[0] == outer[0] && inner[1] >= outer[1]);
            });
            again += usize::from(size(&ctx)[0] != SIDE);
        }
        assert!(
            again > 0,
            "the picture never got full, so this shows nothing"
        );
    }
}
