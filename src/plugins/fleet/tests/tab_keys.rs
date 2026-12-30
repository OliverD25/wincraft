//! The keys of the two rows of tabs: Alt for the tabs at the top, Ctrl for
//! the pages of the right part, and the digits that show while one is held.

use std::time::Duration;

use egui::{Event, Key, Modifiers, PointerButton};

use super::deck::Deck;
use super::pictures::{deck, save, walked};
use super::screen::Painted;
use super::servers_tab::with_server;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::motion::Animate;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::{on, Page};
use crate::plugins::fleet::tab_keys::Row;
use crate::plugins::fleet::window::Pick;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};
const ALT: Modifiers = Modifiers::ALT;

fn scene(width: f32) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([width, 1200.0]));
    deck.settle();
    deck
}

fn key_of(held: Modifiers) -> Key {
    if held.shift {
        Key::ShiftLeft
    } else if held.alt {
        Key::AltLeft
    } else {
        Key::ControlLeft
    }
}

fn event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    }
}

/// The key goes down as Windows tells it: first what is held, then the key.
fn down(held: Modifiers) -> Vec<Event> {
    vec![
        Event::ModifiersChanged(held),
        event(key_of(held), true, held),
    ]
}

fn up(held: Modifiers) -> Vec<Event> {
    vec![
        Event::ModifiersChanged(Modifiers::NONE),
        event(key_of(held), false, Modifiers::NONE),
    ]
}

/// Holds the key for `frames` tenths of a second.
fn hold(deck: &mut Deck, held: Modifiers, frames: usize) -> Painted {
    let mut last = deck.frame(down(held));
    for _ in 1..frames {
        last = deck.frame(Vec::new());
    }
    last
}

fn shows(deck: &Deck) -> [bool; 2] {
    [Row::Top, Row::Page].map(|row| deck.state.tab_keys.on(row))
}

#[test]
fn alt_and_page_keys_go_round_the_tabs_at_the_top() {
    let mut deck = scene(1300.0);
    let go = |deck: &mut Deck, key| {
        deck.key_with(key, ALT);
        deck.state.news.tab
    };
    let all = [Tab::Inbox, Tab::Tasks, Tab::Stats, Tab::Chats];
    for tab in all {
        assert_eq!(go(&mut deck, Key::PageDown), tab);
    }
    for tab in [Tab::Stats, Tab::Tasks] {
        assert_eq!(go(&mut deck, Key::PageUp), tab);
    }
    assert_eq!(on(&deck.state), Page::Stats, "the right part stays");
}

#[test]
fn alt_and_a_digit_open_the_tab_at_that_place() {
    let mut deck = scene(1300.0);
    let digits = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];
    // 4 is kept for the tab Projects, so Stats has the digit it had.
    let five = [Tab::Chats, Tab::Inbox, Tab::Tasks, Tab::Tasks, Tab::Stats];
    for (key, tab) in digits.into_iter().zip(five) {
        deck.key_with(key, ALT);
        assert_eq!(deck.state.news.tab, tab);
    }
    deck.key_with(Key::Num6, ALT);
    assert_eq!(deck.state.news.tab, Tab::Stats, "there is no sixth tab");

    let mut deck = with_server("home1");
    deck.settle();
    deck.key_with(Key::Num5, ALT);
    assert_eq!(deck.state.news.tab, Tab::Servers);
    deck.key_with(Key::Num6, ALT);
    assert_eq!(deck.state.news.tab, Tab::Stats);
}

#[test]
fn ctrl_and_page_keys_go_round_the_pages_and_leave_the_keyboard() {
    let mut deck = scene(1300.0);
    let round = [Page::Tasks, Page::Sessions, Page::Roadmap, Page::Stats];
    for focused in [false, true] {
        deck.state.page.focused = focused;
        for page in round {
            deck.key_with(Key::PageDown, CTRL);
            assert_eq!((on(&deck.state), deck.state.page.focused), (page, focused));
        }
        for page in round.into_iter().rev().skip(1) {
            deck.key_with(Key::PageUp, CTRL);
            assert_eq!((on(&deck.state), deck.state.page.focused), (page, focused));
        }
        deck.key_with(Key::PageUp, CTRL);
        assert_eq!(on(&deck.state), Page::Stats);
    }
    assert_eq!(deck.state.news.tab, Tab::Chats, "the tabs at the top stay");
}

#[test]
fn a_page_the_chat_does_not_have_is_skipped() {
    let mut deck = scene(1300.0);
    let home = "C:\\code\\weather-api";
    deck.state.page.roadmap.set(home, None);
    deck.settle();
    let mut seen = Vec::new();
    for _ in 0..3 {
        deck.key_with(Key::PageDown, CTRL);
        seen.push(on(&deck.state));
    }
    assert_eq!(seen, [Page::Tasks, Page::Sessions, Page::Stats]);
}

#[test]
fn a_right_part_that_does_not_show_is_shown_first() {
    let mut deck = scene(1300.0);
    deck.settings.right_part = false;
    deck.settle();
    deck.key_with(Key::PageDown, CTRL);
    assert_eq!(deck.clicked, [Click::RightPart]);
    deck.settle();
    assert_eq!(deck.clicked.len(), 1, "asked for once");
    deck.settings.right_part = true;
    deck.settle();
    assert_eq!(on(&deck.state), Page::Stats, "the page it was on");
    deck.key_with(Key::PageDown, CTRL);
    assert_eq!(on(&deck.state), Page::Tasks);
    assert_eq!(deck.clicked.len(), 1);
}

#[test]
fn page_keys_alone_scroll_and_with_ctrl_or_alt_they_do_not() {
    for number in [Key::Num2, Key::Num3, Key::Num4] {
        let mut deck = scene(1300.0);
        deck.screen.size.y = 240.0;
        deck.key_with(number, CTRL);
        let before = deck.settle().rects;
        let shown = on(&deck.state);
        for held in [ALT, CTRL] {
            deck.key_with(Key::PageDown, held);
            deck.key_with(Key::PageUp, held);
            deck.state.page.focused = true;
            assert_eq!(deck.settle().rects, before, "{shown:?}");
        }
        deck.key(Key::PageDown);
        assert_eq!(on(&deck.state), shown);
        assert_ne!(deck.settle().rects, before, "{shown:?} scrolls");
    }
}

#[test]
fn a_digit_with_alt_is_not_written_into_the_search_box() {
    let mut deck = scene(1300.0);
    deck.key_with(Key::F, CTRL);
    deck.settle();
    deck.frame(vec![Event::Text("map".to_string())]);
    // The digit comes as text too, as Windows sends it.
    deck.frame(vec![
        Event::ModifiersChanged(ALT),
        event(Key::Num1, true, ALT),
        Event::Text("1".to_string()),
    ]);
    deck.frame(up(ALT));
    assert_eq!(deck.state.find.needle(), "map");
    deck.frame(vec![Event::Text("1".to_string())]);
    deck.settle();
    assert_eq!(deck.state.find.needle(), "map1", "typed without Alt it is");
}

#[test]
fn a_note_a_rename_and_mini_mode_keep_their_keys() {
    let mut deck = scene(1300.0);
    walked(&mut deck, "note");
    let before = (deck.state.news.tab, on(&deck.state));
    for (key, held) in [
        (Key::Num2, ALT),
        (Key::PageDown, ALT),
        (Key::PageDown, CTRL),
    ] {
        deck.key_with(key, held);
        assert_eq!((deck.state.news.tab, on(&deck.state)), before);
    }
    hold(&mut deck, ALT, 9);
    assert_eq!(shows(&deck), [false, false]);

    let mut deck = scene(1300.0);
    deck.settings.mini = true;
    deck.settle();
    deck.key_with(Key::Num2, ALT);
    deck.key_with(Key::PageDown, CTRL);
    assert_eq!(deck.state.news.tab, Tab::Chats);
    assert_eq!(on(&deck.state), Page::Stats);
    assert!(deck.clicked.is_empty());
}

#[test]
fn the_digits_show_while_the_key_is_held_alone_and_nothing_moves() {
    for (held, row, wanted) in [
        // 4 is kept for the tab Projects.
        (ALT, [true, false], ["1", "2", "3", "5"]),
        (CTRL, [false, true], ["1", "2", "3", "4"]),
    ] {
        let mut deck = scene(1300.0);
        let before = deck.settle();
        hold(&mut deck, held, 4);
        assert_eq!(shows(&deck), [false, false], "not at once");
        let painted = hold(&mut deck, held, 5);
        assert_eq!(shows(&deck), row);
        assert_eq!(painted.texts.len(), before.texts.len() + 4);
        let mut rest = painted.rects.clone();
        rest.retain(|one| !before.rects.contains(one));
        let mut digits: Vec<&str> = rest.iter().map(|(text, _)| text.as_str()).collect();
        digits.sort_unstable();
        assert_eq!(digits, wanted, "only digits");
        assert!(painted.smallest >= 12.0);
        let painted = deck.frame(up(held));
        assert_eq!(shows(&deck), [false, false]);
        assert_eq!(painted.rects, before.rects);
    }
}

#[test]
fn another_key_the_mouse_and_a_lost_keyboard_end_the_digits() {
    let click = Event::PointerButton {
        pos: egui::pos2(5.0, 1190.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: ALT,
    };
    for other in [event(Key::F9, true, ALT), click] {
        let mut deck = scene(1300.0);
        hold(&mut deck, ALT, 8);
        assert!(shows(&deck)[0]);
        deck.frame(vec![other]);
        assert_eq!(shows(&deck), [false, false]);
        for _ in 0..8 {
            deck.frame(Vec::new());
        }
        assert_eq!(shows(&deck), [false, false], "until it is pressed again");
        deck.frame(up(ALT));
        hold(&mut deck, ALT, 8);
        assert!(shows(&deck)[0]);
        deck.frame(vec![Event::WindowFocused(false)]);
        assert_eq!(shows(&deck), [false, false]);
    }
}

#[test]
fn only_a_held_key_asks_for_another_frame() {
    // When the next frame is asked for, with Alt and without it.
    let asks = |held: Modifiers| -> Vec<Duration> {
        let mut deck = scene(1300.0);
        deck.settings.animate = Animate::Never;
        deck.settle();
        let first = hold(&mut deck, held, 1).next;
        let rest = (0..12).map(|_| deck.frame(Vec::new()).next);
        std::iter::once(first).chain(rest).collect()
    };
    let (with, without) = (asks(ALT), asks(Modifiers::SHIFT));
    let soon = Duration::from_millis(500);
    assert!(with[1..5].iter().all(|next| *next <= soon), "{with:?}");
    assert_eq!(with[7..], without[7..], "the digits are there");
}

#[test]
fn the_tooltips_name_the_keys() {
    let mut deck = scene(1300.0);
    let painted = deck.settle();
    let at = painted.at("Inbox");
    assert!(deck.rest(at, 12).has("Inbox (Alt+2)"));
}

#[test]
fn a_project_of_the_claude_app_has_no_pages_to_turn() {
    let mut deck = scene(1300.0);
    deck.state.projects.found = Some(std::sync::Arc::new(crate::plugins::fleet::demo::spaces(
        deck.now,
    )));
    deck.settings.projects = true;
    deck.state.selected = Some(Pick::Space("garden".into()));
    deck.settle();
    for right_part in [true, false] {
        deck.settings.right_part = right_part;
        deck.settle();
        deck.key_with(Key::PageDown, CTRL);
        assert_eq!(deck.state.page.page, Page::Stats);
        assert!(deck.clicked.is_empty());
    }
}

/// The digits on both rows, to look at: `target/shots/tab-keys`.
#[test]
#[ignore]
fn tab_keys_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    for (name, mode, held, size) in [
        ("alt", dark, ALT, [1463.0, 420.0]),
        ("ctrl", light, CTRL, [1463.0, 420.0]),
        ("ctrl-narrow", dark, CTRL, [800.0, 420.0]),
        ("alt-narrow", light, ALT, [360.0, 420.0]),
    ] {
        let mut deck = deck("parts", mode, Some(size));
        deck.screen.canvas = Some(super::canvas::Canvas::new(1.0));
        deck.settle();
        hold(&mut deck, held, 8);
        save("tab-keys", name, mode, deck);
    }
}
