//! "2 hidden by you": the line under a chat while the user hides some of its
//! sub-sessions, by mouse and by keys, in the three views, and how a hidden
//! one looks at the right. Which one has a line is tested in
//! `deck_engine::list::tests::never_hidden`.

use std::path::Path;

use egui::{Event, Key, Modifiers, PointerButton};

use super::canvas::Canvas;
use super::deck::Deck;
use super::pictures::paint;
use super::screen::{Painted, Screen};
use super::subs::{deck_of, in_block, mark, picked, row_at};
use super::subs_views::{healthy, left, many, with, SIZE};
use super::*;
use crate::core::app::tests::as_app;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::subs::view::View;
use crate::plugins::fleet::subs::{self, buttons, words};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{keys, rows};

fn deck(view: View, hidden: &[&str]) -> Deck {
    let mut deck = deck_of(SIZE, with(view, view));
    hide(&mut deck, hidden);
    deck
}

fn hide(deck: &mut Deck, ids: &[&str]) {
    deck.state.saved.not_needed = ids.iter().map(|id| id.to_string()).collect();
    deck.settle();
}

fn the_line() -> Option<Pick> {
    Some(Pick::HiddenSubs("shop".into()))
}

fn last_of_the_shop(deck: &Deck) -> Pick {
    let picks = keys::picks(&deck.lines());
    let main = picks
        .iter()
        .position(|pick| *pick == Pick::Chat("shop".into()));
    let main = main.expect("the shop");
    picks[main + 6].clone()
}

/// The chat below the shop and its sub-sessions.
const NEXT: &str = "texts";

#[test]
fn a_click_brings_all_of_them_back_in_every_view() {
    for view in View::ALL {
        let mut deck = deck(view, &["price", "trial"]);
        let painted = deck.settle();
        healthy(&painted, view.label());
        let line = left(&painted, "2 hidden by you");
        for name in ["The design", "Fix the feed", "First draft", "Try a new"] {
            let sub = left(&painted, name);
            let after = (line.top().round(), line.left()) > (sub.top().round(), sub.left());
            assert!(after, "{view:?}: it is the last one");
        }
        assert!(
            line.bottom() < left(&painted, "News desk").top(),
            "{view:?}"
        );
        deck.click(line.center());
        assert!(deck.state.saved.not_needed.is_empty());
        assert!(deck.state.saved.shown_subs.is_empty(), "no mark is left");
        let first = picked(&deck).to_string();
        assert!(["price", "trial"].contains(&first.as_str()), "{first}");
        let painted = deck.settle();
        assert!(!painted.has("hidden by you"));
        let (price, trial) = (left(&painted, "Price check"), left(&painted, "Trial page"));
        let price_first = (price.top(), price.left()) < (trial.top(), trial.left());
        assert_eq!(first == "price", price_first, "{view:?}: the first of them");
        assert!(!subs::has_keys(&deck.state));
    }
}

#[test]
fn the_keys_stop_on_it_and_enter_and_space_do_what_a_click_does() {
    for key in [Key::Enter, Key::Space] {
        let mut deck = deck(View::One, &["price"]);
        assert_eq!(Some(last_of_the_shop(&deck)), the_line());
        for _ in 0..6 {
            deck.key(Key::ArrowDown);
        }
        assert_eq!(deck.state.selected, the_line());
        deck.key(Key::ArrowDown);
        assert_eq!(picked(&deck), NEXT, "and on to the next chat");
        deck.key(Key::ArrowUp);
        assert_eq!(deck.state.selected, the_line());
        deck.key(key);
        assert!(deck.state.saved.not_needed.is_empty(), "{key:?}");
        assert_eq!(picked(&deck), "price");
        let painted = deck.settle();
        healthy(&painted, "back again");
        assert!(!painted.has("hidden by you"));
        // H takes it away again, and the line is back.
        deck.key(Key::H);
        assert_ne!(picked(&deck), "price");
        assert!(deck.settle().has("1 hidden by you"));
    }
}

#[test]
fn left_goes_to_its_chat_and_right_to_the_sub_sessions_at_the_right() {
    for view in [View::One, View::Buttons] {
        let mut deck = deck(
            view,
            &["design", "price", "draft", "trial", "feed", "search"],
        );
        deck.key(Key::ArrowDown);
        assert_eq!(
            deck.state.selected,
            the_line(),
            "{view:?}: it alone is left"
        );
        deck.key(Key::ArrowLeft);
        assert_eq!(picked(&deck), "shop");
        deck.key(Key::ArrowDown);
        deck.key(Key::ArrowRight);
        assert!(subs::has_keys(&deck.state), "{view:?}");
        let id = picked(&deck).to_string();
        deck.key(Key::H);
        assert!(!deck.state.saved.not_needed.contains(&id), "only this one");
        assert_eq!(deck.state.saved.not_needed.len(), 5);
        assert!(deck.settle().has("5 hidden by you"));
    }
}

#[test]
fn the_arrows_go_between_it_and_the_buttons() {
    let mut deck = deck(View::Buttons, &["price"]);
    deck.state.selected = the_line();
    deck.settle();
    deck.key(Key::ArrowLeft);
    let before = picked(&deck).to_string();
    assert_ne!(before, "shop", "the button before it");
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.selected, the_line());
    deck.key(Key::ArrowDown);
    assert_eq!(picked(&deck), NEXT);
}

/// It has no menu, so the key for one asks for none: that would hold the rows
/// where they are.
#[test]
fn the_menu_key_does_nothing_on_it() {
    let mut deck = deck(View::One, &["price"]);
    deck.state.selected = the_line();
    deck.settle();
    deck.key_with(Key::F10, Modifiers::SHIFT);
    assert_eq!(deck.state.menu_for, None);
}

#[test]
fn it_is_as_high_as_a_line_or_a_button_and_dimmed() {
    let deck = deck(View::One, &["price"]);
    let lines = deck.lines();
    let line = lines
        .iter()
        .find(|line| matches!(line, Line::HiddenSubs(_)));
    let high = rows::height(line.expect("the line"), false, &deck.settings);
    assert_eq!(high, rows::ROW);
    let mut deck = self::deck(View::Buttons, &["price"]);
    let painted = deck.settle();
    let words = left(&painted, "1 hidden by you").center().y;
    let boxed = |(at, _): &&(egui::Rect, egui::Color32)| {
        (at.center().y - words).abs() < 1.0 && (at.height() - buttons::HIGH).abs() < 0.5
    };
    assert!(painted.boxes.iter().any(|one| boxed(&one)), "a button");
}

#[test]
fn its_tooltip_says_both_ways_back() {
    let mut deck = deck(View::One, &["price", "trial"]);
    let at = left(&deck.settle(), "2 hidden by you").center();
    let shown = deck.rest(at, 60);
    assert!(shown.has("show all 2 in the list"), "{:?}", shown.texts);
    assert!(shown.has("press H"), "{:?}", shown.texts);
    assert!(words::hidden_tip(1).starts_with("Click to show it in the list"));
}

/// At the right all stand, with no second part. A hidden one is dim, and not
/// by its colour alone: the eye is struck, or the hover panel says it.
#[test]
fn a_hidden_one_stands_at_the_right_and_says_so() {
    for view in View::ALL {
        let mut deck = deck(view, &["price"]);
        let painted = deck.settle();
        healthy(&painted, view.label());
        for name in ["The design", "Price check", "Trial page", "First draft"] {
            row_at(&deck, &painted, name);
        }
        assert!(in_block(&deck, &painted, "hidden by you").is_none());
        assert!(!painted.has("more, not in"));
        let at = row_at(&deck, &painted, "Price check").center();
        let shown = deck.rest(at, 12);
        assert!(shown.has(words::HIDDEN), "{view:?}: {:?}", shown.texts);
        let at = row_at(&deck, &painted, "Trial page").center();
        let shown = deck.rest(at, 12);
        assert!(!shown.has(words::HIDDEN), "{view:?}: {:?}", shown.texts);
    }
}

#[test]
fn a_search_finds_a_hidden_one_and_h_there_keeps_it_picked() {
    let mut deck = deck(View::One, &["price"]);
    deck.key_with(Key::F, Modifiers::COMMAND);
    deck.frame(vec![Event::Text("price ch".into())]);
    let painted = deck.settle();
    left(&painted, "Price");
    assert!(!painted.has("hidden by you"), "each has its own line there");
    assert_eq!(picked(&deck), "price");
    deck.key(Key::Escape);
    let painted = deck.settle();
    assert!(!deck.state.find.active() && painted.has("1 hidden by you"));
}

#[test]
fn a_folded_group_and_another_tab_have_no_such_line() {
    let mut deck = deck(View::One, &["price"]);
    let fold = |deck: &mut Deck, folded: bool| {
        deck.state.saved.groups = vec![Group {
            id: "g1".into(),
            name: "Mine".into(),
            keep: true,
            folded,
            chats: vec!["shop".into()],
            ..Group::default()
        }];
    };
    fold(&mut deck, true);
    assert!(!deck.settle().has("hidden by you"));
    fold(&mut deck, false);
    assert!(deck.settle().has("1 hidden by you"));
    deck.state.news.tab = Tab::Inbox;
    assert!(!deck.settle().has("hidden by you"));
    // On the Inbox its row stays, and so does the pick.
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    deck.key(Key::H);
    assert!(deck.state.saved.not_needed.contains("search"));
    assert_eq!(picked(&deck), "search");
}

#[test]
fn a_favorites_line_stands_as_far_in_as_its_sub_sessions() {
    for view in [View::One, View::Buttons] {
        let mut deck = deck(view, &["price"]);
        let plain = left(&deck.settle(), "1 hidden by you").left();
        deck.settings.favorites = vec!["shop".into()];
        deck.settle();
        let painted = deck.settle();
        healthy(&painted, view.label());
        let line = left(&painted, "1 hidden by you");
        if view == View::One {
            let sub = left(&painted, "Trial page").left();
            assert!((line.left() - sub).abs() < 1.0, "{line:?} {sub}");
        }
        assert!(line.left() > plain, "{view:?}: {line:?} {plain}");
    }
}

/// A group dragged over it: the line is a part of its group like any other.
#[test]
fn a_group_is_dragged_over_it() {
    let mut deck = deck(View::One, &["price"]);
    let group = |id: &str, chats: &[&str]| Group {
        id: id.into(),
        name: format!("Group {id}"),
        keep: true,
        chats: chats.iter().map(|id| id.to_string()).collect(),
        ..Group::default()
    };
    deck.state.saved.groups = vec![group("g1", &["shop"]), group("g2", &["desk"])];
    deck.settle();
    let painted = deck.settle();
    let from = left(&painted, "Group g2").center();
    let over = left(&painted, "1 hidden by you").center();
    let press = |pressed, pos| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    deck.frame(vec![Event::PointerMoved(from)]);
    deck.frame(vec![press(true, from)]);
    for step in 1..=6 {
        let at = from + (over - from) * (step as f32 / 6.0);
        deck.frame(vec![Event::PointerMoved(at)]);
    }
    assert_eq!(deck.state.drag, Some(Pick::Group("g2".into())));
    deck.frame(vec![press(false, over)]);
    deck.settle();
    assert_eq!(deck.state.drag, None);
    let hidden = &deck.state.saved.not_needed;
    assert!(hidden.contains("price"), "a drop on it is no click");
    assert_eq!(deck.state.saved.groups.len(), 2);
}

/// One that starts to work, ends, or gives a reply moves no line away, and
/// nothing but the order of the newest message changes.
#[test]
fn the_list_is_as_high_whatever_goes_on() {
    let mut deck = many(5, View::One, View::Buttons);
    let below = |deck: &mut Deck| left(&deck.settle(), "News desk").top();
    let before = below(&mut deck);
    for (at, now) in [Mark::Idle(Age::Cold), Mark::Working, Mark::Stopped]
        .into_iter()
        .enumerate()
    {
        for id in ["s00", "s01", "s02", "s03", "s04"] {
            mark(&mut deck, id, now);
        }
        deck.now += 60_000;
        assert_eq!(below(&mut deck), before, "{at}");
    }
}

/// Ten main chats with sixty sub-sessions: all have a line, and a frame draws
/// only the rows in sight.
#[test]
fn a_long_list_draws_only_the_rows_in_sight() {
    let mut chats = Vec::new();
    for at in 0..10 {
        let id = format!("m{at}");
        chats.push(chat(&id, Some(r"E:\a\Alpha"), at));
        chats.extend((0..6).map(|sub| Chat {
            title: format!("Part {at} {sub}"),
            ..fork(&format!("{id}s{sub}"), &id, 20 + sub)
        }));
    }
    let mut deck = Deck::new(chats, with(View::One, View::Buttons));
    deck.state.saved.shown_subs.clear();
    deck.state.saved.not_needed = ["m9s0".to_string()].into();
    deck.screen = Screen::sized(ThemeChoice::Dark, SIZE.into());
    let drawn = |deck: &mut Deck, high: f32| {
        deck.screen.size.y = high;
        let painted = deck.settle();
        let parts = |painted: &Painted| {
            let all = painted.rects.iter();
            all.filter(|(text, at)| text.starts_with("Part ") && at.left() < 430.0)
                .count()
        };
        (parts(&painted), painted.shapes)
    };
    let (few, little) = drawn(&mut deck, 500.0);
    let (all, much) = drawn(&mut deck, 2400.0);
    assert_eq!(all, 59);
    assert!((5..25).contains(&few), "{few}");
    assert!(little < much / 2, "{little} {much}");
    let subs = deck.lines();
    let subs = subs
        .iter()
        .filter(|line| matches!(line, Line::Chat(row) if row.depth > 0));
    assert_eq!(subs.count(), 59);
}

/// A chat with five sub-sessions, one of them hidden and most of them quiet.
fn scene(mode: ThemeChoice, view: View) -> Deck {
    let mut deck = many(5, view, view);
    let about = [
        ("Payment test", "Which card do we take?", Mark::AsksYou),
        (
            "Order model",
            "Last: The table has an index now.",
            Mark::Idle(Age::Fresh),
        ),
        (
            "New texts",
            "Last: Twelve texts are ready.",
            Mark::Idle(Age::Cold),
        ),
        (
            "Photos",
            "Last: All photos are smaller now.",
            Mark::Idle(Age::Fresh),
        ),
        (
            "Mail",
            "Last: The mail goes out at nine.",
            Mark::Idle(Age::Cold),
        ),
    ];
    for chat in &mut deck.state.chats {
        let found = about.iter().find(|(name, ..)| chat.title == *name);
        if let Some((_, text, mark)) = found {
            (chat.text, chat.mark, chat.news) = (Some(text.to_string()), *mark, false);
        }
    }
    deck.state.cache.built = None;
    deck.screen = Screen::sized(mode, SIZE.into());
    deck.screen.canvas = Some(Canvas::new(1.0));
    hide(&mut deck, &["s03"]);
    deck
}

/// The pictures of the work of 2027-01-02, in `.screenshots/q46`.
#[test]
#[ignore]
fn hidden_by_you_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    as_app(&crate::FLEET, || {
        for (name, mode, view) in [
            ("two-lines-dark", dark, View::Two),
            ("one-line-dark", dark, View::One),
            ("buttons-dark", dark, View::Buttons),
            ("one-line-light", light, View::One),
        ] {
            let file = format!(".screenshots/q46/{name}.png");
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
            paint(&file, 1.0, scene(mode, view));
        }
    });
}
