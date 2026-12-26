//! The keys of the open tabs, as Windows tells them to the window.

use egui::Key;

use super::super::list;
use super::*;
use crate::plugins::fleet::news::Tab as TopTab;

const SHIFT: Modifiers = Modifiers::SHIFT;

fn event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    }
}

/// Ctrl goes down and stays, and Tab is pressed.
fn tab(deck: &mut Deck, held: Modifiers) -> Painted {
    deck.frame(vec![
        Event::ModifiersChanged(held),
        event(Key::Tab, true, held),
        event(Key::Tab, false, held),
    ])
}

fn let_go(deck: &mut Deck) -> Painted {
    deck.frame(vec![
        Event::ModifiersChanged(Modifiers::NONE),
        event(Key::ControlLeft, false, Modifiers::NONE),
    ]);
    deck.settle()
}

fn shows(painted: &Painted) -> bool {
    painted.has(list::HEAD)
}

fn close(deck: &mut Deck) {
    deck.key_with(Key::W, CTRL);
    deck.settle();
}

#[test]
fn a_quick_ctrl_tab_goes_to_the_tab_used_before_and_back() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    let top = deck.state.news.tab;
    let painted = tab(&mut deck, CTRL);
    assert!(!shows(&painted), "no list flashes up");
    let_go(&mut deck);
    assert_eq!(row(&deck), "a1 >a2 b1");
    agree(&deck);
    tab(&mut deck, CTRL);
    let_go(&mut deck);
    assert_eq!(row(&deck), "a1 a2 >b1", "and back");
    assert_eq!(deck.state.news.tab, top, "the top tabs stay");
    assert!(!deck.state.page.focused, "and so does the keyboard");
}

#[test]
fn the_list_shows_while_ctrl_is_held_and_each_tab_goes_one_on() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    tab(&mut deck, CTRL);
    let waits = deck.frame(Vec::new());
    assert!(!shows(&waits));
    let due = waits.next.as_secs_f64();
    assert!(due > 0.0 && due <= super::super::keys::SHOWS_S, "{due}");
    let mut last = deck.frame(Vec::new());
    last = if shows(&last) {
        last
    } else {
        deck.frame(Vec::new())
    };
    assert!(shows(&last));
    // It stands still until a key comes.
    let mut still = deck.frame(Vec::new());
    for _ in 0..12 {
        still = deck.frame(Vec::new());
    }
    assert!(
        shows(&still) && still.next.as_secs_f64() > 0.05,
        "{:?}",
        still.next
    );
    assert_eq!(row(&deck), "a1 a2 >b1", "nothing is switched yet");
    tab(&mut deck, CTRL);
    assert_eq!(row(&deck), "a1 a2 >b1");
    let after = let_go(&mut deck);
    assert_eq!(row(&deck), ">a1 a2 b1");
    assert!(!shows(&after));
    agree(&deck);
}

#[test]
fn ctrl_shift_tab_goes_the_other_way_round() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    tab(&mut deck, CTRL_SHIFT);
    let_go(&mut deck);
    assert_eq!(row(&deck), ">a1 a2 b1", "the one not used for longest");
    tab(&mut deck, CTRL);
    tab(&mut deck, CTRL);
    tab(&mut deck, CTRL_SHIFT);
    let_go(&mut deck);
    assert_eq!(row(&deck), "a1 a2 >b1", "two on and one back");
}

#[test]
fn esc_and_a_window_that_loses_the_keyboard_leave_the_list() {
    let mut deck = with_tabs(&["a1", "a2"]);
    tab(&mut deck, CTRL);
    tab(&mut deck, CTRL);
    tab(&mut deck, CTRL);
    let painted = deck.frame(vec![event(Key::Escape, true, CTRL)]);
    assert!(!shows(&painted));
    let_go(&mut deck);
    assert_eq!(row(&deck), "a1 >a2");
    assert!(deck.asked.is_empty(), "this Esc is not the list's");

    tab(&mut deck, CTRL);
    deck.frame(Vec::new());
    assert!(shows(&deck.frame(Vec::new())));
    deck.screen.focused = false;
    let painted = deck.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    assert!(!shows(&painted));
    deck.settle();
    deck.screen.focused = true;
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2", "Ctrl went up in another window");
}

#[test]
fn a_click_in_the_list_opens_that_tab() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    tab(&mut deck, CTRL);
    deck.frame(Vec::new());
    let painted = deck.frame(Vec::new());
    let mut rows = painted.rects.iter();
    let line =
        rows.find(|(text, rect)| text == "Chat a1" && rect.left() > LIST && rect.top() > 80.0);
    let at = line.expect("its line").1.center();
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::PointerMoved(at)]);
    for pressed in [true, false] {
        deck.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: CTRL,
        }]);
    }
    let_go(&mut deck);
    assert_eq!(row(&deck), ">a1 a2 b1");
}

#[test]
fn ctrl_w_closes_tab_after_tab_and_then_hides_the_window() {
    let mut deck = with_tabs(&["a1", "a2"]);
    pick(&mut deck, "h");
    close(&mut deck);
    assert_eq!(row(&deck), "a1 >a2", "the preview is a tab too");
    agree(&deck);
    close(&mut deck);
    assert_eq!(row(&deck), ">a1");
    close(&mut deck);
    assert_eq!(row(&deck), "");
    agree(&deck);
    assert!(deck.settle().has("Pick a chat at the left"));
    assert!(!hides(&deck), "the window stays until then");
    close(&mut deck);
    assert!(hides(&deck));
}

#[test]
fn ctrl_w_held_down_closes_one_tab() {
    let mut deck = with_tabs(&["a1", "a2"]);
    let held = Event::Key {
        key: Key::W,
        physical_key: None,
        pressed: true,
        repeat: true,
        modifiers: CTRL,
    };
    let first = event(Key::W, true, CTRL);
    deck.frame(vec![Event::ModifiersChanged(CTRL), first]);
    for _ in 0..10 {
        deck.frame(vec![held.clone()]);
    }
    deck.settle();
    assert_eq!(row(&deck), ">a1");
    assert!(!hides(&deck));
}

#[test]
fn ctrl_shift_t_opens_the_tabs_closed_last_again() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    pick(&mut deck, "a1");
    close(&mut deck);
    close(&mut deck);
    assert_eq!(row(&deck), ">a2");
    deck.key_with(Key::T, CTRL_SHIFT);
    deck.settle();
    assert_eq!(row(&deck), "a2 >b1");
    agree(&deck);
    deck.key_with(Key::T, CTRL_SHIFT);
    deck.settle();
    assert_eq!(row(&deck), ">a1 a2 b1");
    deck.key_with(Key::T, CTRL_SHIFT);
    assert_eq!(row(&deck), ">a1 a2 b1", "there is none left");
    assert!(deck.clicked.is_empty(), "Ctrl+T is another key");
}

#[test]
fn the_picked_tab_moves_and_its_menu_opens_with_the_keys() {
    let mut deck = with_tabs(&["a1", "a2"]);
    pick(&mut deck, "h");
    deck.key_with(Key::PageUp, CTRL_SHIFT);
    assert_eq!(row(&deck), "a1 >h a2", "a moved preview stays");
    deck.key_with(Key::PageDown, CTRL_SHIFT);
    assert_eq!(row(&deck), "a1 a2 >h");

    deck.key(Key::F6);
    assert!(deck.state.page.focused);
    deck.key_with(Key::F10, SHIFT);
    let painted = deck.settle();
    assert!(painted.has(super::super::menu::CLOSE_ALL));
    deck.key(Key::Enter);
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2", "its first line is Close");
}

#[test]
fn no_key_of_the_tabs_acts_while_a_search_is_typed_or_a_menu_is_open() {
    let mut deck = with_tabs(&["a1", "a2"]);
    let at = on_tab(&deck.settle(), "Chat a1");
    deck.right_click(at);
    deck.settle();
    deck.key_with(Key::Tab, CTRL);
    assert_eq!(row(&deck), "a1 >a2");
    deck.key(Key::Escape);
    deck.settle();
    // A letter starts the search, but T is a key of the tabs.
    deck.key(Key::T);
    assert!(deck.state.find.needle().is_empty());
}

#[test]
fn with_no_tab_ctrl_tab_does_nothing() {
    let mut deck = scene();
    tab(&mut deck, CTRL);
    let_go(&mut deck);
    assert_eq!(deck.state.news.tab, TopTab::Chats);
    assert_eq!(row(&deck), "");
}

#[test]
fn from_a_page_that_is_no_tab_ctrl_tab_goes_to_the_one_used_last() {
    let mut deck = with_tabs(&["a1", "a2"]);
    let weather = std::path::Path::new("C:\\code\\weather-api");
    crate::plugins::fleet::page::walk::open_from_tab(&mut deck.state, weather, 2);
    deck.state.news.tab = TopTab::Tasks;
    deck.settle();
    assert_eq!(row(&deck), "a1 a2");
    tab(&mut deck, CTRL);
    let_go(&mut deck);
    assert_eq!(row(&deck), "a1 >a2");
}
