//! The keys and the mouse of the quick jump: opening and closing, moving over
//! the rows, and what is being written under the box.

use super::*;

#[test]
fn ctrl_p_opens_it_on_every_tab_and_from_both_parts() {
    for tab in [Tab::Chats, Tab::Waits, Tab::Tasks, Tab::News, Tab::Stats] {
        for page in [false, true] {
            let mut deck = deck();
            show(&mut deck, "a1");
            deck.state.news.tab = tab;
            deck.state.page.focused = page;
            deck.settle();
            let painted = jump(&mut deck);
            assert!(open(&deck), "{tab:?} {page}");
            assert!(painted.has("Chat b1") && painted.has(KEYS), "at once");
            deck.key(Key::Escape);
            assert!(!open(&deck));
            assert_eq!(deck.state.page.focused, page, "the keyboard is back");
            assert_eq!(deck.state.news.tab, tab);
            assert!(deck.asked.iter().all(|asked| !asked.give_back), "the Esc");
            jump(&mut deck);
            jump(&mut deck);
            assert!(!open(&deck), "Ctrl+P closes it too");
        }
    }
}

#[test]
fn a_click_beside_it_closes_it_and_does_no_more() {
    let mut deck = deck();
    show(&mut deck, "a1");
    let row = deck.settle().at("Chat n");
    assert!(row.x < 300.0, "in the list");
    jump(&mut deck);
    let painted = deck.click(row);
    assert!(!open(&deck));
    assert_eq!(shown(&deck), Some("a1"));
    assert!(!painted.has(HINT));
    deck.click(row);
    assert_eq!(shown(&deck), Some("n"), "the next click is the list's");
}

#[test]
fn enter_after_a_letter_in_the_same_frame_takes_what_the_letter_finds() {
    let mut deck = deck();
    show(&mut deck, "a1");
    jump(&mut deck);
    let enter = Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    deck.frame(vec![Event::Text("Chat b1".to_string()), enter]);
    deck.settle();
    assert!(!open(&deck));
    assert_eq!(shown(&deck), Some("b1"));
}

#[test]
fn the_keys_move_over_the_rows() {
    let mut deck = deck();
    jump(&mut deck);
    let all = listed(&deck);
    let mut at = |key: Key| {
        deck.key(key);
        let marked = marked(&deck);
        all.iter().position(|id| *id == marked).expect("listed")
    };
    assert_eq!(at(Key::ArrowDown), 1);
    assert_eq!(at(Key::ArrowDown), 2);
    assert_eq!(at(Key::ArrowUp), 1);
    assert_eq!(at(Key::End), all.len() - 1);
    assert_eq!(at(Key::ArrowDown), all.len() - 1, "it stops at the end");
    assert_eq!(at(Key::Home), 0);
    assert_eq!(at(Key::ArrowUp), 0);
    assert_eq!(at(Key::PageDown), all.len() - 1, "one page");
    assert_eq!(at(Key::PageUp), 0);
}

#[test]
fn twelve_rows_show_and_the_rest_scrolls() {
    let mut deck = many();
    let painted = jump(&mut deck);
    let rows = |painted: &Painted| {
        let names = painted.rects.iter();
        let names = names.filter(|(text, rect)| text.starts_with("Many") && rect.left() > 420.0);
        names.map(|(text, _)| text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(rows(&painted).len(), 12);
    let painted = deck.key(Key::End);
    assert!(rows(&painted).contains(&"Many 39".to_string()));
    let painted = deck.key(Key::Home);
    assert!(rows(&painted).contains(&"Many 0".to_string()));
    let over = painted.at(HINT) + vec2(0.0, 120.0);
    deck.frame(vec![Event::PointerMoved(over)]);
    let wheel = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -300.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    deck.frame(vec![wheel]);
    let painted = deck.settle();
    assert!(!rows(&painted).contains(&"Many 0".to_string()));
    assert_eq!(marked(&deck), "m0", "the wheel only scrolls");
}

#[test]
fn a_click_shows_it_and_a_middle_click_gives_it_a_tab() {
    let mut deck = deck();
    show(&mut deck, "a1");
    for (button, stays) in [
        (PointerButton::Primary, false),
        (PointerButton::Middle, true),
    ] {
        jump(&mut deck);
        let painted = write(&mut deck, "Chat b1");
        let row = painted.rects.iter().rev();
        let row = row.clone().find(|(text, _)| text == "Chat b1");
        let at = row.expect("the row").1.center();
        deck.frame(vec![Event::PointerMoved(at)]);
        deck.frame(vec![Event::PointerMoved(at)]);
        for events in press(at, button) {
            deck.frame(events);
        }
        deck.settle();
        assert!(!open(&deck));
        assert_eq!(shown(&deck), Some("b1"));
        let kept = deck.state.chat_tabs.row.kept();
        let kept = kept.iter().any(|tab| tab.of == Of::Chat("b1".to_string()));
        assert_eq!(kept, stays);
    }
}

#[test]
fn it_opens_over_a_task_and_p_does_not_leave_the_task() {
    let mut deck = scene("parts", ThemeChoice::Dark, Some([1463.0, 1200.0]));
    walked(&mut deck, "task");
    assert!(deck.state.page.focused);
    let before = deck.settle().texts;
    jump(&mut deck);
    assert!(open(&deck));
    for text in ["p", "n", "w"] {
        write(&mut deck, text);
    }
    deck.key(Key::Escape);
    assert_eq!(deck.settle().texts, before);
    assert!(deck.state.page.focused);
}

#[test]
fn it_leaves_what_is_written_alone() {
    // The search box has the keyboard again, with its text.
    let mut deck = deck();
    deck.key_with(Key::F, CTRL);
    deck.settle();
    write(&mut deck, "Chat");
    jump(&mut deck);
    assert!(open(&deck));
    write(&mut deck, "b1");
    deck.key(Key::Escape);
    write(&mut deck, " a");
    assert_eq!(deck.state.find.text, "Chat a");
    // A note that is written keeps the keyboard, as with the other keys.
    let mut deck = scene("parts", ThemeChoice::Dark, Some([1463.0, 1200.0]));
    walked(&mut deck, "note");
    jump(&mut deck);
    assert!(!open(&deck));
}

#[test]
fn f8_waits_for_the_box_and_f11_goes_through_it() {
    let mut deck = deck();
    show(&mut deck, "a1");
    jump(&mut deck);
    deck.key(Key::F8);
    assert!(open(&deck));
    assert_eq!(shown(&deck), Some("a1"));
    let seen = |deck: &Deck, key: Key| deck.screen.ctx.input(|i| i.key_pressed(key));
    for (key, passes) in [(Key::F11, true), (Key::F8, false)] {
        deck.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        assert_eq!(seen(&deck, key), passes, "{key:?}");
    }
    assert!(open(&deck));
}

#[test]
fn it_does_nothing_in_mini_mode() {
    let mut deck = deck();
    deck.settings.mini = true;
    deck.settle();
    jump(&mut deck);
    assert!(!open(&deck));
}
