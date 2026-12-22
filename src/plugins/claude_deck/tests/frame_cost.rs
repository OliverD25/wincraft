//! How long one ClaudeDeck frame takes with a full list. Ignored: run by
//! hand with `cargo test --release frame_cost -- --ignored --nocapture`.

use super::deck::Deck;
use super::*;
use crate::plugins::claude_deck::Settings;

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
