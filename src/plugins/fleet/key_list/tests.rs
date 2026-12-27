//! The list of keys: the table against the keys the source handles
//! (`source`), and the box in the whole window. The pictures are at the end.

mod pictures;
mod source;

use std::sync::Arc;

use deck_engine::engine::Engine;
use egui::{vec2, Event, Modifiers, Rect};

use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::overlay::Which;
use crate::plugins::fleet::tests::deck::{sample, Deck};
use crate::plugins::fleet::tests::pictures::{deck as scene, walked};
use crate::plugins::fleet::tests::screen::{Painted, Screen};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{jump, quick, Settings};

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

fn deck(width: f32, height: f32) -> Deck {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, height));
    deck.state.hotkeys = [("Open the list".to_string(), "Ctrl+Alt+Q".to_string())].into();
    deck.settle();
    deck
}

fn open(deck: &Deck) -> bool {
    deck.state.over.which() == Some(Which::Keys)
}

/// The groups in the box, as they are drawn.
fn groups(painted: &Painted) -> Vec<(&'static str, Rect)> {
    let title = |text: &str| {
        let mut all = Place::ALL.into_iter().map(Place::title);
        all.find(|title| *title == text)
    };
    let rects = painted.rects.iter();
    rects
        .filter_map(|(text, rect)| title(text).map(|title| (title, *rect)))
        .collect()
}

fn first(painted: &Painted) -> &'static str {
    groups(painted).first().expect("a group").0
}

#[test]
fn f1_opens_it_with_the_keys_of_the_place_first() {
    let mut deck = deck(1463.0, 1598.0);
    deck.state.selected = Some(Pick::Chat("a1".to_string()));
    deck.settle();
    let tabs = [
        (Tab::Chats, Place::List),
        (Tab::Waits, Place::List),
        (Tab::Tasks, Place::TasksTab),
        (Tab::News, Place::NewsTab),
        (Tab::Stats, Place::StatsTab),
    ];
    for (tab, place) in tabs {
        deck.state.news.tab = tab;
        let painted = deck.key(Key::F1);
        assert!(open(&deck), "{tab:?}");
        assert_eq!(first(&painted), place.title());
        assert!(painted.has(draw::HERE) && painted.has(KEYS));
        deck.key(Key::Escape);
        assert!(!open(&deck));
        assert_eq!(deck.state.news.tab, tab);
    }
    deck.state.news.tab = Tab::Chats;
    deck.state.page.focused = true;
    let painted = deck.key(Key::F1);
    assert_eq!(first(&painted), Place::StatsPage.title());
    deck.key(Key::F1);
    assert!(!open(&deck), "F1 closes it too");
    assert!(deck.state.page.focused, "the keyboard is back");
    assert!(deck.asked.iter().all(|asked| !asked.give_back));
}

#[test]
fn an_open_task_shows_its_keys_first() {
    for (what, place) in [("list", Place::TasksPage), ("task", Place::Task)] {
        let mut deck = scene("parts", ThemeChoice::Dark, Some([1463.0, 1598.0]));
        walked(&mut deck, what);
        let painted = deck.key(Key::F1);
        assert_eq!(first(&painted), place.title());
    }
}

#[test]
fn it_opens_while_a_field_has_the_keyboard_and_leaves_it() {
    let mut deck = deck(1463.0, 1598.0);
    deck.key_with(Key::F, CTRL);
    deck.settle();
    deck.frame(vec![Event::Text("Chat".into())]);
    let painted = deck.key(Key::F1);
    assert_eq!(first(&painted), Place::Search.title());
    deck.frame(vec![Event::Text("fold".into())]);
    deck.key(Key::Escape);
    deck.frame(vec![Event::Text(" a".into())]);
    assert_eq!(deck.state.find.text, "Chat a");
    // A note that is being written goes on.
    let mut deck = scene("parts", ThemeChoice::Dark, Some([1463.0, 1598.0]));
    walked(&mut deck, "note");
    let before = deck.settle().texts;
    deck.key(Key::F1);
    assert!(open(&deck));
    deck.frame(vec![Event::Text("fold".into())]);
    deck.key(Key::Enter);
    deck.key(Key::Escape);
    assert_eq!(deck.settle().texts, before);
}

#[test]
fn typing_leaves_the_lines_that_have_the_words() {
    let mut deck = deck(1463.0, 1598.0);
    deck.key(Key::F1);
    let painted = deck.frame(vec![Event::Text("ctrl tab last".into())]);
    assert!(painted.has("Open the tab closed last again"));
    assert_eq!(groups(&painted).len(), 1, "{:?}", groups(&painted));
    deck.key_with(Key::A, CTRL);
    let painted = deck.frame(vec![Event::Text("page roadmap".into())]);
    assert!(painted.has("Read the files again"), "a whole group");
    deck.key_with(Key::A, CTRL);
    let painted = deck.frame(vec![Event::Text("zeta".into())]);
    assert!(painted.has(&draw::none("zeta")));
    assert!(groups(&painted).is_empty());
}

#[test]
fn the_hotkeys_stand_at_the_end_as_the_user_set_them() {
    let mut deck = deck(1463.0, 1598.0);
    let list = KeyList::new(&deck.state);
    let last = list.rows.last().expect("a row");
    assert_eq!(last.place, Place::Outside);
    deck.key(Key::F1);
    let painted = deck.frame(vec![Event::Text("any app".into())]);
    assert!(painted.has("Ctrl+Alt+Q") && painted.has("Open the list"));
}

#[test]
fn there_are_two_columns_only_where_there_is_room() {
    let columns = |painted: &Painted| {
        let mut left: Vec<i32> = groups(painted)
            .iter()
            .map(|(_, rect)| rect.left() as i32)
            .collect();
        left.sort_unstable();
        left.dedup();
        left.len()
    };
    assert_eq!(columns(&deck(1463.0, 1598.0).key(Key::F1)), 2);
    let mut deck = deck(600.0, 700.0);
    let painted = deck.key(Key::F1);
    assert_eq!(columns(&painted), 1);
    assert!(painted.smallest >= 11.99);
    assert!(painted.has(KEYS));
}

#[test]
fn a_long_list_scrolls_with_the_keys() {
    let mut deck = deck(800.0, 700.0);
    let painted = deck.key(Key::F1);
    assert!(!painted.has(Place::Outside.title()));
    let painted = deck.key(Key::End);
    assert!(painted.has(Place::Outside.title()));
    assert!(!painted.has(Place::List.title()));
    let painted = deck.key(Key::Home);
    assert!(painted.has(Place::List.title()));
    let second = |painted: &Painted| {
        let title = Place::Everywhere.title();
        let all = groups(painted);
        let found = all.iter().find(|(one, _)| *one == title);
        found.expect("the second group").1.top()
    };
    let before = second(&painted);
    let painted = deck.key(Key::ArrowDown);
    assert_eq!(second(&painted), before - STEP);
    let painted = deck.key(Key::ArrowUp);
    assert_eq!(second(&painted), before);
}

#[test]
fn the_two_boxes_change_places_and_mini_mode_has_none() {
    let mut deck = deck(1463.0, 900.0);
    deck.key(Key::F1);
    deck.key_with(Key::P, CTRL);
    assert_eq!(deck.state.over.which(), Some(Which::Jump));
    deck.key(Key::F1);
    assert!(open(&deck));
    deck.key(Key::Escape);
    assert_eq!(deck.state.over.which(), None);
    deck.settings.mini = true;
    deck.settle();
    deck.key(Key::F1);
    assert_eq!(deck.state.over.which(), None);
}

/// The menu of the gear is drawn beside this deck, so the row is clicked on
/// the menu alone and the box is looked at in the deck.
#[test]
fn the_rows_in_the_quick_settings_open_the_boxes() {
    let rows = [
        (quick::FIND, Which::Jump, jump::HINT),
        (quick::KEYS, Which::Keys, HINT),
    ];
    for (row, which, hint) in rows {
        let mut deck = deck(1463.0, 900.0);
        let settings = Settings::default();
        let tokens = deck.screen.tokens();
        let mut screen = Screen::sized(ThemeChoice::Dark, vec2(500.0, 900.0));
        deck.state.quick.by_key = true;
        let state = &mut deck.state;
        let mut frame = |events: Vec<Event>| {
            screen.frame(events, |ui: &mut Ui| {
                quick::show(ui, state, &settings, &tokens);
            })
        };
        let mut painted = frame(Vec::new());
        for _ in 0..4 {
            painted = frame(Vec::new());
        }
        let at = painted.at(row);
        assert!(painted.at(quick::FIND).y < painted.at(quick::KEYS).y);
        frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            frame(vec![Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        let painted = frame(Vec::new());
        assert!(!painted.has(row), "the menu is closed");
        let painted = deck.frame(Vec::new());
        assert_eq!(deck.state.over.which(), Some(which));
        assert!(painted.has(hint));
        deck.key(Key::Escape);
        assert_eq!(deck.state.over.which(), None);
    }
}
