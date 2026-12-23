//! The sub-sessions that are not in Fleet: the lines in the list and the
//! page Sessions, by mouse and by keys, on the invented chats of the
//! design's section 32. Which chats they are is tested in
//! `deck_engine::list::outside` and `deck_engine::list::kin`. The tests run
//! as WinCraft, which says "WinCraft Chats" where the Fleet app says "Fleet".

use std::sync::Arc;

use deck_engine::chats::ChatRecord;
use deck_engine::list::outside::is_sub;
use egui::{Key, Modifiers};

use super::deck::Deck;
use super::screen::Screen;
use super::*;
use crate::core::claude_windows;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::family::{self, Stop};
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{demo, rows, MarkStyle, Settings};

const HOUR: u64 = 60 * MIN;

fn named(id: &str, title: &str, text: &str, ago: u64) -> Chat {
    Chat {
        title: title.into(),
        text: Some(format!("Last: {text}")),
        since: Some(NOW - ago),
        branch: None,
        ..chat(id, Some(r"E:\code\Garden"), 1)
    }
}

fn open(at: isize, chat: Chat) -> Chat {
    Chat {
        window: Some(at.into()),
        ..chat
    }
}

fn from(parent: &str, chat: Chat) -> Chat {
    Chat {
        parent: Some(parent.into()),
        ..chat
    }
}

fn other(chat: Chat) -> Chat {
    Chat {
        folder: Some(r"E:\code\Other".into()),
        ..chat
    }
}

/// The chats of the drawing.
pub(super) fn garden() -> Vec<Chat> {
    let mut shop = named("shop", "Garden shop", "", 4 * MIN);
    shop.mark = Mark::Working;
    shop.text = Some("Merging the photo page".into());
    let design = named(
        "design",
        "Garden shop design",
        "The new icons are on the page.",
        13 * HOUR,
    );
    let mut feed = named(
        "feed",
        "Fix the feed import",
        "The feed import works again.",
        2 * HOUR,
    );
    feed.mark = Mark::DoneNotSeen;
    let search = named(
        "search",
        "Try a new search",
        "Two ways are compared.",
        26 * HOUR,
    );
    let price = named(
        "price",
        "Price check",
        "It asked which shop to take first.",
        6 * DAY_MS,
    );
    let texts = named(
        "texts",
        "Shop texts in English",
        "Twelve texts are ready to read.",
        4 * DAY_MS,
    );
    let law = named(
        "law",
        "Law library",
        "Search answers in 0.4 s now.",
        8 * HOUR,
    );
    let codes = named(
        "codes",
        "Old court codes",
        "The table is ready to merge.",
        9 * DAY_MS,
    );
    let desk = named(
        "desk",
        "News desk",
        "The agents wait for the morning.",
        6 * HOUR,
    );
    let power = named(
        "power",
        "Power alerts",
        "The night run is done.",
        5 * DAY_MS,
    );
    vec![
        open(1, shop),
        open(2, from("shop", design)),
        from("shop", feed),
        from("shop", search),
        from("shop", price),
        texts,
        open(3, other(law)),
        other(from("law", codes)),
        open(4, other(desk)),
        open(5, other(power)),
        from(
            "shop",
            named("draft", "First draft", "It is done.", 2 * DAY_MS),
        ),
        from(
            "shop",
            named("trial", "Trial page", "It is done.", 2 * DAY_MS),
        ),
    ]
}

/// The list with the drawing's chats, two of them marked "Not needed", and
/// the page of the main chat beside it.
pub(super) fn drawn(size: [f32; 2], right_part: bool) -> Deck {
    let settings = Settings {
        only_open: true,
        mark: MarkStyle::ShapesAndWords,
        right_part,
        ..Settings::default()
    };
    let mut deck = Deck::new(garden(), settings);
    let (_, engine, _) = demo::picture("parts", NOW);
    deck.state.page.engine = Some(engine);
    let archived = (0..11).map(|at| {
        let record = ChatRecord {
            id: format!("old{at}").as_str().into(),
            title: format!("Garden plan {at}"),
            parent: Some("shop".into()),
            archived: true,
            last_activity: Some(NOW - (20 + at) * DAY_MS),
            ..ChatRecord::default()
        };
        (format!("old{at}"), record)
    });
    deck.state.family.attic = Arc::new(archived.collect());
    deck.state.family.started = ["feed", "price"].map(String::from).into();
    deck.state.saved.not_needed = ["draft", "trial"].map(String::from).into();
    deck.state.selected = Some(Pick::Chat("shop".into()));
    deck.screen = Screen::sized(ThemeChoice::Dark, size.into());
    deck.settle();
    deck
}

fn list() -> Deck {
    drawn([456.0, 900.0], false)
}

/// The two parts with the keyboard on the page Sessions.
fn page() -> Deck {
    let mut deck = drawn([1463.0, 1598.0], true);
    deck.key_with(Key::Num3, Modifiers::COMMAND);
    deck.settle();
    deck
}

fn at(deck: &Deck) -> Option<&str> {
    match &deck.state.family.at {
        Some(Stop::Chat(id)) => Some(id),
        _ => None,
    }
}

fn sub(id: &str, forgotten: bool) -> Pick {
    Pick::Sub {
        id: id.into(),
        forgotten,
    }
}

#[test]
fn the_line_opens_by_a_click_and_add_puts_the_chat_into_the_list() {
    let mut deck = list();
    let painted = deck.settle();
    assert!(painted.has("1 quiet for 6 days"), "{:?}", painted.texts);
    assert!(painted.has("1 more, not in WinCraft Chats"));
    assert!(!painted.has("Fix the feed import"), "folded at first");
    let counts = deck.state.cache.counts.clone();
    deck.click(painted.at("3 more, not in WinCraft Chats"));
    assert!(deck.state.saved.outside_open.contains("shop"));
    let painted = deck.settle();
    for words in [
        "Done \u{b7} The feed import works again.",
        "Idle \u{b7} Two ways are compared.",
        "Add",
    ] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    assert_eq!(deck.state.cache.counts, counts, "they count nowhere");
    assert!(deck.state.waits.lines.is_empty(), "nor on Waits for you");

    deck.click(painted.at("Fix the feed import"));
    assert_eq!(deck.state.selected, Some(sub("feed", false)));
    assert!(deck.state.saved.kept.is_empty(), "a click only picks it");
    deck.click(painted.at("Add"));
    assert!(deck.state.saved.kept.contains_key("feed"));
    assert_eq!(deck.state.selected, Some(Pick::Chat("feed".into())));
    let painted = deck.settle();
    assert!(painted.has("2 more, not in WinCraft Chats"));
    assert_ne!(deck.state.cache.counts, counts, "now it counts");
    assert_eq!(deck.state.waits.lines.len(), 1);
}

#[test]
fn the_keys_fold_the_line_and_add_a_chat() {
    let mut deck = list();
    deck.state.selected = Some(Pick::Chat("design".into()));
    deck.key(Key::ArrowDown);
    let line = Pick::Outside("shop".into());
    assert_eq!(deck.state.selected, Some(line.clone()));
    for (key, open) in [
        (Key::ArrowRight, true),
        (Key::ArrowLeft, false),
        (Key::Space, true),
        (Key::Enter, false),
        (Key::Enter, true),
    ] {
        deck.key(key);
        assert_eq!(!deck.state.saved.outside_open.is_empty(), open, "{key:?}");
    }
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(sub("feed", false)));
    deck.key(Key::ArrowDown);
    deck.key(Key::K);
    assert_eq!(deck.state.selected, Some(Pick::Chat("search".into())));
    assert_eq!(deck.state.saved.kept.keys().collect::<Vec<_>>(), ["search"]);
    deck.state.selected = Some(sub("price", false));
    deck.key(Key::Enter);
    assert_eq!(deck.state.saved.kept.len(), 2);
}

#[test]
fn the_menu_of_a_row_marks_it_not_needed() {
    let mut deck = list();
    deck.state.saved.outside_open = ["shop".to_string()].into();
    let row = deck.settle().at("Price check");
    let painted = deck.right_click(row);
    for words in ["Open", "Always keep", "Not needed", "Copy the name"] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    deck.click(painted.at("Not needed"));
    assert!(deck.state.saved.not_needed.contains("price"));
    let painted = deck.settle();
    assert!(
        painted.has("2 more, not in WinCraft Chats"),
        "{:?}",
        painted.texts
    );
    assert!(painted.has("1 forgotten sub-session"));
}

#[test]
fn the_forgotten_ones_stand_at_the_end_with_their_main_chat() {
    let mut deck = list();
    let painted = deck.settle();
    let line = painted.at("2 forgotten sub-sessions");
    assert!(line.y < painted.at("Add a chat\u{2026}").y);
    assert!(line.y > painted.at("Power alerts").y);
    assert!(painted.has("quiet for 3 days or more"));
    deck.click(line);
    let painted = deck.settle();
    for words in [
        "From Garden shop \u{b7} It asked which shop to take first.",
        "From Law library \u{b7} The table is ready to merge.",
    ] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(sub("price", true)));
    deck.key(Key::ArrowDown);
    deck.key(Key::Enter);
    assert!(deck.state.saved.kept.contains_key("codes"));
    assert!(deck.settle().has("1 forgotten sub-session"));
}

#[test]
fn every_style_of_the_rows_draws_the_lines() {
    for (one_line, text, lines) in [
        (false, true, true),
        (true, true, true),
        (false, false, false),
    ] {
        for (width, percent) in [(300.0, 100), (456.0, 150), (900.0, 100)] {
            let mut deck = drawn([width, 1200.0], false);
            deck.settings.one_line = one_line;
            deck.settings.text = text;
            deck.settings.list_text = percent;
            deck.state.saved.outside_open = ["shop".to_string()].into();
            deck.state.saved.forgotten_open = true;
            let painted = deck.settle();
            let clashes = painted.clashes();
            assert!(clashes.is_empty(), "{one_line} {width}: {clashes:?}");
            assert!(painted.has("Fix the"), "{:?}", painted.texts);
            assert!(lines || !painted.has("Two ways"));
        }
    }
    let two = Settings::default().two_lines();
    assert!(two);
    let lines = list().lines();
    let line = lines.iter().find(|line| matches!(line, Line::Outside(_)));
    assert_eq!(rows::height(line.expect("the line"), false, two), 24.0);
}

#[test]
fn mini_mode_shows_none_of_them() {
    let mut deck = list();
    deck.state.saved.outside_open = ["shop".to_string()].into();
    deck.settle();
    let items = |deck: &Deck| {
        let lines = deck.lines();
        crate::plugins::fleet::mini::items(&lines).len()
    };
    let with = items(&deck);
    deck.state
        .chats
        .retain(|chat| chat.window.is_some() || !is_sub(chat));
    deck.state.cache = Default::default();
    deck.settle();
    assert_eq!(items(&deck), with);
}

#[test]
fn a_search_finds_a_sub_session_and_arrows_reach_it() {
    let mut deck = list();
    deck.state.find.open = true;
    deck.state.find.text = "feed import".into();
    let painted = deck.settle();
    assert!(painted.has("Garden shop"), "{:?}", painted.texts);
    assert!(painted.has("Fix the"));
    assert!(!painted.has("Price check") && !painted.has("Law library"));
    assert!(!deck.state.saved.outside_open.contains("shop"));
}

#[test]
fn they_give_no_news_and_their_words_are_read_while_they_show() {
    let mut deck = list();
    family::leave_out(&mut deck.state, true);
    let mut out: Vec<_> = deck.state.family.left_out.iter().cloned().collect();
    out.sort();
    assert_eq!(out, ["codes", "draft", "feed", "price", "search", "trial"]);
    family::leave_out(&mut deck.state, false);
    assert!(deck.state.family.left_out.is_empty(), "all are in the list");

    let read = |deck: &Deck, id: &str| {
        family::read_words(&deck.state, deck.settings.mini);
        claude_windows::is_row(id)
    };
    assert!(!read(&deck, "search"));
    deck.state.saved.outside_open = ["shop".to_string()].into();
    deck.settle();
    assert!(read(&deck, "search"));
    deck.state.saved.outside_open.clear();
    deck.settle();
    assert!(!read(&deck, "search"));
    claude_windows::set_rows(Default::default());
}

#[test]
fn the_page_shows_the_family_part_by_part() {
    let mut deck = page();
    let painted = deck.settle();
    for words in [
        "Sessions",
        "Not in WinCraft Chats",
        "3 that this chat started or that were forked from it",
        "Started by this chat \u{b7} The feed import works again.",
        "Fork \u{b7} Two ways are compared.",
        "In WinCraft Chats",
        "Same project folder, no link to this chat",
        "1 \u{b7} it may belong here",
        "Opened by you \u{b7} Twelve texts are ready to read.",
        "11 archived",
        "2 marked \"Not needed\"",
        "Keys: \u{2191} \u{2193} pick a session",
    ] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    assert_eq!(at(&deck), Some("feed"));
}

#[test]
fn the_pages_keys_pick_add_mark_and_take_back() {
    let mut deck = page();
    deck.key(Key::N);
    assert!(deck.state.saved.not_needed.contains("feed"));
    let painted = deck.settle();
    assert!(
        painted.has("Take back"),
        "the row stays: {:?}",
        painted.texts
    );
    assert_eq!(at(&deck), Some("feed"));
    deck.key(Key::N);
    assert!(!deck.state.saved.not_needed.contains("feed"));
    deck.key(Key::N);
    deck.key(Key::ArrowDown);
    deck.settle();
    assert_eq!(at(&deck), Some("search"));
    let painted = deck.settle();
    assert!(!painted.has("Take back"), "it went to the folded part");
    assert!(painted.has("3 marked \"Not needed\""));
    deck.key(Key::A);
    assert!(deck.state.saved.kept.contains_key("search"));
    deck.settle();
    deck.key(Key::A);
    assert_eq!(deck.state.saved.kept.len(), 1, "it is in the list already");

    deck.key(Key::End);
    assert_eq!(deck.state.family.at, Some(Stop::NotNeeded));
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(painted.has("First draft"), "{:?}", painted.texts);
    deck.key(Key::ArrowDown);
    deck.key(Key::N);
    assert_eq!(deck.state.saved.not_needed.len(), 2);
}

#[test]
fn enter_opens_the_picked_session() {
    let mut deck = page();
    deck.requests();
    deck.state.family.at = Some(Stop::Chat("design".into()));
    deck.key(Key::Enter);
    let asked = deck.requests();
    let opened = asked.iter().any(|request| {
        let action = ArrangeAction::Activate(2);
        matches!(request, HostRequest::Arrange { action: it, .. } if *it == action)
    });
    assert!(opened, "its own window comes to the front");
}

#[test]
fn the_buttons_do_the_same_as_the_keys() {
    let mut deck = page();
    let painted = deck.settle();
    let row = painted.at("Price check").y + 9.0;
    let button = |painted: &super::screen::Painted, name: &str| {
        let mut all = painted.rects.iter().filter(|(text, _)| text == name);
        all.find(|(_, rect)| (rect.center().y - row).abs() < 4.0)
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("no {name} in the row"))
    };
    deck.click(button(&painted, "Not needed"));
    assert!(deck.state.saved.not_needed.contains("price"));
    let painted = deck.settle();
    deck.click(button(&painted, "Take back"));
    assert!(!deck.state.saved.not_needed.contains("price"));
    let painted = deck.settle();
    deck.click(button(&painted, "Add to WinCraft Chats"));
    assert!(deck.state.saved.kept.contains_key("price"));
}

#[test]
fn a_picked_sub_session_shows_the_family_of_its_main_chat() {
    let mut deck = page();
    deck.state.selected = Some(sub("search", false));
    let painted = deck.settle();
    for words in [
        "Main chat",
        "3 that the main chat started or that were forked from it",
        "This chat \u{b7} Fork \u{b7} Two ways are compared.",
        "Started by the main chat \u{b7} The feed import works again.",
    ] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    assert_eq!(at(&deck), Some("search"));
}

#[test]
fn a_chat_with_nobody_has_no_tab_and_ctrl_3_does_nothing() {
    let mut deck = page();
    assert_eq!(deck.state.page.page, Page::Sessions);
    let mut alone = named("alone", "Alone", "It is done.", HOUR);
    alone.folder = Some(r"E:\code\Alone".into());
    deck.state.chats.push(open(9, alone));
    deck.state.saved = arrange(&deck.state.saved, &deck.state.chats, NOW, DAY_MS);
    deck.state.selected = Some(Pick::Chat("alone".into()));
    let painted = deck.settle();
    assert!(!painted.has("Sessions"), "{:?}", painted.texts);
    assert!(!painted.has("Keys: \u{2191}"));
    deck.state.page.page = Page::Stats;
    deck.state.page.focused = false;
    deck.key_with(Key::Num3, Modifiers::COMMAND);
    assert_eq!(deck.state.page.page, Page::Stats);
    deck.state.selected = Some(Pick::Chat("shop".into()));
    deck.settle();
    deck.key_with(Key::Num3, Modifiers::COMMAND);
    assert_eq!(deck.state.page.page, Page::Sessions);
    assert!(deck.state.page.focused);
    deck.key_with(Key::Num3, Modifiers::COMMAND);
    assert_eq!(deck.state.page.page, Page::Stats, "it goes back");
}

#[test]
fn a_narrow_page_puts_the_buttons_under_the_words() {
    for size in [[1000.0, 900.0], [800.0, 900.0], [1463.0, 500.0]] {
        let mut deck = drawn(size, true);
        deck.key_with(Key::Num3, Modifiers::COMMAND);
        let painted = deck.settle();
        assert!(
            painted.has("Add to WinCraft Chats"),
            "{size:?}: {:?}",
            painted.texts
        );
        assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    }
}

#[test]
fn large_text_in_the_narrowest_page_keeps_every_button_inside() {
    for percent in [150, 200] {
        let mut deck = drawn([800.0, 1600.0], true);
        deck.settings.page_text = percent;
        deck.key_with(Key::Num3, Modifiers::COMMAND);
        let painted = deck.settle();
        assert!(painted.has("Not needed") && painted.has("Open"));
        let names = ["Add to WinCraft Chats", "Open", "Not needed"];
        for (text, at) in &painted.rects {
            let inside = at.right() <= 800.0;
            assert!(
                inside || !names.contains(&text.as_str()),
                "{percent}%: {text} {at:?}"
            );
        }
        assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    }
}

/// All four pages at once: the names of the pages stay inside the part, one
/// after the other, also with large text in the narrowest part.
#[test]
fn four_page_names_fit_at_every_width_and_text_size() {
    let names = ["Stats", "Tasks", "Sessions", "Roadmap"];
    for (width, percent) in [(1463.0, 100), (800.0, 100), (800.0, 150), (800.0, 200)] {
        let mut deck = drawn([width, 900.0], true);
        let (_, roadmap) = demo::roadmap::loaded(NOW);
        let page = &mut deck.state.page;
        page.roadmap.set(r"E:\code\Garden", Some(roadmap));
        deck.settings.page_text = percent;
        deck.settle();
        let painted = deck.settle();
        let row = names.map(|name| {
            let mut there = painted.rects.iter();
            let found = there.find(|(text, at)| text == name && at.left() > 361.0);
            found
                .unwrap_or_else(|| panic!("{name} at {width} and {percent}%"))
                .1
        });
        let note = format!("{width} and {percent}%: {row:?}");
        assert!(
            row.windows(2).all(|two| two[0].right() < two[1].left()),
            "{note}"
        );
        assert!(row[3].right() <= width, "{note}");
        for (at, page) in [Page::Stats, Page::Tasks, Page::Sessions, Page::Roadmap]
            .into_iter()
            .enumerate()
            .rev()
        {
            deck.click(row[at].center());
            assert_eq!(deck.state.page.page, page, "{note}");
        }
    }
}

#[test]
fn left_and_right_go_through_all_four_pages() {
    let mut deck = page();
    let (_, roadmap) = demo::roadmap::loaded(NOW);
    let page = &mut deck.state.page;
    page.roadmap.set(r"E:\code\Garden", Some(roadmap));
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.page.page, Page::Roadmap);
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.page.page, Page::Roadmap, "the last one");
    deck.key(Key::ArrowLeft);
    assert_eq!(deck.state.page.page, Page::Sessions);
    deck.key(Key::ArrowLeft);
    assert_eq!(deck.state.page.page, Page::Tasks);
}
