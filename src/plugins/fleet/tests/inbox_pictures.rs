//! The Inbox as pictures, to look at next to section 39 of the design page:
//! `cargo test inbox_pictures -- --ignored`, in `target/shots/inbox`.

use egui::{vec2, Key};

use super::canvas::Canvas;
use super::deck::Deck;
use super::pictures::{as_mini, save};
use super::screen::Screen;
use super::*;
use crate::core::app::tests::as_app;
use crate::core::claude_hold::Request;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::answer::held::{held, Board, Handle};
use crate::plugins::fleet::inbox::Part;
use crate::plugins::fleet::news::collect::{Item, News};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{demo, servers, Settings};

const MAIN: &str = "Photo tagger: roadmap and stage 1";

fn named(id: &str, title: &str, mark: Mark, ago: u64, text: &str) -> Chat {
    Chat {
        title: title.into(),
        mark,
        since: Some(NOW - ago),
        text: Some(text.into()),
        window: Some(7.into()),
        ..chat(id, Some(r"E:\code\garden-shop"), 1)
    }
}

fn chats() -> Vec<Chat> {
    let (asks, done) = (Mark::AsksYou, Mark::DoneNotSeen);
    let calm = Mark::Idle(Age::Fresh);
    vec![
        named(
            "tags",
            "Garden shop: import the plant photos",
            Mark::NeedsApproval,
            4 * MIN,
            "Bash: python tools/import.py --folder plants",
        ),
        Chat {
            parent: Some("photo".into()),
            ..named(
                "lab",
                "Lab",
                asks,
                12 * MIN,
                "Which model should I test first?",
            )
        },
        named("photo", MAIN, Mark::Working, MIN, "Reading the roadmap"),
        named(
            "cart",
            "Cart and checkout",
            done,
            2 * MIN,
            "The cart page is ready.",
        ),
        named(
            "menu",
            "Summer menu",
            done,
            9 * MIN,
            "The PDF has 12 pages.",
        ),
        Chat {
            parent: Some("photo".into()),
            ..named(
                "set",
                "Test set of 400 photos",
                done,
                31 * MIN,
                "It is ready.",
            )
        },
        named(
            "mail",
            "Letters to the growers",
            calm,
            60 * MIN,
            "Sent to 14.",
        ),
        named(
            "price",
            "Price list of the autumn",
            calm,
            3 * 60 * MIN,
            "Done.",
        ),
    ]
}

fn news() -> News {
    let item = |chat: &str, ago: u64, text: &str, unseen: bool| Item {
        key: format!("{chat}@{ago}"),
        chat: chat.into(),
        title: chat.into(),
        project: Some("garden-shop".into()),
        server: None,
        folder: None,
        window: None,
        at: NOW - ago,
        text: text.into(),
        unseen,
        mark: None,
        status: Mark::DoneNotSeen,
    };
    News {
        recent: vec![
            item(
                "cart",
                2 * MIN,
                "The cart page is ready. It takes the discount codes now, and the \
                 total is right with two of them. All 48 tests pass.\n\nNext I would \
                 look at the delivery times. Shall I go on with that?",
                true,
            ),
            item(
                "cart",
                40 * MIN,
                "The discount codes are in the list.",
                true,
            ),
            item("cart", 90 * MIN, "I read the old cart first.", false),
            item(
                "menu",
                9 * MIN,
                "The summer menu is a PDF of 12 pages.",
                true,
            ),
            item(
                "set",
                31 * MIN,
                "The test set of 400 photos is ready.",
                true,
            ),
            item("mail", 60 * MIN, "The letters went to 14 growers.", false),
            item(
                "price",
                180 * MIN,
                "The new prices are in the table.",
                false,
            ),
        ],
        ..News::default()
    }
}

fn scene(mode: ThemeChoice, size: [f32; 2]) -> Deck {
    let settings = Settings {
        right_part: false,
        ..Settings::default()
    };
    let mut deck = Deck::new(chats(), settings);
    deck.screen = Screen::sized(mode, size.into());
    deck.screen.canvas = Some(Canvas::new(1.0));
    deck.state.news.take(news());
    deck.state.news.tab = Tab::Inbox;
    deck.settle();
    deck
}

fn unfolded(deck: &mut Deck) {
    let turned = &mut deck.state.saved.inbox_turned;
    turned.insert(Part::Older.key().to_string());
    deck.settle();
    deck.state.selected = Some(Pick::Chat("cart".into()));
    deck.settle();
    for key in [Key::Space, Key::ArrowDown, Key::Space] {
        deck.key(key);
    }
    deck.settle();
}

/// A question held for the first chat that asks one.
fn with_question(deck: &mut Deck) {
    let request = Request {
        id: "picture".into(),
        session: "cli-lab".into(),
        tool_name: "AskUserQuestion".into(),
        tool_input: serde_json::json!({"questions": [{
            "question": "Which model should I test first?",
            "options": [
                {"label": "The small one", "description": "Fast, and it is on this PC"},
                {"label": "The large one", "description": "Slower, with better tags"}
            ]
        }]}),
        ..Request::default()
    };
    let chat = ("Lab".to_string(), Some("lab".to_string()));
    let now = crate::core::clock::now_ms();
    let mut board = Board::new(crate::core::test_folder::make("wincraft-inbox-picture"));
    board.add(held(&request, chat, now, 120, true).expect("held"));
    deck.state.answers = Handle::new(board);
    deck.settle();
}

#[test]
#[ignore]
fn inbox_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let tall = [810.0, 900.0];
    for mode in [dark, light] {
        save("inbox", "tab", mode, scene(mode, tall));
        let mut deck = scene(mode, tall);
        unfolded(&mut deck);
        save("inbox", "read", mode, deck);
        let mut deck = scene(mode, tall);
        with_question(&mut deck);
        save("inbox", "question", mode, deck);
    }
    save("inbox", "narrow", light, scene(light, [330.0, 900.0]));
    let mut deck = scene(dark, tall);
    as_mini(&mut deck);
    deck.screen.size += vec2(0.0, 60.0);
    save("inbox", "mini", dark, deck);
}

/// The Inbox with the right part open. In a window of 810 px the names, the
/// number of new replies and the time have the least room.
#[test]
#[ignore]
fn inbox_beside_pictures() {
    let beside = |mode, size: [f32; 2]| {
        let mut deck = scene(mode, size);
        deck.settings.right_part = true;
        deck.settings.list_width = 439;
        deck.settings.projects = true;
        let (_, engine, _) = demo::picture("parts", NOW);
        deck.state.page.engine = Some(engine);
        deck.state.servers = servers::Deck::answered("home1", Vec::new());
        deck.settle();
        deck
    };
    let pick = |deck: &mut Deck, id: &str| {
        deck.state.selected = Some(Pick::Chat(id.into()));
        deck.settle();
    };
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let slim = [810.0, 1390.0];
    as_app(&crate::FLEET, || {
        let mut deck = beside(dark, slim);
        pick(&mut deck, "lab");
        save("inbox", "beside-question", dark, deck);
        let mut deck = beside(light, slim);
        unfolded(&mut deck);
        save("inbox", "beside-reply", light, deck);
        let mut deck = beside(light, [1463.0, 900.0]);
        pick(&mut deck, "photo");
        deck.state.news.tab = Tab::Chats;
        for key in [Key::ArrowRight, Key::ArrowDown] {
            deck.key(key);
        }
        save("inbox", "window-sub", light, deck);
        let mut deck = beside(dark, [1463.0, 900.0]);
        pick(&mut deck, "set");
        deck.key(Key::ArrowRight);
        deck.key(Key::ArrowRight);
        save("inbox", "sub", dark, deck);
    });
}
