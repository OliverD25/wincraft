//! The list as pictures, on an empty monitor. Run by hand:
//! `cargo test switch_pictures -- --ignored`; they go to
//! `target/shots/switch`.

use super::*;
use crate::core::canvas::Area;
use crate::plugins::fleet::tests::canvas::save_card;

#[test]
#[ignore = "writes pictures"]
fn switch_pictures() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shots/switch");
    let rows = demo_rows();
    for (name, (wide, high), scale, dark) in [
        ("1463-dark", (1463, 1598), 1.0, true),
        ("1463-light", (1463, 1598), 1.0, false),
        ("2560-dark", (2560, 1440), 1.0, true),
    ] {
        let tokens = Tokens::of(ThemeName::Classic, dark);
        let count = fits(high, scale, ROWS.min(rows.len()));
        let mut painter = Painter::new(count, (wide, scale), tokens, "Alt", "Fleet");
        let walk = Walk::new(rows.len(), true, count, NOW);
        painter.draw(&rows, &walk, NOW);
        emoji::make_now(std::mem::take(&mut painter.missing));
        let list = painter.draw(&rows, &walk, NOW);
        let mut screen = Canvas::new(wide, high);
        let all = Area::new(0.0, 0.0, wide as f32, high as f32);
        screen.fill(all, 0.0, tokens.window_bg);
        let at = ((wide - list.width) / 2, (high - list.height) / 2);
        let width = list.width as usize;
        let pixels = list.into_image().pixels;
        let bytes = pixels.iter().flat_map(|pixel| {
            let [b, g, r, a] = pixel.to_le_bytes();
            [r, g, b, a]
        });
        screen.bitmap(&bytes.collect::<Vec<u8>>(), width, at, 1.0);
        let path = folder.join(format!("switch-{name}.png"));
        save_card(&path, &screen.into_image(), tokens.window_bg);
    }
}

/// How long the drawing takes and what it holds, on this PC. Nothing shows.
#[test]
#[ignore = "a measurement"]
fn switch_cost() {
    let rows = demo_rows();
    let tokens = Tokens::of(ThemeName::Classic, true);
    let ms = |since: std::time::Instant| since.elapsed().as_secs_f64() * 1000.0;
    for _ in 0..5 {
        let first = std::time::Instant::now();
        let mut painter = Painter::new(12, (1463, 1.75), tokens, "Alt", "Fleet");
        let panel = ms(first);
        let mut walk = Walk::new(rows.len(), true, 12, NOW);
        let canvas = painter.draw(&rows, &walk, NOW);
        let first = ms(first);
        let icons = std::time::Instant::now();
        emoji::make_now(std::mem::take(&mut painter.missing));
        let icons = ms(icons);
        walk.step(Step::Next);
        let tap = std::time::Instant::now();
        painter.draw(&rows, &walk, NOW);
        let bytes = canvas.width * canvas.height * 4;
        println!(
            "first {first:.1} ms (panel {panel:.1}), icons {icons:.1} ms, a tap {:.1} ms, one picture {bytes} bytes",
            ms(tap)
        );
    }
}
