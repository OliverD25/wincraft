//! The quick jump in the whole window: what it lists, in what order, and
//! what Enter does. `keys` has the other keys and the mouse.

mod keys;
mod pictures;

use std::sync::Arc;

use deck_engine::chats::ChatRecord;
use deck_engine::engine::Engine;
use deck_engine::list::subs::short_name;
use egui::{pos2, vec2, Event, Key, Modifiers, PointerButton, Pos2};

use super::super::chat_tabs::rules::Of;
use super::*;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::model::{Chat, DAY_MS};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::overlay::Which;
use crate::plugins::fleet::servers::terminal::OPENED;
use crate::plugins::fleet::subs::view::View;
use crate::plugins::fleet::tests::deck::{sample, Deck};
use crate::plugins::fleet::tests::garden;
use crate::plugins::fleet::tests::pictures::{deck as scene, walked};
use crate::plugins::fleet::tests::screen::{Painted, Screen};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};
const SERVER: &str = "rdejump1";

fn with(settings: Settings, width: f32) -> Deck {
    let mut deck = Deck::new(sample(), settings);
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 900.0));
    deck.state.saved.hidden.insert("h".to_string());
    for (id, title) in [("h", "Apples and pears"), ("old", "Spring cleaning")] {
        let chat = deck.state.chats.iter_mut().find(|chat| chat.id == *id);
        chat.expect("a sample chat").title = title.to_string();
    }
    deck.build();
    let record = ChatRecord {
        id: "attic".into(),
        title: "Chat of last year".to_string(),
        parent: Some("a1".into()),
        archived: true,
        last_activity: Some(5),
        ..ChatRecord::default()
    };
    deck.state.family.attic = Arc::new([("attic".to_string(), record)].into());
    deck.settle();
    deck
}

fn deck() -> Deck {
    with(Settings::default(), 1463.0)
}

/// With a chat on a server too.
fn with_server() -> Deck {
    let mut deck = deck();
    let mut chat = sample().remove(0);
    chat.id = format!("{SERVER}/s").into();
    chat.title = "Chat far away".to_string();
    chat.folder = Some("/home/me/Beta".to_string());
    deck.state.servers = servers::Deck::answered(SERVER, vec![chat]);
    deck.settle();
    deck
}

fn show(deck: &mut Deck, id: &str) {
    deck.state.selected = Some(Pick::Chat(id.to_string()));
    deck.settle();
    deck.settle();
}

fn jump(deck: &mut Deck) -> Painted {
    deck.key_with(Key::P, CTRL)
}

fn write(deck: &mut Deck, text: &str) -> Painted {
    deck.frame(vec![Event::Text(text.to_string())])
}

fn open(deck: &Deck) -> bool {
    deck.state.over.which() == Some(Which::Jump)
}

fn listed(deck: &Deck) -> Vec<String> {
    let jump = deck.state.over.jump().expect("the box is open");
    let ids = jump
        .found
        .iter()
        .map(|at| jump.sessions[*at].chat.id.clone());
    ids.collect()
}

fn marked(deck: &Deck) -> String {
    let jump = deck.state.over.jump().expect("the box is open");
    jump.marked.clone().expect("a marked one")
}

fn shown(deck: &Deck) -> Option<&str> {
    chat_tabs::shown_now(&deck.state)
}

fn press(at: Pos2, button: PointerButton) -> [Vec<Event>; 2] {
    [true, false].map(|pressed| {
        vec![Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }]
    })
}

fn windows_opened(deck: &Deck) -> usize {
    let forward = ArrangeAction::Activate(1234);
    let requests = deck.requests();
    let opened = requests.iter().filter(
        |request| matches!(request, HostRequest::Arrange { action, .. } if *action == forward),
    );
    opened.count()
}

#[test]
fn it_goes_back_to_the_one_shown_before() {
    let mut deck = deck();
    show(&mut deck, "a2");
    show(&mut deck, "b1");
    jump(&mut deck);
    assert_eq!(listed(&deck)[..2], ["b1", "a2"]);
    assert_eq!(marked(&deck), "a2");
    for wanted in ["a2", "b1", "a2"] {
        if !open(&deck) {
            jump(&mut deck);
        }
        deck.key(Key::Enter);
        assert!(!open(&deck));
        deck.settle();
        assert_eq!(shown(&deck), Some(wanted));
        assert_eq!(deck.state.selected, Some(Pick::Chat(wanted.to_string())));
    }
}

#[test]
fn a_chat_the_arrow_keys_only_passed_does_not_count_as_shown() {
    let mut deck = deck();
    show(&mut deck, "a2");
    for id in ["n", "a1", "b1"] {
        deck.state.selected = Some(Pick::Chat(id.to_string()));
        deck.frame(Vec::new());
    }
    deck.settle();
    jump(&mut deck);
    assert_eq!(listed(&deck)[..2], ["b1", "a2"]);
}

#[test]
fn with_nothing_shown_the_first_one_is_marked() {
    let mut deck = deck();
    jump(&mut deck);
    assert_eq!(Some(&marked(&deck)), listed(&deck).first());
}

#[test]
fn it_lists_every_session_and_the_unusual_ones_last() {
    let mut deck = with_server();
    let painted = jump(&mut deck);
    let mut all: Vec<String> = sample().iter().map(|chat| chat.id.to_string()).collect();
    all.extend(["attic".to_string(), format!("{SERVER}/s")]);
    let mut found = listed(&deck);
    let last = found.split_off(found.len() - 3);
    assert_eq!(last, ["h", "attic", &format!("{SERVER}/s")]);
    found.extend(last);
    all.sort();
    found.sort();
    assert_eq!(found, all);
    for word in [sessions::HIDDEN, "archived", "jump1"] {
        assert!(painted.texts.iter().any(|text| text == word), "{word}");
    }
}

#[test]
fn typing_finds_by_name_and_project_and_the_usual_ones_stay_first() {
    let mut deck = with_server();
    jump(&mut deck);
    let painted = write(&mut deck, "beta");
    assert_eq!(deck.state.over.text(), Some("beta"));
    let found = listed(&deck);
    assert_eq!(found.len(), 4, "{found:?}");
    assert_eq!(found[2..], ["h".to_string(), format!("{SERVER}/s")]);
    assert_eq!(marked(&deck), found[0]);
    assert!(painted.has("Apples and pears"), "in the same frame");
    write(&mut deck, " zz");
    assert!(listed(&deck).is_empty());
    let painted = deck.frame(Vec::new());
    assert!(painted.has("No session matches \u{201c}beta zz\u{201d}."));
    deck.key(Key::Enter);
    assert!(open(&deck), "there is nothing to show");
    deck.key_with(Key::A, CTRL);
    deck.key(Key::Backspace);
    assert_eq!(listed(&deck).len(), sample().len() + 2, "all again");
    assert_eq!(deck.state.selected, None, "the list saw none of it");
    assert!(!deck.state.find.open);
}

#[test]
fn a_hidden_or_cold_one_shows_and_stays_hidden_and_folded() {
    let mut deck = deck();
    let (saved, lines) = (deck.state.saved.clone(), deck.lines());
    for (text, id) in [("Apples and pears", "h"), ("Spring cleaning", "old")] {
        jump(&mut deck);
        write(&mut deck, text);
        assert_eq!(marked(&deck), id);
        deck.key(Key::Enter);
        let painted = deck.settle();
        assert_eq!(shown(&deck), Some(id));
        assert!(painted.has(text));
        deck.settle();
        assert_eq!(shown(&deck), Some(id), "its tab stays while it shows");
        assert_eq!(deck.state.saved, saved);
        assert_eq!(deck.lines(), lines);
    }
}

#[test]
fn one_that_only_open_windows_leaves_out_shows_too() {
    let settings = Settings {
        only_open: true,
        ..Settings::default()
    };
    let mut deck = with(settings, 1463.0);
    let picks = crate::plugins::fleet::keys::picks(&deck.lines());
    assert!(!picks.contains(&Pick::Chat("old".to_string())), "{picks:?}");
    let saved = deck.state.saved.clone();
    jump(&mut deck);
    write(&mut deck, "Spring cleaning");
    deck.key(Key::Enter);
    deck.settle();
    assert_eq!(shown(&deck), Some("old"));
    assert_eq!(deck.state.saved, saved, "it is not added");
}

#[test]
fn a_sub_session_with_no_line_shows_and_nothing_else_changes() {
    for view in View::ALL {
        let settings = Settings {
            only_open: true,
            subs_right: view,
            ..Settings::default()
        };
        let mut deck = Deck::new(garden(), settings);
        deck.state.saved.shown_subs.clear();
        for chat in &mut deck.state.chats {
            chat.window = chat.window.filter(|_| chat.id != "law");
        }
        deck.state.saved.not_needed = ["search".to_string()].into();
        deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
        deck.screen = Screen::sized(ThemeChoice::Dark, vec2(1463.0, 900.0));
        deck.settle();
        let saved = deck.state.saved.clone();
        // One whose chat is not in Fleet, and one the user hid from the list.
        for id in ["codes", "search"] {
            let own = Pick::Chat(id.to_string());
            let picks = crate::plugins::fleet::keys::picks(&deck.lines());
            assert!(!picks.contains(&own));
            let chat = deck.state.chats.iter().find(|chat| chat.id == id);
            let title = chat.expect("a sub-session").title.clone();
            jump(&mut deck);
            write(&mut deck, &title);
            assert_eq!(marked(&deck), id);
            deck.key(Key::Enter);
            let painted = deck.settle();
            assert_eq!(shown(&deck), Some(id));
            assert_eq!(deck.state.saved, saved);
            assert_eq!(deck.state.selected, Some(own));
            let at_right = |(text, at): &(String, egui::Rect)| {
                text.contains(short_name("Garden shop", &title).as_str())
                    && at.left() > 361.0
                    && at.top() > 80.0
            };
            let there = painted.rects.iter().any(at_right);
            assert!(there, "it stands under the title: {view:?}");
        }
    }
}

#[test]
fn ctrl_enter_opens_the_chat_and_shows_nothing() {
    let mut deck = deck();
    show(&mut deck, "a1");
    deck.requests();
    jump(&mut deck);
    write(&mut deck, "Chat b1");
    deck.key_with(Key::Enter, CTRL);
    assert!(!open(&deck));
    assert_eq!(windows_opened(&deck), 1);
    deck.settle();
    assert_eq!(shown(&deck), Some("a1"));
}

#[test]
fn enter_only_shows_it() {
    let mut deck = deck();
    deck.requests();
    jump(&mut deck);
    write(&mut deck, "Chat b1");
    deck.key(Key::Enter);
    deck.settle();
    assert_eq!(shown(&deck), Some("b1"));
    assert_eq!(windows_opened(&deck), 0, "the Enter was the box's alone");
}

#[test]
fn one_with_no_page_opens_and_the_box_says_so() {
    let mut deck = with_server();
    show(&mut deck, "a1");
    OPENED.with(|opened| opened.set(0));
    jump(&mut deck);
    let painted = write(&mut deck, "far away");
    assert!(painted.has(KEYS_SERVER) && !painted.has(KEYS));
    deck.key(Key::Enter);
    assert_eq!(OPENED.with(|opened| opened.get()), 1, "a terminal there");
    deck.settle();
    assert_eq!(shown(&deck), Some("a1"));
    jump(&mut deck);
    let painted = write(&mut deck, "last year");
    assert!(painted.has(KEYS_OPEN));
    deck.key(Key::Enter);
    deck.settle();
    assert!(!open(&deck));
    assert_eq!(shown(&deck), Some("a1"));
}

#[test]
fn a_hidden_right_part_shows_for_the_session() {
    let settings = Settings {
        right_part: false,
        ..Settings::default()
    };
    let mut deck = with(settings, 1463.0);
    jump(&mut deck);
    write(&mut deck, "Chat a2");
    deck.key(Key::Enter);
    assert_eq!(deck.clicked, [Click::RightPart]);
    deck.settings.right_part = true;
    deck.settle();
    assert_eq!(shown(&deck), Some("a2"));
}

#[test]
fn new_chats_come_in_while_it_is_open_and_no_row_moves() {
    let mut deck = deck();
    show(&mut deck, "a1");
    jump(&mut deck);
    deck.key(Key::ArrowDown);
    let (before, mark) = (listed(&deck), marked(&deck));
    let mut new = deck.state.chats[0].clone();
    new.id = "new".into();
    new.title = "Chat new".to_string();
    new.since = new.since.map(|since| since + 1000);
    deck.state.chats.push(new);
    // Now it is the last active one, too.
    deck.state.chats[0].since = deck.state.chats[0].since.map(|since| since + 9000);
    deck.settle();
    let after = listed(&deck);
    assert_eq!(after[..before.len()], before);
    assert_eq!(after.last().map(String::as_str), Some("new"));
    assert_eq!(marked(&deck), mark);
}

#[test]
fn every_agents_chats_are_found() {
    let mut deck = scene("parts", ThemeChoice::Dark, None);
    deck.settle();
    jump(&mut deck);
    let found = listed(&deck);
    for chat in &deck.state.chats {
        assert!(found.iter().any(|id| chat.id == *id), "{}", chat.title);
    }
}

#[test]
fn it_fits_a_narrow_window_and_no_text_is_too_small() {
    for (size, text) in [
        ([1463.0, 1598.0], 100),
        ([800.0, 700.0], 100),
        ([420.0, 320.0], 100),
        ([800.0, 700.0], 150),
    ] {
        let mut deck = scene("parts", ThemeChoice::Dark, Some(size));
        deck.settings.list_text = text;
        // Mini marks and the like behind the box have their own sizes.
        let behind = deck.settle().smallest;
        jump(&mut deck);
        let painted = deck.settle();
        let smallest = painted.smallest;
        assert!(smallest >= behind.min(11.99), "{size:?} {text}: {smallest}");
        let foot = painted
            .rects
            .iter()
            .find(|(text, _)| text.contains("Enter"));
        let (_, foot) = foot.expect("the keys");
        let window = egui::Rect::from_min_size(pos2(0.0, 0.0), size.into());
        assert!(window.contains_rect(*foot), "{size:?} {text}: {foot:?}");
    }
}

#[test]
fn scattered_letters_come_after_every_word_that_stands_there() {
    let mut deck = deck();
    let usual = deck.state.chats.iter_mut().find(|chat| chat.id == *"a1");
    usual.expect("a sample chat").title = "Spare invoices, new gate".to_string();
    let hidden = deck.state.chats.iter_mut().find(|chat| chat.id == *"h");
    hidden.expect("a sample chat").title = "Spring cleaning".to_string();
    jump(&mut deck);
    write(&mut deck, "spring");
    let found = listed(&deck);
    let place = |id: &str| found.iter().position(|one| one == id);
    let (scattered, whole) = (place("a1"), place("h"));
    assert!(whole.is_some() && whole < scattered, "{found:?}");
}

#[test]
fn the_letters_that_match_are_told() {
    use crate::plugins::fleet::overlay::lit;
    assert_eq!(lit("Fix the cache", "cache"), vec![8..13]);
    assert_eq!(lit("Fix the cache", "cache fix"), vec![8..13, 0..3]);
    assert!(lit("Fix the cache", "").is_empty());
    assert!(lit("Fix the cache", "zeta").is_empty());
}

/// Run by hand: `cargo test --release jump_cost -- --ignored --nocapture`.
#[test]
#[ignore]
fn jump_cost() {
    let mut deck = many();
    let one = deck.state.chats[0].clone();
    let more = (0..200).map(|at| Chat {
        id: format!("m{at}").into(),
        title: format!("Chat number {at} about something"),
        ..one.clone()
    });
    deck.state.chats = more.collect();
    deck.settle();
    let mut times = [0.0; 3];
    for _ in 0..50 {
        for (at, events) in [
            None,
            Some(vec![Event::Text("a".to_string())]),
            Some(Vec::new()),
        ]
        .into_iter()
        .enumerate()
        {
            let began = std::time::Instant::now();
            match events {
                None => jump(&mut deck),
                Some(events) => deck.frame(events),
            };
            times[at] += began.elapsed().as_secs_f64() * 1000.0 / 50.0;
        }
        deck.key(Key::Escape);
    }
    println!(
        "JUMP COST: opens {:.2}, a letter {:.2}, rests {:.2} ms",
        times[0], times[1], times[2]
    );
}

#[test]
fn an_archived_chat_is_found_once_and_only_while_it_is_not_among_the_chats() {
    use deck_engine::view::search::{from_archived, from_hidden};
    let mut deck = deck();
    let (now, state) = (deck.now, &mut deck.state);
    // One that a fork came from, one that is there again, one with no name.
    for (id, title) in [
        ("gone", "Where it began"),
        ("a1", "Chat a1"),
        ("none", ""),
        ("attic", "Chat of last year"),
    ] {
        state.archived.insert(id.to_string(), title.to_string());
    }
    let known = (&*state.family.attic, &state.archived);
    let found = from_archived(&state.chats, known, &state.saved, (now, DAY_MS));
    let mut ids: Vec<&str> = found.iter().map(|chat| chat.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["attic", "gone"]);
    assert!(found.iter().all(|chat| chat.away == Some(Away::Archived)));
    let hidden = from_hidden(&state.chats, &state.saved);
    let ids: Vec<&str> = hidden.iter().map(|chat| chat.id.as_str()).collect();
    assert_eq!(ids, ["h"]);
}

/// Forty chats in one project.
fn many() -> Deck {
    let mut deck = deck();
    let one = deck.state.chats[0].clone();
    let more = (0..40).map(|at| Chat {
        id: format!("m{at}").into(),
        title: format!("Many {at}"),
        since: one.since.map(|since| since - 1000 - at),
        ..one.clone()
    });
    deck.state.chats = more.collect();
    deck.build();
    deck.settle();
    deck
}
