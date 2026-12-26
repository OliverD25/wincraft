//! The page in the whole window: its name, its key, and the keyboard in it.

use egui::{Key, Modifiers};

use super::super::Stop;
use super::page::HOME;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::page::{on, Page};
use crate::plugins::fleet::tests::deck::Deck;
use crate::plugins::fleet::tests::pictures::deck;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

fn scene() -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([1300.0, 1200.0]));
    deck.settle();
    deck
}

fn number(deck: &mut Deck, key: Key) -> (Page, bool) {
    deck.key_with(key, CTRL);
    deck.settle();
    (on(&deck.state), deck.state.page.focused)
}

/// The place of the page's name in the row of names.
fn name(deck: &mut Deck) -> Option<egui::Pos2> {
    let painted = deck.settle();
    let mut rects = painted.rects.iter();
    let found = rects.find(|(text, rect)| text == "Roadmap" && rect.top() < 150.0);
    found.map(|(_, rect)| rect.center())
}

#[test]
fn only_a_project_with_a_roadmap_has_the_page() {
    let mut deck = scene();
    let place = name(&mut deck).expect("the name");
    deck.click(place);
    assert_eq!(on(&deck.state), Page::Roadmap);
    assert!(deck.state.page.focused, "a click gives it the keyboard");
    assert!(deck.settle().has("The forecast is on every phone"));
    deck.state.page.roadmap.set(HOME, None);
    assert_eq!(name(&mut deck), None);
    assert_eq!(on(&deck.state), Page::Stats, "Stats in its place");
    assert_eq!(number(&mut deck, Key::Num4).0, Page::Stats);
}

#[test]
fn ctrl_4_opens_the_page_and_again_goes_back() {
    let mut deck = scene();
    assert_eq!(number(&mut deck, Key::Num4), (Page::Roadmap, true));
    assert_eq!(number(&mut deck, Key::Num4), (Page::Stats, false));
    assert_eq!(number(&mut deck, Key::Num4), (Page::Roadmap, true));
    assert_eq!(number(&mut deck, Key::Num2), (Page::Tasks, true));
    assert_eq!(number(&mut deck, Key::Num4), (Page::Roadmap, true));
    assert_eq!(number(&mut deck, Key::Num1), (Page::Stats, false));
    assert_eq!(number(&mut deck, Key::Num3), (Page::Sessions, true));
    assert_eq!(number(&mut deck, Key::Num4), (Page::Roadmap, true));
}

#[test]
fn ctrl_4_waits_for_the_right_part() {
    let mut deck = scene();
    deck.settings.right_part = false;
    deck.settle();
    deck.key_with(Key::Num4, CTRL);
    deck.settings.right_part = true;
    deck.settle();
    assert_eq!(on(&deck.state), Page::Roadmap);
    assert!(deck.state.page.focused);
}

#[test]
fn left_and_right_go_to_the_page_beside_it_and_esc_to_the_list() {
    let mut deck = scene();
    number(&mut deck, Key::Num4);
    deck.key(Key::ArrowRight);
    assert_eq!(on(&deck.state), Page::Roadmap, "the last one");
    deck.key(Key::ArrowLeft);
    assert_eq!(on(&deck.state), Page::Sessions);
    deck.key(Key::ArrowRight);
    assert_eq!(on(&deck.state), Page::Roadmap);
    deck.settle();
    deck.key(Key::Escape);
    assert!(!deck.state.page.focused);
}

#[test]
fn the_arrows_reach_everything_and_enter_opens_it() {
    let mut deck = scene();
    number(&mut deck, Key::Num4);
    let at = |deck: &Deck| deck.state.page.roadmap.at.clone().expect("a place");
    assert_eq!(at(&deck), Stop::Stage(0, "W4".into()), "the stage of now");
    deck.key(Key::Home);
    assert_eq!(at(&deck), Stop::Board);
    let mut seen = vec![at(&deck)];
    for _ in 0..60 {
        deck.key(Key::ArrowDown);
        deck.settle();
        let now = at(&deck);
        if seen.last() == Some(&now) {
            break;
        }
        seen.push(now);
    }
    let stops: Vec<Stop> = deck
        .state
        .page
        .roadmap
        .stops
        .iter()
        .map(|s| s.stop.clone())
        .collect();
    assert_eq!(seen, stops);
    for stop in [
        Stop::File,
        Stop::Stage(0, "W1".into()),
        Stop::Stage(1, "A4".into()),
        Stop::Point(2, 2),
        Stop::Task(3, 0),
        Stop::More(0),
    ] {
        assert!(seen.contains(&stop), "{stop:?}: {seen:?}");
    }
    let clip = egui::Rect::from_min_max(egui::pos2(361.0, 100.0), egui::pos2(1300.0, 1200.0));
    let last = deck.state.page.roadmap.stops.last().expect("a stop").rect;
    let last = last
        * deck
            .state
            .sizes
            .factor(crate::plugins::fleet::sizes::Part::Page);
    assert!(
        clip.y_range().contains(last.center().y),
        "it came into view"
    );
    deck.key(Key::End);
    deck.key(Key::Enter);
    assert_eq!(deck.state.page.opened.len(), 1);
    deck.key(Key::Home);
    deck.key(Key::Enter);
    assert_eq!(deck.state.page.roadmap.links.len(), 1);
    // Over the file and the other stage of now.
    for _ in 0..3 {
        deck.key(Key::ArrowDown);
    }
    deck.key(Key::Space);
    assert!(deck.settle().has("Stage W1: First forecast"));
}

#[test]
fn a_picked_stage_whose_points_are_far_away_brings_them_into_view() {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([900.0, 420.0]));
    deck.settle();
    number(&mut deck, Key::Num4);
    deck.key(Key::Home);
    for _ in 0..3 {
        deck.key(Key::ArrowDown);
    }
    for _ in 0..12 {
        deck.settle();
    }
    deck.key(Key::Enter);
    for _ in 0..12 {
        deck.settle();
    }
    let painted = deck.settle();
    let title = painted.at("Stage W1: First forecast");
    assert!((0.0..420.0).contains(&title.y), "{title:?}");
}
