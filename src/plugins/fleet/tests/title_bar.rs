//! The tabs in the title bar: which windows have them there, that no number
//! and no new version moves the list, and that the bar still moves the
//! window.

use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2, ViewportCommand};

use super::deck::Deck;
use super::pictures::deck;
use super::screen::Painted;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::title_bar;

fn window(width: f32, percent: u32) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([width, 900.0]));
    deck.settings.list_text = percent;
    deck
}

/// The most that can come up at once: a newer version, and numbers of two
/// digits on the tabs.
fn busy(deck: &mut Deck) {
    let some = deck.state.chats.clone();
    let more = (0..87).map(|at| Chat {
        id: format!("busy{at}").into(),
        mark: Mark::AsksYou,
        ..some[0].clone()
    });
    deck.state.chats.extend(more);
    deck.state.quick.update = Some("0.99.10".into());
}

/// The middle of the list's first line.
fn first_line(painted: &Painted) -> f32 {
    painted.at("Favorites").y
}

fn press(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// A press at `at` and a move with the button down; whether it moves the
/// window.
fn drags(deck: &mut Deck, at: Pos2) -> bool {
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::PointerMoved(at)]);
    let mut asked = false;
    let away = at + vec2(20.0, 12.0);
    for events in [
        vec![press(at, true)],
        vec![Event::PointerMoved(away)],
        vec![Event::PointerMoved(away)],
        vec![press(away, false)],
        Vec::new(),
    ] {
        let painted = deck.frame(events);
        asked |= painted.commands.contains(&ViewportCommand::StartDrag);
    }
    asked
}

#[test]
fn a_wide_window_has_the_tabs_in_its_bar_and_a_narrow_one_under_it() {
    for (width, percent, one) in [
        (1463.0, 100, true),
        (800.0, 100, true),
        // With four tabs a window of 640 px has room for one bar.
        (640.0, 100, true),
        (540.0, 100, false),
        (400.0, 100, false),
        (1463.0, 150, true),
        (640.0, 150, false),
    ] {
        let mut deck = window(width, percent);
        let painted = deck.settle();
        assert_eq!(deck.state.parts.one_bar, one, "{width} at {percent}");
        let (tab, first) = (painted.at("Inbox"), first_line(&painted));
        let list = percent as f32 / 100.0;
        // The bar or the header, 4 px, and half of a group's name.
        let bar = title_bar::HEIGHT * list;
        let top = if one { bar } else { 26.0 + 30.0 * list };
        let half = crate::plugins::fleet::sections::HEADER / 2.0;
        let wanted = top + (4.0 + half) * list;
        assert!((first - wanted).abs() < 1.5, "{first} and not {wanted}");
        assert_eq!(tab.y < top / 2.0 + 2.0, one, "{tab:?}");
        assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    }
}

#[test]
fn no_number_and_no_new_version_moves_the_list() {
    for percent in [100, 130, 200] {
        for width in (320..1500).step_by(45) {
            let mut deck = window(width as f32, percent);
            let before = (first_line(&deck.settle()), deck.state.parts.one_bar);
            busy(&mut deck);
            for tab in [Tab::Inbox, Tab::Chats] {
                deck.state.news.tab = tab;
                deck.settle();
            }
            let after = (first_line(&deck.settle()), deck.state.parts.one_bar);
            assert_eq!(after, before, "{width} px at {percent} %");
        }
    }
}

#[test]
fn the_smallest_window_with_one_bar_holds_every_number() {
    for percent in [100, 150] {
        let one_bar = |width: f32| {
            let mut deck = window(width, percent);
            deck.settle();
            deck.state.parts.one_bar
        };
        let mut widths = (600..1500).step_by(10).map(|width| width as f32);
        let width = widths.find(|width| one_bar(*width)).expect("a window");
        let mut deck = window(width, percent);
        busy(&mut deck);
        for tab in [Tab::Chats, Tab::Inbox, Tab::Stats] {
            deck.state.news.tab = tab;
            let painted = deck.settle();
            assert!(deck.state.parts.one_bar);
            assert!(painted.has("Inbox"), "in full at {width}");
            let bar = title_bar::HEIGHT * percent as f32 / 100.0;
            let above = |words: &str| painted.at(words).y < bar;
            assert!(above("90") && above("Tasks") && above("Stats"));
            assert!(painted.cut.is_empty(), "{:?}", painted.cut);
            assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
        }
    }
}

#[test]
fn the_free_part_of_the_bar_moves_the_window_and_a_tab_does_not() {
    let mut deck = window(1463.0, 100);
    let painted = deck.settle();
    let free = pos2(1000.0, 16.0);
    assert!(drags(&mut deck, free));
    assert!(!drags(&mut deck, painted.at("Inbox")));
    assert_eq!(deck.state.news.tab, Tab::Chats, "a drag is no click");
    deck.click(painted.at("Inbox"));
    assert_eq!(deck.state.news.tab, Tab::Inbox);
    assert!(deck.clicked.is_empty(), "{:?}", deck.clicked);
    deck.rest(pos2(1100.0, 700.0), 5);
    for _ in 0..2 {
        deck.frame(vec![Event::PointerMoved(free), press(free, true)]);
        deck.frame(vec![press(free, false)]);
    }
    assert_eq!(deck.clicked, [Click::Maximize]);
}

#[test]
fn the_magnifier_and_the_tips_work_in_the_bar() {
    let mut deck = window(1463.0, 120);
    let painted = deck.settle();
    let stats = painted
        .rects
        .iter()
        .find(|(text, rect)| text == "Stats" && rect.top() < 20.0);
    let stats = stats.expect("the tab").1;
    // The tab's space, then the middle of the 26 px icon.
    let at = pos2(stats.right() + (9.0 + 2.0 + 13.0) * 1.2, stats.center().y);
    assert!(deck.rest(at, 15).has("Search chats"), "its tooltip");
    deck.click(at);
    assert!(deck.state.find.open);
    let icon = painted.images[0].center();
    let named = deck.rest(icon, 15);
    let name = crate::core::app::app().list_name;
    assert!(named.has(name), "the icon says whose list it is");
}

#[test]
fn over_the_whole_monitor_the_bar_does_not_move_the_window() {
    let mut deck = window(800.0, 100);
    deck.settle();
    let at = pos2(500.0, 8.0);
    assert!(drags(&mut deck, at), "a plain window moves by its bar");
    crate::plugins::fleet::full_screen::pretend(&mut deck.state);
    deck.settle();
    assert!(!drags(&mut deck, at));
}
