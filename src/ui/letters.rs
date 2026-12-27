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
//! Its last doubling, from 8 MB to 17, costs about 30 MB in all, because the
//! driver keeps what it was given (measured on 2026-12-27). So the picture
//! starts again before that.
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
/// How full it may get here; egui's own rule is 0.8. The picture doubles at a
/// half, and the letters of one more window in a new size need about 0.14.
const FULL: f32 = 0.36;
/// How full it may get for `APART` seconds after a start. Letters so large
/// that one window passes `FULL` would start it again for every frame.
const FULL_SOON: f32 = 0.6;
const APART: f64 = 5.0;

/// For every window of `ctx`. They share the picture, and egui starts it
/// again when two windows name different sizes, so none may be left out.
pub fn keep_small(ctx: &Context) {
    ctx.add_plugin(Small {
        side: SIDE,
        drawing: 0,
        drawn: false,
        began: f64::NEG_INFINITY,
    });
}

struct Small {
    side: usize,
    /// How many windows are being drawn, one inside the other.
    drawing: usize,
    /// There is a picture since the first window.
    drawn: bool,
    /// When it last started again here, in egui's seconds.
    began: f64,
}

impl egui::Plugin for Small {
    fn debug_name(&self) -> &'static str {
        "small picture of letters"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let now = input.time.unwrap_or_else(|| ctx.input(|i| i.time));
        let full = match now - self.began < APART {
            true => FULL_SOON,
            false => FULL,
        };
        let between = self.drawing == 0 && self.drawn;
        if between && ctx.fonts(|fonts| fonts.font_atlas_fill_ratio()) > full {
            self.side = SIDE + OTHER_SIDE - self.side;
            self.began = now;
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
        draw_at(ctx, id, None, inside);
    }

    fn draw_at(ctx: &Context, id: ViewportId, time: Option<f64>, inside: &mut dyn FnMut(&mut Ui)) {
        // What a graphics card says.
        let mut input = RawInput {
            viewport_id: id,
            time,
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
    fn new_letters_now_and_then_never_bring_the_last_doubling() {
        let ctx = Context::default();
        keep_small(&ctx);
        let (mut highest, mut again, mut before) = (0, 0, SIDE);
        for step in 0..400 {
            let time = Some(f64::from(step));
            draw_at(&ctx, ViewportId::ROOT, time, &mut |ui| {
                letters(ui, 10.0 + step as f32 * 0.05);
            });
            let [wide, high] = size(&ctx);
            highest = highest.max(high);
            again += usize::from(wide != before);
            before = wide;
        }
        assert_eq!(highest, SIDE / 2);
        assert!(again > 1, "it started again {again} times");
    }

    #[test]
    fn large_letters_do_not_start_it_again_each_frame() {
        let ctx = Context::default();
        keep_small(&ctx);
        let (mut again, mut before) = (0, SIDE);
        for step in 0..240 {
            let time = Some(f64::from(step) / 60.0);
            draw_at(&ctx, ViewportId::ROOT, time, &mut |ui| letters(ui, 150.0));
            let full = ctx.fonts(|fonts| fonts.font_atlas_fill_ratio());
            assert!(full > FULL && full < FULL_SOON, "{full}: another size");
            let wide = size(&ctx)[0];
            again += usize::from(wide != before);
            before = wide;
        }
        assert_eq!(again, 1, "in four seconds");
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
