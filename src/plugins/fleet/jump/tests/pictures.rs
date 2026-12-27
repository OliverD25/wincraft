//! The quick jump as pictures. Run by hand:
//! `cargo test jump_pictures -- --ignored`; they go to `target/shots/jump`.

use super::*;
use crate::plugins::fleet::tests::canvas::Canvas;
use crate::plugins::fleet::tests::pictures::save;

fn id_of(deck: &Deck, title: &str) -> String {
    let chat = deck.state.chats.iter().find(|chat| chat.title == title);
    chat.expect(title).id.to_string()
}

/// The demo's chats, one of them hidden, two on a server and one archived,
/// after four of them were shown.
pub fn drawn(mode: ThemeChoice, size: [f32; 2]) -> Deck {
    let mut deck = scene("parts", mode, Some(size));
    let canvas = &mut deck.screen.canvas;
    canvas.get_or_insert_with(|| Canvas::new(1.0));
    let hidden = id_of(&deck, "Speed up the thumbnail step");
    deck.state.saved.hidden.insert(hidden);
    let now = deck.now;
    let far = |hours: u64, title: &str, folder: &str| Chat {
        id: format!("homelab/{hours}").into(),
        title: title.to_string(),
        folder: Some(format!("/home/me/{folder}")),
        since: Some(now - hours * 3_600_000),
        ..sample().remove(0)
    };
    let chats = vec![
        far(5, "Back up the photos every night", "backups"),
        far(30, "Watch the disk space", "backups"),
    ];
    deck.state.servers = servers::Deck::answered("homelab", chats);
    let record = ChatRecord {
        id: "attic".into(),
        title: "Compare two photo viewers".to_string(),
        folder: Some("C:\\code\\photo-map".to_string()),
        parent: Some("gone".into()),
        archived: true,
        last_activity: Some(now - 9 * 86_400_000),
        ..ChatRecord::default()
    };
    deck.state.family.attic = Arc::new([("attic".to_string(), record)].into());
    deck.settle();
    for title in [
        "Plan the spring release",
        "Tag photos by place",
        "Fix the flaky forecast cache test",
        "Add Stripe checkout to the cart",
    ] {
        let id = id_of(&deck, title);
        show(&mut deck, &id);
        if title.starts_with("Plan") || title.starts_with("Tag") {
            chat_tabs::stay_picked(&mut deck.state);
            deck.settle();
        }
    }
    deck
}

#[test]
#[ignore]
fn jump_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let tall = [1463.0, 1598.0];
    for (name, mode, size, text) in [
        ("nothing-typed", dark, tall, ""),
        ("typed", dark, tall, "photo"),
        ("typed", light, tall, "photo"),
        ("narrow", dark, [800.0, 700.0], ""),
    ] {
        let mut deck = drawn(mode, size);
        jump(&mut deck);
        if !text.is_empty() {
            write(&mut deck, text);
        }
        save("jump", name, mode, deck);
    }
}
