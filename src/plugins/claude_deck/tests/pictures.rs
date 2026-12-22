//! The scenes of the two parts as pictures, to look at next to the design
//! page. Run by hand: `cargo test two_parts_pictures -- --ignored`; they go
//! to `target/shots/two-parts`.

use std::path::Path;
use std::sync::Arc;

use super::deck::Deck;
use super::screen::Screen;
use crate::core::clock::now_ms;
use crate::core::config::ThemeChoice;
use crate::plugins::claude_deck::demo;
use crate::plugins::claude_deck::Settings;

fn deck(scene: &str, mode: ThemeChoice, size: Option<[f32; 2]>) -> Deck {
    let now = now_ms();
    let (state, engine, own) = demo::picture(scene, now);
    let mut deck = Deck::new(Vec::new(), Settings::default());
    deck.now = now;
    deck.state = state;
    deck.state.page.engine = Some(Arc::clone(&engine));
    deck.screen = Screen::sized(mode, size.unwrap_or(own).into());
    deck
}

#[test]
#[ignore]
fn two_parts_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let scenes = [
        ("parts", dark, None),
        ("parts", light, None),
        ("half", light, None),
        ("half", light, Some([800.0, 1460.0])),
        ("half", dark, Some([1000.0, 900.0])),
        ("parts", dark, Some([1900.0, 1000.0])),
        ("empty", dark, None),
        ("counting", light, None),
        ("nothing", dark, None),
    ];
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shots/two-parts");
    for (scene, mode, size) in scenes {
        let mut deck = deck(scene, mode, size);
        deck.screen.canvas = Some(Default::default());
        deck.settle();
        deck.settle();
        deck.screen.canvas.iter_mut().for_each(|c| c.on = true);
        deck.frame(Vec::new());
        let [width, height] = [deck.screen.size.x, deck.screen.size.y];
        let mode = if mode == dark { "dark" } else { "light" };
        let name = format!("{scene}-{width}x{height}-{mode}.png");
        let canvas = deck.screen.canvas.as_ref().expect("a canvas");
        canvas.save(&out.join(&name));
    }
}
