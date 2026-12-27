//! The list of keys as pictures. Run by hand:
//! `cargo test keys_pictures -- --ignored`; they go to `target/shots/jump`.

use super::*;
use crate::plugins::fleet::tests::canvas::Canvas;
use crate::plugins::fleet::tests::pictures::save;

#[test]
#[ignore]
fn keys_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let tall = [1463.0, 1598.0];
    for (name, mode, size) in [
        ("keys-list", dark, tall),
        ("keys-task", light, tall),
        ("keys-narrow", dark, [800.0, 700.0]),
        ("keys-unfolded", dark, tall),
    ] {
        let mut deck = scene("parts", mode, Some(size));
        let canvas = &mut deck.screen.canvas;
        canvas.get_or_insert_with(|| Canvas::new(1.0));
        deck.state.hotkeys = [
            ("Open the list", "Win+Alt+X"),
            ("Token mark on or off", "Win+Alt+Shift+T"),
            ("Answer on the card", "Win+Alt+J"),
        ]
        .map(|(does, keys)| (does.to_string(), keys.to_string()))
        .into();
        if name == "keys-task" {
            walked(&mut deck, "task");
        }
        deck.settle();
        deck.key(Key::F1);
        if name == "keys-unfolded" {
            deck.key(Key::ArrowDown);
            deck.key(Key::ArrowDown);
            deck.key(Key::ArrowDown);
            deck.key(Key::Enter);
        }
        save("jump", name, mode, deck);
    }
}
