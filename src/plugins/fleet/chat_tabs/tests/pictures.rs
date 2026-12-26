//! The tabs as pictures, to look at next to `design/fleet/chat-tabs`. Run by
//! hand: `cargo test chat_tab_pictures -- --ignored`; they go to
//! `target/chat-tabs`.

use std::path::Path;

use egui::Key;

use super::super::face;
use super::*;
use crate::plugins::fleet::tests::canvas::Canvas;
use crate::plugins::fleet::tests::pictures::deck;

/// The demo's chats with `kept` tabs and a preview.
fn drawn(mode: ThemeChoice, size: [f32; 2], kept: usize) -> Deck {
    let mut deck = deck("parts", mode, Some(size));
    let canvas = &mut deck.screen.canvas;
    canvas.get_or_insert_with(|| Canvas::new(1.0));
    deck.settle();
    let mut chats: Vec<String> = deck
        .state
        .chats
        .iter()
        .map(|chat| chat.id.to_string())
        .collect();
    let seen = |id: &String| !id.ends_with(":geo");
    if kept < 6 {
        // The preview is the chat with a reply that was not seen.
        let at = chats.iter().position(|id| !seen(id)).expect("the chat");
        chats.swap(at, kept);
    }
    for id in chats.iter().take(kept) {
        pick(&mut deck, id);
        super::super::stay_picked(&mut deck.state);
        deck.settle();
    }
    pick(&mut deck, &chats[kept]);
    pick(&mut deck, &chats[0]);
    deck
}

fn save(name: &str, mut deck: Deck) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("target/chat-tabs/{name}.png"));
    deck.screen.canvas.iter_mut().for_each(|c| c.on = true);
    deck.frame(Vec::new());
    deck.screen.canvas.as_ref().expect("a canvas").save(&file);
}

#[test]
#[ignore]
fn chat_tab_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let size = [1463.0, 900.0];
    for (mode, word) in [(dark, "dark"), (light, "light")] {
        save(&format!("row-{word}"), drawn(mode, size, 3));

        let mut deck = drawn(mode, size, 3);
        let tab = Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: CTRL,
        };
        deck.frame(vec![Event::ModifiersChanged(CTRL), tab]);
        for _ in 0..3 {
            deck.frame(Vec::new());
        }
        save(&format!("ctrl-tab-{word}"), deck);

        let mut deck = drawn(mode, size, 3);
        let name = face::all(&deck.state)[1].name.clone();
        let at = on_tab(&deck.settle(), &name);
        deck.right_click(at);
        deck.settle();
        save(&format!("menu-{word}"), deck);
    }
    save("twelve-dark", drawn(dark, size, 11));
    save("narrow-light", drawn(light, [800.0, 900.0], 5));
    let mut deck = drawn(dark, size, 4);
    deck.settings.page_text = 150;
    deck.settle();
    save("text-150-dark", deck);
}
