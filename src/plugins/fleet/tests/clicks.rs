//! What a click on a chat does: the same on every tab, at every width and
//! in mini mode, by the setting "Open a chat with". A click always picks
//! the chat. The server is a fake; nothing reaches ssh.

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{vec2, Event, Key, Modifiers, PointerButton, Pos2};

use super::deck::{sample, Deck};
use super::draw_keys::mark_at;
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::servers::{self, terminal, Runner};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{parts, Settings};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// The Chats tab, this wide.
    Chats(f32),
    Waits(f32),
    Search(f32),
    Mini,
    /// A server's chat on the Chats tab, and on Waits for you.
    Server(f32),
    ServerWaits(f32),
}

const PLACES: [Place; 11] = [
    Place::Chats(400.0),
    Place::Chats(1463.0),
    Place::Waits(400.0),
    Place::Waits(1463.0),
    Place::Search(400.0),
    Place::Search(1463.0),
    Place::Mini,
    Place::Server(400.0),
    Place::Server(1463.0),
    Place::ServerWaits(400.0),
    Place::ServerWaits(1463.0),
];

#[derive(Clone, Copy, Debug)]
enum Press {
    One,
    Ctrl,
    Double,
    Triple,
}

struct Fake;

impl Runner for Fake {
    fn run(&self, _host: &str, _script: &str) -> Result<String, String> {
        Ok(
            "NOW 8640000\nCPU 34\nMEM 1000 390\nPROC /home/rde/projects/shop\n\
             CHAT -home-rde-projects-shop a.jsonl 8639940 100\n\
             eyJwYXJlbnRVdWlkIjpudWxsLCJpc1NpZGVjaGFpbiI6ZmFsc2UsInR5cGUiOiJ1c2VyIiwibWVz\n\
             c2FnZSI6eyJyb2xlIjoidXNlciIsImNvbnRlbnQiOiJEZXBsb3kgdGhlIHNob3AifSwiY3dkIjoi\n\
             L2hvbWUvcmRlL3Byb2plY3RzL3Nob3AiLCJ1dWlkIjoidSJ9CnsicGFyZW50VXVpZCI6InUiLCJp\n\
             c1NpZGVjaGFpbiI6ZmFsc2UsIm1lc3NhZ2UiOnsicm9sZSI6ImFzc2lzdGFudCIsImNvbnRlbnQi\n\
             Olt7InR5cGUiOiJ0b29sX3VzZSIsImlkIjoidCIsIm5hbWUiOiJBc2tVc2VyUXVlc3Rpb24iLCJp\n\
             bnB1dCI6eyJxdWVzdGlvbnMiOlt7InF1ZXN0aW9uIjoiS2VlcCB0aGUgb2xkIHRva2VuPyJ9XX19\n\
             XX0sImN3ZCI6Ii9ob21lL3JkZS9wcm9qZWN0cy9zaG9wIiwidHlwZSI6ImFzc2lzdGFudCIsInV1\n\
             aWQiOiJhIn0K\nEND\nDONE\n"
                .to_string(),
        )
    }
}

impl Place {
    fn deck(self, settings: Settings) -> (Deck, Pos2) {
        let mut chats = sample();
        let mut settings = settings;
        settings.mini = self == Place::Mini;
        let (width, words) = match self {
            Place::Chats(width) | Place::Search(width) => (width, "Chat b1"),
            Place::Waits(width) => {
                chats[4].mark = Mark::AsksYou;
                (width, "Chat b1")
            }
            Place::Server(width) | Place::ServerWaits(width) => (width, "shop"),
            Place::Mini => (200.0, ""),
        };
        let mut deck = Deck::new(chats, settings);
        deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
        deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 900.0));
        match self {
            Place::Waits(_) => deck.state.news.tab = Tab::Waits,
            Place::Search(_) => deck.state.find.start("b1", false),
            Place::Server(_) | Place::ServerWaits(_) => {
                with_server(&mut deck);
                if matches!(self, Place::ServerWaits(_)) {
                    deck.state.news.tab = Tab::Waits;
                }
            }
            _ => {}
        }
        let painted = deck.settle();
        if self == Place::Mini {
            let at = mark_at(&deck, "b1");
            return (deck, at);
        }
        let row = painted
            .rects
            .iter()
            .find(|(text, rect)| text == words && rect.left() < 360.0);
        let (_, rect) = row.unwrap_or_else(|| panic!("{self:?}: {:?}", painted.texts));
        (deck, rect.center())
    }
}

fn with_server(deck: &mut Deck) {
    deck.state.servers = servers::Deck::with_runner(Arc::new(Fake));
    let names = ["rdeclicks".to_string()];
    deck.state.servers.tick(&names, Arc::new(|| {}));
    let start = Instant::now();
    while deck.state.servers.views()[0].1.checked.is_none() {
        assert!(start.elapsed() < Duration::from_secs(5), "the fake answers");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Presses the mouse and counts how often the chat was opened.
fn opens(deck: &mut Deck, at: Pos2, press: Press) -> usize {
    let (clicks, modifiers) = match press {
        Press::One => (1, Modifiers::NONE),
        Press::Ctrl => (1, Modifiers::COMMAND),
        Press::Double => (2, Modifiers::NONE),
        Press::Triple => (3, Modifiers::NONE),
    };
    deck.requests();
    terminal::OPENED.with(|opened| opened.set(0));
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::ModifiersChanged(modifiers)]);
    for _ in 0..clicks {
        for pressed in [true, false] {
            deck.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            }]);
        }
    }
    deck.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    windows_opened(deck) + terminal::OPENED.with(|opened| opened.get())
}

fn windows_opened(deck: &Deck) -> usize {
    let forward = ArrangeAction::Activate(1234);
    let requests = deck.requests();
    let opened = requests.iter().filter(
        |request| matches!(request, HostRequest::Arrange { action, .. } if *action == forward),
    );
    opened.count()
}

fn check(double_click: bool, expected: [(Press, usize); 4]) {
    for place in PLACES {
        for (press, times) in expected {
            let settings = Settings {
                double_click,
                ..Settings::default()
            };
            let (mut deck, at) = place.deck(settings);
            assert_eq!(opens(&mut deck, at, press), times, "{place:?} {press:?}");
            let picked = matches!(&deck.state.selected, Some(Pick::Chat(_)));
            assert!(picked, "{place:?} {press:?} picks the chat");
        }
    }
}

#[test]
fn one_click_opens_a_chat_everywhere_and_a_double_click_opens_it_once() {
    let expected = [
        (Press::One, 1),
        (Press::Ctrl, 0),
        (Press::Double, 1),
        (Press::Triple, 1),
    ];
    check(false, expected);
}

#[test]
fn with_the_setting_on_double_click_one_click_only_picks_everywhere() {
    let expected = [
        (Press::One, 0),
        (Press::Ctrl, 0),
        (Press::Double, 1),
        (Press::Triple, 1),
    ];
    check(true, expected);
}

#[test]
fn the_page_shows_the_clicked_chat_and_ctrl_enter_opens_the_picked_one() {
    for press in [Press::One, Press::Ctrl] {
        let (mut deck, at) = Place::Chats(1000.0).deck(Settings::default());
        opens(&mut deck, at, press);
        deck.settle();
        assert_eq!(deck.state.page.chat.as_deref(), Some("b1"), "{press:?}");
        deck.requests();
        deck.key_with(Key::Enter, egui::Modifiers::COMMAND);
        assert_eq!(windows_opened(&deck), 1);
    }
}

#[test]
fn the_setting_is_read_and_one_click_is_the_default() {
    let read = |value: serde_json::Value| Settings::read(&value).double_click;
    assert!(!read(serde_json::json!({})));
    assert!(!read(serde_json::json!({ "open_with": parts::ONE_CLICK })));
    assert!(read(
        serde_json::json!({ "open_with": parts::DOUBLE_CLICK })
    ));
}
