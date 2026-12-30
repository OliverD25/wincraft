//! The folded lines: what is open when the box opens, the keys and the mouse
//! on them, and that all of it fits or can be scrolled to.

use std::collections::BTreeSet;

use super::*;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::servers;

const TALL: (f32, f32) = (1463.0, 1598.0);

fn list(deck: &Deck) -> &KeyList {
    deck.state.over.key_list().expect("the box is open")
}

/// "The page Roadmap · 7 keys".
fn line(place: Place) -> String {
    let rows = TABLE.iter().filter(|entry| entry.place == place);
    draw::folded(place, rows.count())
}

fn is_folded(painted: &Painted, place: Place) -> bool {
    painted.texts.contains(&line(place))
}

fn first_key(place: Place) -> &'static str {
    let mut rows = TABLE.iter().filter(|entry| entry.place == place);
    rows.next().expect("a key").does
}

/// The lines that fold, in the order the keys go over them.
const LINES: [Place; 13] = [
    Place::Subs,
    Place::Search,
    Place::Answer,
    Place::StatsPage,
    Place::TasksPage,
    Place::Task,
    Place::SessionsPage,
    Place::RoadmapPage,
    Place::TasksTab,
    Place::InboxTab,
    Place::ProjectsTab,
    Place::ServersTab,
    Place::StatsTab,
];

#[test]
fn only_the_keys_of_this_place_the_tabs_and_everywhere_are_open() {
    let mut deck = deck(TALL.0, TALL.1);
    let painted = deck.key(Key::F1);
    for place in LINES {
        assert!(is_folded(&painted, place), "{place:?}");
    }
    assert!(painted.has("The page Roadmap \u{b7} 7 keys"));
    assert!(painted.has("The tab Stats \u{b7} 1 key"));
    for place in [Place::List, Place::OpenTabs, Place::Everywhere] {
        assert!(!is_folded(&painted, place));
        assert!(painted.has(first_key(place)), "{place:?}");
    }
    assert!(!painted.has(first_key(Place::RoadmapPage)));
    assert!(painted.has("Ctrl+Alt+Q"), "the hotkeys have room");
}

/// Every place the keyboard can be in, with all hotkeys set.
#[test]
fn from_every_place_it_all_fits_when_it_opens() {
    let mut seen = BTreeSet::new();
    let mut check = |deck: &mut Deck, place: Place| {
        let one = |at: usize| {
            (
                format!("Fleet: a hotkey number {at}"),
                "Win+Alt+Shift+T".into(),
            )
        };
        deck.state.hotkeys = (0..7).map(one).collect();
        let painted = deck.key(Key::F1);
        assert_eq!(first(&painted), place.title());
        let list = list(deck);
        assert!(list.total <= list.shown, "{place:?}: {}", list.total);
        assert!(!list.is_folded(Place::Outside), "{place:?}");
        assert!(painted.has("number 6"), "{place:?}");
        seen.insert(place.title());
        deck.key(Key::Escape);
    };
    let mut lists = deck(TALL.0, TALL.1);
    lists.state.servers = servers::Deck::answered("rdekeylist", Vec::new());
    lists.settings.projects = true;
    lists.settle();
    for (tab, place) in [
        (Tab::Chats, Place::List),
        (Tab::Inbox, Place::InboxTab),
        (Tab::Tasks, Place::TasksTab),
        (Tab::Projects, Place::ProjectsTab),
        (Tab::Servers, Place::ServersTab),
        (Tab::Stats, Place::StatsTab),
    ] {
        lists.state.news.tab = tab;
        lists.settle();
        check(&mut lists, place);
    }
    lists.state.news.tab = Tab::Chats;
    lists.key_with(Key::F, CTRL);
    check(&mut lists, Place::Search);
    for (digit, page, place) in [
        (Key::Num2, Page::Tasks, Place::TasksPage),
        (Key::Num3, Page::Sessions, Place::SessionsPage),
        (Key::Num4, Page::Roadmap, Place::RoadmapPage),
    ] {
        let mut deck = scene("parts", ThemeChoice::Dark, Some([TALL.0, TALL.1]));
        deck.settle();
        deck.key_with(digit, CTRL);
        if page::on(&deck.state) != page {
            // The page is not there for this chat.
            deck.state.page.page = page;
            deck.state.page.focused = true;
        }
        deck.settle();
        check(&mut deck, place);
    }
    let mut stats = scene("parts", ThemeChoice::Dark, Some([TALL.0, TALL.1]));
    stats.settle();
    stats.key_with(Key::ArrowRight, CTRL);
    check(&mut stats, Place::StatsPage);
    let mut task = scene("parts", ThemeChoice::Dark, Some([TALL.0, TALL.1]));
    walked(&mut task, "task");
    check(&mut task, Place::Task);
    let mut subs = scene("parts", ThemeChoice::Dark, Some([TALL.0, TALL.1]));
    let mut chats = subs.state.chats.iter();
    let main = chats.find_map(|chat| chat.parent.clone());
    subs.state.selected = main.map(|main| Pick::Chat(main.to_string()));
    subs.settle();
    subs.key(Key::ArrowRight);
    check(&mut subs, Place::Subs);
    // The four others are never the place itself.
    assert_eq!(seen.len(), Place::ALL.len() - 4, "{seen:?}");
}

#[test]
fn the_keys_mark_a_line_and_fold_it() {
    let mut deck = deck(TALL.0, TALL.1);
    deck.key(Key::F1);
    let painted = deck.key(Key::Enter);
    assert!(is_folded(&painted, LINES[0]), "nothing is marked yet");
    for place in LINES {
        deck.key(Key::ArrowDown);
        assert!(list(&deck).folds.is_marked(place), "{place:?}");
    }
    deck.key(Key::ArrowDown);
    assert!(
        list(&deck).folds.is_marked(LINES[12]),
        "it stops at the end"
    );
    for _ in 0..5 {
        deck.key(Key::ArrowUp);
    }
    let place = Place::RoadmapPage;
    assert!(list(&deck).folds.is_marked(place));
    for (key, folded) in [
        (Key::ArrowRight, false),
        (Key::ArrowRight, false),
        (Key::ArrowLeft, true),
        (Key::ArrowLeft, true),
        (Key::Enter, false),
        (Key::Enter, true),
    ] {
        let painted = deck.key(key);
        assert_eq!(is_folded(&painted, place), folded, "{key:?}");
        assert_eq!(painted.has(first_key(place)), !folded);
        assert!(open(&deck));
    }
}

#[test]
fn a_click_on_a_line_unfolds_it_and_another_folds_it() {
    let mut deck = deck(TALL.0, TALL.1);
    let mut painted = deck.key(Key::F1);
    for folded in [false, true] {
        let title = groups(&painted).into_iter();
        let mut title = title.filter(|(title, _)| *title == Place::TasksTab.title());
        let at = title.next().expect("the line").1.center();
        deck.click(at);
        painted = deck.settle();
        assert_eq!(is_folded(&painted, Place::TasksTab), folded);
        assert!(open(&deck));
    }
    // An open group is no line: a click on it does nothing.
    deck.click(painted.at(Place::Everywhere.title()));
    let painted = deck.settle();
    assert!(open(&deck) && painted.has(first_key(Place::Everywhere)));
}

/// In a small window too: a group comes into view when it unfolds, and
/// scrolling shows each key.
#[test]
fn the_keyboard_alone_reaches_every_key() {
    for (width, height) in [TALL, (800.0, 700.0), (420.0, 420.0)] {
        let mut deck = deck(width, height);
        let mut hotkeys = deck.state.hotkeys.to_vec();
        hotkeys.push((switcher::LABEL.to_string(), "Alt+`".to_string()));
        deck.state.hotkeys = hotkeys.into();
        deck.key(Key::F1);
        let mut lines = LINES.to_vec();
        if list(&deck).folds.can_fold(Place::Outside) {
            lines.push(Place::Outside);
        }
        for place in lines {
            deck.key(Key::ArrowDown);
            deck.key(Key::ArrowRight);
            let list = list(&deck);
            assert!(!list.is_folded(place), "{place:?} at {width}");
            let (top, bottom) = draw::span(&list.items, place).expect("a group");
            let (from, to) = (list.scrolled, list.scrolled + list.shown);
            assert!(from <= top, "{place:?} at {width}: {from} {top}");
            assert!(bottom <= to + 0.1 || from == top, "{place:?} at {width}");
        }
        let window = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height));
        let mut seen = BTreeSet::new();
        let mut painted = deck.key(Key::Home);
        for _ in 0..60 {
            let all = painted.rects.iter();
            let all = all.filter(|(_, rect)| window.contains_rect(*rect));
            seen.extend(all.map(|(text, _)| text.replace('\n', " ")));
            painted = deck.key(Key::PageDown);
        }
        for entry in TABLE {
            assert!(seen.contains(entry.does), "{} at {width}", entry.does);
        }
        assert!(seen.contains("Open the list"), "the hotkeys");
    }
}

#[test]
fn the_arrows_scroll_on_where_there_is_no_more_line() {
    let mut deck = deck(420.0, 420.0);
    deck.key(Key::F1);
    deck.key(Key::ArrowDown);
    let at = list(&deck).scrolled;
    assert!(at > 0.0, "the first line came into view");
    deck.key(Key::ArrowUp);
    assert_eq!(list(&deck).scrolled, at - STEP);
    assert!(list(&deck).folds.is_marked(LINES[0]));
}

#[test]
fn a_search_shows_all_open_and_gives_the_folds_back() {
    let mut deck = deck(TALL.0, TALL.1);
    deck.key(Key::F1);
    deck.key(Key::ArrowDown);
    let before = deck.key(Key::Enter);
    assert!(before.has(KEYS));
    let found = deck.frame(vec![Event::Text("read files".into())]);
    assert!(found.has(KEYS_TYPED) && !found.has(KEYS));
    assert_eq!(first(&found), Place::RoadmapPage.title());
    assert!(found.has("Read the files again"));
    assert!(!LINES.iter().any(|place| is_folded(&found, *place)));
    // Left and Right move in the text then, and Enter folds nothing.
    deck.key(Key::ArrowLeft);
    let found = deck.key(Key::Enter);
    assert!(found.has("Read the files again"));
    deck.key_with(Key::A, CTRL);
    deck.key(Key::Backspace);
    let after = deck.settle();
    assert!(after.has(KEYS));
    let texts = |painted: &Painted| painted.texts.iter().cloned().collect::<BTreeSet<_>>();
    assert_eq!(texts(&after), texts(&before));
}

#[test]
fn each_opening_starts_folded() {
    let mut deck = deck(TALL.0, TALL.1);
    let before = deck.key(Key::F1).texts;
    for _ in 0..3 {
        deck.key(Key::ArrowDown);
        deck.key(Key::Enter);
    }
    deck.key(Key::Escape);
    assert_eq!(deck.key(Key::F1).texts, before);
}

#[test]
fn an_unfolded_group_moves_only_what_is_below_it() {
    let mut deck = deck(TALL.0, TALL.1);
    let mut before = groups(&deck.key(Key::F1));
    for place in LINES {
        deck.key(Key::ArrowDown);
        let after = groups(&deck.key(Key::Enter));
        let line = |all: &[(&str, Rect)]| {
            let found = all.iter().find(|(title, _)| *title == place.title());
            found.expect("the line").1
        };
        let (was, is) = (line(&before), line(&after));
        assert_eq!(was.left(), is.left());
        for ((title, old), (_, new)) in before.iter().zip(&after) {
            assert_eq!(old.left(), new.left(), "{title} keeps its column");
            // An open group's title starts further left than a folded one's.
            let beside = (old.left() - was.left()).abs() > 20.0;
            if beside || old.top() < was.top() {
                assert_eq!(old.top(), new.top(), "{title} by {place:?}");
            }
        }
        // Folded again, all is where it was.
        before = groups(&deck.key(Key::Enter));
    }
}

#[test]
fn the_hotkeys_fold_only_where_they_have_no_room() {
    for (size, folded) in [
        (TALL, false),
        ((800.0, 700.0), true),
        ((1463.0, 700.0), true),
    ] {
        let mut deck = deck(size.0, size.1);
        deck.key(Key::F1);
        assert_eq!(list(&deck).is_folded(Place::Outside), folded, "{size:?}");
        let end = deck.key(Key::End);
        assert!(end.has(Place::Outside.title()));
    }
}
