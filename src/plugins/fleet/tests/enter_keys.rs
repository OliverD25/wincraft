//! Enter, Ctrl+Enter and Ctrl+Shift+Enter on a chat: in the list, in the
//! search box, on "Waits for you" and with the keyboard in the right part.

use std::sync::Arc;

use egui::{vec2, Event, Key, Modifiers};

use super::deck::Deck;
use super::pictures::{deck as walking, walked};
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::open_app::SHOWN;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{enter, Settings};

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};
const CTRL_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..CTRL
};
const ID: &str = "local_9f2c-41";
const WINDOW: isize = 1234;

fn scene(width: f32) -> Deck {
    let mut asks = chat(ID, Some(r"E:\a\Alpha"), 3);
    asks.mark = Mark::AsksYou;
    asks.window = Some(WINDOW.into());
    let other = chat("local_77aa-02", Some(r"E:\a\Alpha"), 2);
    let mut deck = Deck::new(vec![asks, other], Settings::default());
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 900.0));
    deck.state.selected = Some(Pick::Chat(ID.into()));
    deck.settle();
    deck.requests();
    SHOWN.take();
    deck
}

/// What happened since the last look: chats opened, chats shown in the app.
fn done(deck: &Deck) -> (usize, Vec<String>) {
    let requests = deck.requests();
    let opened = requests.iter().filter(|request| {
        let action = ArrangeAction::Activate(WINDOW);
        matches!(request, HostRequest::Arrange { action: asked, .. } if *asked == action)
    });
    (opened.count(), SHOWN.take())
}

const NOTHING: (usize, Vec<String>) = (0, Vec::new());

fn shown() -> (usize, Vec<String>) {
    (0, vec![ID.to_string()])
}

fn held_enter(modifiers: Modifiers) -> Event {
    Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn the_keys_held_with_enter_choose_one_of_three() {
    assert_eq!(enter::of(false, false), enter::Enter::Part);
    assert_eq!(enter::of(false, true), enter::Enter::Part);
    assert_eq!(enter::of(true, false), enter::Enter::Open);
    assert_eq!(enter::of(true, true), enter::Enter::InApp);
}

#[test]
fn each_key_does_its_own_thing_only() {
    for (held, focused, expected) in [
        (Modifiers::NONE, true, NOTHING),
        (Modifiers::SHIFT, true, NOTHING),
        (CTRL, false, (1, Vec::new())),
        (CTRL_SHIFT, false, shown()),
    ] {
        let mut deck = scene(1463.0);
        deck.key_with(Key::Enter, held);
        deck.settle();
        assert_eq!(deck.state.page.focused, focused, "{held:?}");
        assert_eq!(done(&deck), expected, "{held:?}");
    }
}

#[test]
fn the_enter_that_goes_to_the_right_part_presses_nothing_there() {
    let mut deck = scene(1463.0);
    // It never comes up, so egui sees that it repeats.
    for _ in 0..5 {
        deck.frame(vec![held_enter(Modifiers::NONE)]);
    }
    assert!(deck.state.page.focused);
    assert_eq!(done(&deck), NOTHING);
}

#[test]
fn the_keys_work_from_the_right_part() {
    let mut deck = scene(1463.0);
    deck.key(Key::Enter);
    deck.settle();
    done(&deck);
    deck.key_with(Key::Enter, CTRL);
    assert_eq!(done(&deck), (1, Vec::new()));
    deck.key_with(Key::Enter, CTRL_SHIFT);
    assert_eq!(done(&deck), shown());
    deck.key(Key::Enter);
    assert_eq!(done(&deck), (1, Vec::new()), "Open the chat is marked");
    assert!(deck.state.page.focused);
}

#[test]
fn a_text_field_in_the_right_part_keeps_them() {
    let mut deck = walking("parts", ThemeChoice::Dark, Some([1463.0, 1200.0]));
    deck.settle();
    walked(&mut deck, "note");
    assert!(deck.state.page.walk.typing());
    done(&deck);
    deck.key_with(Key::Enter, CTRL_SHIFT);
    assert_eq!(done(&deck), NOTHING);
}

#[test]
fn mini_mode_has_no_right_part_so_enter_opens() {
    let mut deck = scene(1463.0);
    deck.settings.mini = true;
    deck.settle();
    deck.key(Key::Enter);
    assert_eq!(done(&deck), (1, Vec::new()));
}

#[test]
fn a_hidden_right_part_shows_first() {
    let mut deck = scene(1463.0);
    deck.settings.right_part = false;
    deck.settle();
    deck.clicked.clear();
    deck.key(Key::Enter);
    assert_eq!(deck.clicked, [Click::RightPart]);
    deck.settings.right_part = true;
    deck.settle();
    assert!(deck.state.page.focused);
    assert_eq!(done(&deck), NOTHING);
}

#[test]
fn a_group_folds_on_enter_and_ctrl_enter_leaves_it() {
    let mut deck = scene(1463.0);
    let group = deck.lines().iter().find_map(|line| match line {
        Line::Group(group) => Some(group.key.clone()),
        _ => None,
    });
    let group = group.expect("a group");
    deck.state.selected = Some(Pick::Group(group.clone()));
    deck.settle();
    let folded = |deck: &Deck| {
        let lines = deck.lines();
        let found = lines
            .iter()
            .any(|line| matches!(line, Line::Group(g) if g.key == group && g.folded));
        found
    };
    deck.key_with(Key::Enter, CTRL);
    deck.settle();
    assert!(!folded(&deck));
    deck.key(Key::Enter);
    deck.settle();
    assert!(folded(&deck));
    assert!(!deck.state.page.focused);
}

#[test]
fn the_search_box_has_the_same_three_keys() {
    for (held, focused, expected) in [
        (Modifiers::NONE, true, NOTHING),
        (CTRL, false, (1, Vec::new())),
        (CTRL_SHIFT, false, shown()),
    ] {
        let mut deck = scene(1463.0);
        deck.key_with(Key::F, CTRL);
        deck.settle();
        deck.frame(vec![Event::Text(format!("Chat {ID}"))]);
        deck.settle();
        done(&deck);
        deck.key_with(Key::Enter, held);
        deck.settle();
        assert_eq!(deck.state.page.focused, focused, "{held:?}");
        assert_eq!(done(&deck), expected, "{held:?}");
        if focused {
            deck.key_with(Key::Enter, CTRL);
            deck.settle();
            assert_eq!(done(&deck), (1, Vec::new()), "once, not by the box too");
        }
    }
}

#[test]
fn waits_for_you_has_the_same_three_keys() {
    for (held, focused, expected) in [
        (Modifiers::NONE, true, NOTHING),
        (CTRL, false, (1, Vec::new())),
        (CTRL_SHIFT, false, shown()),
    ] {
        let mut deck = scene(1463.0);
        deck.state.news.tab = Tab::Waits;
        deck.settle();
        deck.state.selected = Some(Pick::Chat(ID.into()));
        deck.settle();
        done(&deck);
        deck.key_with(Key::Enter, held);
        deck.settle();
        assert_eq!(deck.state.page.focused, focused, "{held:?}");
        assert_eq!(done(&deck), expected, "{held:?}");
    }
}
