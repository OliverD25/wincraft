//! The newest message on top, in a whole window: when rows move, when they
//! wait, and that the picked chat stays in view.

use std::time::Instant;

use egui::{vec2, Event, Key, Modifiers, PointerButton, Pos2};

use super::deck::Deck;
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::menu;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

/// `count` chats of no group, the first with the newest message.
fn deck(count: usize, height: f32) -> Deck {
    let chats: Vec<Chat> = (0..count)
        .map(|at| chat(&format!("c{at}"), None, 1))
        .collect();
    let mut deck = Deck::new(chats, Settings::default());
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(400.0, height));
    for at in 0..count {
        let ago = (at as u64 + 1) * MIN;
        deck.state
            .saved
            .messages
            .insert(format!("c{at}"), NOW - ago);
    }
    deck.settle();
    deck
}

fn order(deck: &Deck) -> Vec<String> {
    let lines = deck.lines();
    let one = |line: &Line| match line {
        Line::Chat(line) => Some(line.chat.id.to_string()),
        _ => None,
    };
    lines.iter().filter_map(one).collect()
}

/// A message now in this chat, as the next read brings it.
fn said(deck: &mut Deck, id: &str) {
    let newest = deck.state.saved.messages.values().max().copied();
    let at = newest.expect("a time") + 1;
    deck.state.saved.messages.insert(id.into(), at);
    deck.state.built = Some(Instant::now());
}

fn press(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_new_message_moves_its_chat_to_the_top() {
    let mut deck = deck(3, 800.0);
    assert_eq!(order(&deck), ["c0", "c1", "c2"]);
    said(&mut deck, "c2");
    deck.settle();
    assert_eq!(order(&deck), ["c2", "c0", "c1"]);
}

#[test]
fn no_row_moves_while_the_mouse_is_down_or_just_after_a_click() {
    let mut deck = deck(3, 800.0);
    let at = deck.settle().at("Chat c1");
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![press(at, true)]);
    said(&mut deck, "c2");
    deck.frame(Vec::new());
    assert_eq!(order(&deck), ["c0", "c1", "c2"], "pressed");
    deck.frame(vec![press(at, false)]);
    assert_eq!(
        order(&deck),
        ["c0", "c1", "c2"],
        "a double-click may follow"
    );
    assert!(deck.state.cache.late);
    for _ in 0..60 {
        deck.frame(Vec::new());
    }
    assert_eq!(order(&deck), ["c2", "c0", "c1"], "with no other change");
}

#[test]
fn no_row_moves_while_a_menu_is_open() {
    let mut deck = deck(3, 800.0);
    let at = deck.settle().at("Chat c1");
    deck.right_click(at);
    assert!(deck.settle().has(menu::HIDE));
    said(&mut deck, "c2");
    for _ in 0..60 {
        deck.frame(Vec::new());
    }
    assert_eq!(order(&deck), ["c0", "c1", "c2"]);
    deck.key(Key::Escape);
    for _ in 0..60 {
        deck.frame(Vec::new());
    }
    assert_eq!(order(&deck), ["c2", "c0", "c1"]);
}

#[test]
fn no_row_moves_while_the_user_types() {
    let mut deck = deck(3, 800.0);
    deck.state.in_front = true;
    deck.frame(vec![Event::Text("c".into())]);
    assert!(deck.state.find.open);
    deck.settle();
    said(&mut deck, "c2");
    deck.settle();
    assert_eq!(order(&deck), ["c0", "c1", "c2"], "the search");
    deck.state.find.close();
    deck.settle();
    assert_eq!(order(&deck), ["c2", "c0", "c1"]);
    deck.state.selected = Some(Pick::Chat("c0".into()));
    deck.key(Key::N);
    assert!(deck.state.noting.is_some());
    said(&mut deck, "c1");
    deck.settle();
    assert_eq!(order(&deck), ["c2", "c0", "c1"], "a note");
}

#[test]
fn a_move_by_the_user_shows_at_once_also_while_rows_wait() {
    let mut deck = deck(3, 800.0);
    deck.state.rows_rest = true;
    said(&mut deck, "c2");
    crate::plugins::fleet::edit::hide(&mut deck.state.saved, "c0", true);
    deck.build();
    assert_eq!(order(&deck), ["c1", "c2"]);
}

#[test]
fn the_picked_chat_stays_picked_and_in_view() {
    let mut deck = deck(40, 500.0);
    deck.state.selected = Some(Pick::Chat("c4".into()));
    deck.settle();
    for id in (20..40).map(|at| format!("c{at}")) {
        said(&mut deck, &id);
        deck.settle();
    }
    assert_eq!(order(&deck)[24], "c4");
    assert_eq!(deck.state.selected, Some(Pick::Chat("c4".into())));
    let painted = deck.settle();
    assert!(painted.has("Chat c4"), "{:?}", painted.texts);
    let y = painted.at("Chat c4").y;
    assert!(y > 0.0 && y < 500.0, "{y}");
}

#[test]
fn alt_and_an_arrow_leave_a_chat_and_all_chats_where_they_are() {
    let mut deck = deck(3, 800.0);
    let before = deck.state.saved.clone();
    let all = Pick::Group(crate::plugins::fleet::order::ALL_ID.into());
    for pick in [Pick::Chat("c1".into()), all] {
        deck.state.selected = Some(pick.clone());
        deck.key_with(Key::ArrowUp, Modifiers::ALT);
        deck.key_with(Key::ArrowDown, Modifiers::ALT);
        assert_eq!(deck.state.selected, Some(pick));
        assert_eq!(deck.state.saved, before);
    }
}

/// The list for a person to look at (`.screenshots/d15`): two groups the
/// user made, two favorites and all other chats.
#[test]
#[ignore]
fn newest_first_pictures() {
    use super::canvas::Canvas;
    use super::more_rows::{drawn, THREE};
    use super::pictures::paint;
    let list = |mode, one_line| {
        let mut deck = drawn(&THREE, one_line, 810.0);
        deck.screen = Screen::sized(mode, vec2(810.0, 1390.0));
        deck.screen.canvas = Some(Canvas::new(1.0));
        deck.settings.right_part = false;
        deck.settings.favorites = vec!["d003".into(), "d000".into()];
        let groups = &mut deck.state.saved.groups;
        groups.truncate(2);
        groups[0].name = "House".into();
        groups[0].icon = Some("\u{1f331}".into());
        groups[1].colour = Some(Colour::Blue);
        deck.settle();
        deck
    };
    let save = |name: &str, deck: Deck| {
        let file = format!(".screenshots/d15/{name}.png");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        paint(&root.join(file), 1.0, deck);
    };
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    save("list-dark", list(dark, false));
    save("list-light", list(light, false));
    save("one-line-light", list(light, true));
    let mut deck = list(dark, false);
    let painted = deck.settle();
    let id = order(&deck).pop().expect("a chat");
    let lines = deck.lines();
    let from = painted.at(&chat_line(&lines, &id).chat.title);
    let to = painted.at(&deck.state.saved.groups[1].name);
    deck.frame(vec![Event::PointerMoved(from)]);
    deck.frame(vec![press(from, true)]);
    deck.frame(vec![Event::PointerMoved(from - vec2(0.0, 20.0))]);
    deck.frame(vec![Event::PointerMoved(to + vec2(60.0, 10.0))]);
    save("drag-dark", deck);
}
