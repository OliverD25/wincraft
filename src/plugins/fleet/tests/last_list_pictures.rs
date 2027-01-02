//! The last list as pictures: `cargo test last_list_pictures -- --ignored`,
//! in `target/shots/last-list`.

use super::deck::Deck;
use super::pictures::{as_mini, save};
use super::screen::Screen;
use super::*;
use crate::core::app::tests::as_app;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::{no_windows, Settings};

const SIZE: [f32; 2] = [810.0, 1390.0];

fn row(id: &str, folder: &str, title: &str, mark: Mark, minutes: u64) -> Chat {
    Chat {
        title: title.into(),
        mark,
        since: Some(NOW - minutes * MIN),
        text: Some("The last step is done, and the tests pass.".into()),
        window: Some(7.into()),
        ..chat(id, Some(folder), 1)
    }
}

fn sub(id: &str, title: &str, minutes: u64) -> Chat {
    let (shop, done) = (r"E:\code\garden-shop", Mark::DoneNotSeen);
    Chat {
        parent: Some("shop".into()),
        window: None,
        ..row(id, shop, title, done, minutes)
    }
}

/// Ten chats with a window, two sub-sessions, and some closed long ago.
fn chats() -> Vec<Chat> {
    let (shop, site) = (r"E:\code\garden-shop", r"E:\code\weather-site");
    let (tools, calm) = (r"E:\code\tools", Mark::Idle(Age::Fresh));
    let mut chats = vec![
        row("shop", shop, "Garden shop: plan of the spring", calm, 3),
        sub("photos", "Photos of the plants", 6),
        sub("prices", "Price list", 15),
        row("cart", shop, "Cart and checkout", Mark::DoneNotSeen, 9),
        row("mail", shop, "Letters to the growers", calm, 40),
        row("map", site, "Map of the rain", calm, 12),
        row("wind", site, "Wind forecast", calm, 55),
        row("icons", site, "New weather icons", Mark::DoneNotSeen, 70),
        row("backup", tools, "Nightly backup", calm, 20),
        row("rename", tools, "Rename the photo files", calm, 90),
        row("fonts", tools, "Fonts for the posters", calm, 130),
        row("notes", tools, "Notes of the week", calm, 200),
    ];
    for day in 3..12 {
        chats.push(Chat {
            window: None,
            ..row(&format!("day{day}"), tools, "Daily run", calm, day * 1440)
        });
    }
    chats
}

fn back(deck: &mut Deck, ids: &[&str], now: u64) {
    for chat in &mut deck.state.chats {
        chat.window = ids.contains(&chat.id.key()).then(|| 7.into());
    }
    deck.read_at(now);
}

fn scene(mode: ThemeChoice) -> Deck {
    let settings = Settings {
        only_open: true,
        right_part: false,
        ..Settings::default()
    };
    let mut deck = Deck::new(chats(), settings);
    deck.screen = Screen::sized(mode, SIZE.into());
    deck.read_at(NOW);
    back(&mut deck, &[], NOW + 10_000);
    back(&mut deck, &[], NOW + 13_000);
    deck
}

#[test]
#[ignore]
fn last_list_pictures() {
    as_app(&crate::FLEET, paint_all);
}

fn paint_all() {
    for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
        save("last-list", "closed", mode, scene(mode));
        let mut two = scene(mode);
        back(&mut two, &["cart", "map"], NOW + 20_000);
        save("last-list", "two-back", mode, two);
    }
    let mut mini = scene(ThemeChoice::Dark);
    as_mini(&mut mini);
    mini.screen.size.y += no_windows::mini_room(mini.state.cache.says);
    save("last-list", "mini", ThemeChoice::Dark, mini);
}
