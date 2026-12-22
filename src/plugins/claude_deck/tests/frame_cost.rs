//! How long one ClaudeDeck frame takes with a full list. Ignored: run by
//! hand with `cargo test --release frame_cost -- --ignored --nocapture`.

use super::deck::Deck;
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::claude_deck::{demo, Settings};

/// The same list of 130 chats alone and beside the page of a picked chat.
#[test]
#[ignore]
fn frame_cost_in_two_parts() {
    let now = crate::core::clock::now_ms();
    for right_part in [false, true] {
        let (state, engine, _) = demo::picture("parts", now);
        let mut deck = Deck::new(Vec::new(), Settings::default());
        deck.now = now;
        deck.state = state;
        let some = deck.state.chats.clone();
        for copy in 1..11 {
            let more = some.iter().cloned().map(|mut chat| {
                chat.id = format!("{}{copy}", chat.id.key()).into();
                chat
            });
            deck.state.chats.extend(more);
        }
        deck.state.page.engine = Some(engine);
        deck.settings.right_part = right_part;
        deck.screen = Screen::sized(ThemeChoice::Dark, egui::vec2(1463.0, 1598.0));
        deck.settle();
        let n = 300;
        let began = std::time::Instant::now();
        for _ in 0..n {
            deck.frame(Vec::new());
        }
        let ms = began.elapsed().as_secs_f64() * 1000.0 / f64::from(n);
        let chats = deck.state.chats.len();
        println!("FRAME COST: {ms:.3} ms, {chats} chats, right part: {right_part}");
    }
}

#[test]
#[ignore]
fn frame_cost() {
    let folders = [r"E:\a\Alpha", r"E:\b\Beta", r"E:\c\Gamma", r"E:\d\Delta"];
    let chats: Vec<Chat> = (0..40)
        .map(|i| {
            let mut c = chat(&format!("c{i}"), Some(folders[i % 4]), i as u64 + 1);
            c.mark = if i % 3 == 0 {
                Mark::Working
            } else {
                Mark::DoneNotSeen
            };
            c.window = Some((1000 + i as isize).into());
            c.text = Some(format!("Reading the files of part {i}, then the tests"));
            c.branch = Some("main".into());
            c
        })
        .collect();
    let mut deck = Deck::new(chats, Settings::default());
    deck.settle();
    let n = 300;
    let began = std::time::Instant::now();
    for _ in 0..n {
        deck.frame(Vec::new());
    }
    let ms = began.elapsed().as_secs_f64() * 1000.0 / f64::from(n);
    println!("FRAME COST: {ms:.3} ms per frame");
}
