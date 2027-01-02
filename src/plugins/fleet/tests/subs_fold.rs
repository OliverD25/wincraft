//! The arrow that folds the sub-sessions of a chat, in the list and at the
//! right: by mouse and by Space, and that no sub-session gets lost by it.
//! Which lines go is tested in `deck_engine::list::tests::folded`.

use egui::{pos2, Event, Key, Modifiers, PointerButton, Pos2, Rect};

use deck_engine::list::folded::Folds;

use super::deck::Deck;
use super::screen::Painted;
use super::subs::{deck_of, in_block, mark, picked, row_at};
use super::subs_views::{healthy, many, pages, with, LARGER, SIZE};
use super::*;
use crate::core::ui_bridge::HostRequest;
use crate::plugins::fleet::select::open_pick;
use crate::plugins::fleet::subs::view::{Side, View};
use crate::plugins::fleet::subs::{self, fold};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{rows, store};

/// The shop is picked; it has six sub-sessions: one asks, one has a reply
/// nobody saw. The law chat has one.
pub(super) fn deck(list: View, right: View) -> Deck {
    deck_of(SIZE, with(list, right))
}

pub(super) fn folds(deck: &Deck, main: &str) -> (bool, bool) {
    let folds = Folds::of(&deck.state.saved, main);
    (folds.list, folds.right)
}

/// Where the list ends.
pub(super) fn edge(deck: &Deck) -> f32 {
    deck.state.parts.rows().right()
}

/// The text's place in the list.
pub(super) fn left(deck: &Deck, painted: &Painted, words: &str) -> Rect {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, at)| text.contains(words) && at.left() < edge(deck));
    let found = found.unwrap_or_else(|| panic!("{words}: {:?}", painted.texts));
    found.1
}

/// The arrow before a chat in the list.
pub(super) fn arrow(deck: &Deck, painted: &Painted, name: &str) -> Pos2 {
    pos2(17.0, left(deck, painted, name).center().y)
}

/// The mouse goes where no tooltip comes, and the texts are in order.
pub(super) fn in_order(deck: &mut Deck, what: &str) -> Painted {
    let below = pos2(20.0, SIZE[1] - 5.0);
    deck.frame(vec![Event::PointerMoved(below)]);
    let painted = deck.rest(below, 3);
    healthy(&painted, what);
    painted
}

/// The arrow at the right, level with these words of the first line.
fn arrow_at_right(deck: &Deck, painted: &Painted, words: &str) -> Pos2 {
    let line = row_at(deck, painted, words).center().y;
    pos2(edge(deck) + 1.0 + 10.0 * LARGER, line)
}

pub(super) fn lines_under(deck: &Deck, main: &str) -> usize {
    let lines = deck.lines();
    let at = lines
        .iter()
        .position(|line| matches!(line, Line::Chat(row) if row.chat.id == *main));
    let rest = lines[at.expect("the chat") + 1..].iter();
    rest.take_while(|line| match line {
        Line::Chat(row) => row.depth > 0,
        line => matches!(line, Line::HiddenSubs(_)),
    })
    .count()
}

pub(super) fn select(deck: &mut Deck, id: &str) {
    deck.state.selected = Some(Pick::Chat(id.into()));
    deck.settle();
}

#[test]
fn the_arrow_in_the_list_folds_one_chat_in_every_view_and_only_there() {
    for view in View::ALL {
        let mut deck = deck(view, View::Buttons);
        select(&mut deck, "desk");
        let painted = deck.settle();
        let (shop, next) = (
            left(&deck, &painted, "Garden shop"),
            left(&deck, &painted, "News desk"),
        );
        deck.click(arrow(&deck, &painted, "Garden shop"));
        let painted = in_order(&mut deck, view.label());
        assert_eq!(folds(&deck, "shop"), (true, false), "{view:?}");
        assert_eq!(folds(&deck, "law"), (false, false), "each chat on its own");
        assert_eq!(
            (lines_under(&deck, "shop"), lines_under(&deck, "law")),
            (0, 1)
        );
        assert_eq!(left(&deck, &painted, "Garden shop"), shop, "the name stays");
        assert!(left(&deck, &painted, "News desk").top() < next.top());
        assert_eq!(picked(&deck), "desk", "a click only folds");
        assert!(deck.requests().iter().all(is_no_open));
        deck.click(arrow(&deck, &painted, "Garden shop"));
        assert_eq!(folds(&deck, "shop"), (false, false));
        assert_eq!(lines_under(&deck, "shop"), 6);
        let painted = deck.settle();
        assert_eq!(left(&deck, &painted, "News desk"), next);
    }
}

fn is_no_open(request: &HostRequest) -> bool {
    !matches!(request, HostRequest::Arrange { .. })
}

#[test]
fn two_clicks_on_the_arrow_open_nothing_and_a_drag_on_it_starts_none() {
    let mut deck = deck(View::One, View::Buttons);
    for chat in &mut deck.state.chats {
        chat.window = Some(77.into());
    }
    deck.state.cache.built = None;
    select(&mut deck, "desk");
    deck.requests();
    let painted = deck.settle();
    let at = arrow(&deck, &painted, "Garden shop");
    let press = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    deck.frame(vec![Event::PointerMoved(at)]);
    for _ in 0..2 {
        deck.frame(vec![press(at, true), press(at, false)]);
    }
    deck.settle();
    assert_eq!(folds(&deck, "shop"), (false, false), "folded and back");
    assert_eq!(picked(&deck), "desk");
    assert!(deck.requests().iter().all(is_no_open));
    deck.frame(vec![press(at, true)]);
    for step in 1..=6 {
        deck.frame(vec![Event::PointerMoved(
            at + egui::vec2(0.0, 20.0 * step as f32),
        )]);
        assert_eq!(deck.state.drag, None);
    }
    deck.frame(vec![press(at + egui::vec2(0.0, 120.0), false)]);
    assert_eq!(picked(&deck), "desk");
}

#[test]
fn the_names_line_up_and_the_arrow_is_free_of_the_badge_and_the_mark() {
    let mut deck = deck(View::One, View::Buttons);
    let painted = deck.settle();
    let shop = left(&deck, &painted, "Garden shop");
    assert_eq!(
        shop.left(),
        left(&deck, &painted, "News desk").left(),
        "no arrow"
    );
    assert_eq!(shop.left(), left(&deck, &painted, "Law library").left());
    let row = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(400.0, rows::ROW));
    for badge in [
        None,
        Some(crate::plugins::fleet::favorites::Badge::Number(0)),
    ] {
        let line = ChatLine {
            badge,
            ..ChatLine::of(chat("a", None, 1))
        };
        let (hit, at) = (rows::arrow_hit(row, &line), rows::arrow_at(row, &line));
        assert!(hit.width() >= 20.0 && hit.height() >= 20.0, "{hit:?}");
        let arrow = Rect::from_min_size(at, egui::vec2(rows::CHEVRON, rows::CHEVRON));
        assert!(hit.contains_rect(arrow));
        if badge.is_some() {
            let badge = crate::plugins::fleet::favorites::draw::badge_rect(row);
            assert!(!badge.intersects(arrow) && badge.right() <= hit.left());
        }
    }
    // A favorite folds by its arrow, beside its number.
    deck.settings.favorites = vec!["shop".into()];
    deck.settle();
    let painted = deck.settle();
    let at = arrow(&deck, &painted, "Garden shop") + egui::vec2(23.0, 0.0);
    deck.click(at);
    in_order(&mut deck, "a favorite");
    assert_eq!(folds(&deck, "shop"), (true, false));
}

#[test]
fn the_arrow_at_the_right_folds_that_side_in_every_view() {
    for view in View::ALL {
        for count in [2, 25] {
            let mut deck = many(count, View::One, view);
            let heading = format!("Sub-sessions {count}");
            let painted = deck.settle();
            let first = match view {
                View::Buttons => "Payment test",
                _ => heading.as_str(),
            };
            let open = pages(&painted);
            let at = arrow_at_right(&deck, &painted, first);
            deck.click(at);
            let painted = in_order(&mut deck, view.label());
            assert_eq!(folds(&deck, "shop"), (false, true), "{view:?}");
            assert!(in_block(&deck, &painted, &heading).is_some());
            assert!(in_block(&deck, &painted, "Payment test").is_none());
            let one_line = view == View::Buttons && count == 2;
            assert_eq!(pages(&painted) < open, !one_line, "{view:?} {count}");
            assert!(pages(&painted) <= open);
            assert_eq!(lines_under(&deck, "shop"), count, "the list stays");
            assert_eq!(picked(&deck), "shop");
            // The words fold too, and the view icons are still there.
            let icon = pos2(
                SIZE[0] - (84.0 - 36.0) * LARGER,
                row_at(&deck, &painted, &heading).center().y,
            );
            deck.click(icon);
            assert_eq!(deck.settings.subs_right, View::One);
            assert_eq!(folds(&deck, "shop"), (false, true));
            let painted = deck.settle();
            deck.click(row_at(&deck, &painted, &heading).center());
            assert_eq!(folds(&deck, "shop"), (false, false));
            let painted = deck.settle();
            row_at(&deck, &painted, "Payment test");
        }
    }
}

#[test]
fn space_folds_the_side_that_has_the_keyboard() {
    let mut deck = deck(View::One, View::Buttons);
    deck.key(Key::Space);
    assert_eq!(folds(&deck, "shop"), (true, false));
    assert_eq!(picked(&deck), "shop");
    deck.key(Key::Space);
    assert_eq!(folds(&deck, "shop"), (false, false));
    // On a sub-session its chat folds and is picked.
    select(&mut deck, "price");
    deck.key(Key::Space);
    assert_eq!(
        (folds(&deck, "shop"), picked(&deck)),
        ((true, false), "shop")
    );
    deck.key(Key::Space);
    // At the right that side, and the keyboard goes back.
    deck.key(Key::ArrowRight);
    assert!(subs::has_keys(&deck.state));
    deck.key(Key::Space);
    assert_eq!(
        (folds(&deck, "shop"), picked(&deck)),
        ((false, true), "shop")
    );
    assert!(!subs::has_keys(&deck.state) && !deck.state.page.focused);
    // The key → opens it again and goes in.
    deck.key(Key::ArrowRight);
    deck.settle();
    assert_eq!(folds(&deck, "shop"), (false, false));
    assert!(subs::has_keys(&deck.state));
    assert_ne!(picked(&deck), "shop");
}

#[test]
fn space_on_a_chat_with_none_does_nothing_and_a_held_key_counts_once() {
    let mut deck = deck(View::One, View::Buttons);
    select(&mut deck, "desk");
    let before = deck.state.saved.clone();
    deck.key(Key::Space);
    assert_eq!(deck.state.saved, before);
    select(&mut deck, "shop");
    let held = |repeat| Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers: Modifiers::NONE,
    };
    deck.frame(vec![held(false)]);
    for _ in 0..3 {
        deck.frame(vec![held(true)]);
    }
    assert_eq!(folds(&deck, "shop"), (true, false));
}

#[test]
fn space_is_a_letter_in_a_search_and_in_a_note() {
    let mut deck = deck(View::One, View::Buttons);
    deck.key(Key::N);
    deck.settle();
    assert!(deck.state.noting.is_some());
    deck.frame(vec![Event::Text("a".into())]);
    deck.key(Key::Space);
    assert!(deck.state.noting.is_some());
    assert_eq!(folds(&deck, "shop"), (false, false));
    deck.key(Key::Escape);
    deck.settle();
    deck.key_with(Key::F, Modifiers::COMMAND);
    deck.frame(vec![Event::Text("garden".into())]);
    deck.settle();
    assert_eq!(picked(&deck), "shop");
    deck.key(Key::Space);
    assert!(deck.state.find.open);
    assert_eq!(folds(&deck, "shop"), (false, false));
}

#[test]
fn space_on_a_group_and_on_the_hidden_line_does_what_it_did() {
    let mut deck = deck(View::One, View::Buttons);
    deck.state.saved.not_needed = ["price".to_string()].into();
    deck.state.selected = Some(Pick::HiddenSubs("shop".into()));
    deck.settle();
    deck.key(Key::Space);
    assert!(deck.state.saved.not_needed.is_empty());
    assert_eq!(folds(&deck, "shop"), (false, false));
    let group = deck.state.saved.groups[0].id.clone();
    deck.state.selected = Some(Pick::Group(group.clone()));
    deck.settle();
    deck.key(Key::Space);
    assert!(deck.state.saved.is_folded(&group));
    assert_eq!(folds(&deck, "shop"), (false, false));
}

/// The picked line of the hidden ones goes with the others, so its chat is
/// picked; a picked sub-session stays picked.
#[test]
fn up_and_down_go_on_from_the_chat_after_a_click_on_its_arrow() {
    for pick in [Pick::HiddenSubs("shop".into()), Pick::Chat("search".into())] {
        let mut deck = deck(View::One, View::Buttons);
        deck.state.saved.not_needed = ["price".to_string()].into();
        deck.state.selected = Some(pick.clone());
        let painted = deck.settle();
        deck.click(arrow(&deck, &painted, "Garden shop"));
        let after = match &pick {
            Pick::HiddenSubs(_) => "shop",
            _ => "search",
        };
        assert_eq!(picked(&deck), after);
        let lines = deck.lines();
        let chats: Vec<&str> = (lines.iter())
            .filter_map(|line| match line {
                Line::Chat(row) => Some(row.chat.id.key()),
                _ => None,
            })
            .collect();
        let shop = chats.iter().position(|id| *id == "shop").expect("the shop");
        let next = chats[shop + 1].to_string();
        deck.key(Key::ArrowDown);
        assert_eq!(picked(&deck), next);
    }
}

#[test]
fn both_sides_stay_as_they_were_after_a_restart() {
    let mut deck = deck(View::One, View::Two);
    let painted = deck.settle();
    deck.click(arrow(&deck, &painted, "Law library"));
    let painted = deck.settle();
    deck.click(row_at(&deck, &painted, "Sub-sessions 6").center());
    let file = store::text(&deck.state.saved).expect("a file");
    let mut again = self::deck(View::One, View::Two);
    again.state.saved = serde_json::from_str(&file).expect("the file");
    let painted = again.settle();
    assert_eq!(folds(&again, "law"), (true, false));
    assert_eq!(folds(&again, "shop"), (false, true));
    assert_eq!(
        (lines_under(&again, "law"), lines_under(&again, "shop")),
        (0, 6)
    );
    assert!(in_block(&again, &painted, "Price check").is_none());
}

/// F8, the Inbox, the switcher and a card pick a sub-session by its id.
#[test]
fn a_picked_one_in_a_folded_chat_is_shown_and_nothing_unfolds() {
    let mut deck = deck(View::One, View::One);
    for side in Side::ALL {
        fold::set(&mut deck.state, side, "shop", true);
    }
    select(&mut deck, "law");
    deck.key(Key::F8);
    let painted = deck.settle();
    assert_eq!(picked(&deck), "search", "the one that asks");
    assert_eq!(folds(&deck, "shop"), (true, true));
    assert_eq!(
        subs::marked_main(&deck.state, &deck.lines()).as_deref(),
        Some("shop")
    );
    let name = |at: &Rect| at.left() > edge(&deck) && at.top() < pages(&painted);
    let title = painted.rects.iter();
    let title: Vec<&str> = (title.filter(|(_, at)| name(at)))
        .map(|(text, _)| text.as_str())
        .collect();
    assert!(
        title.iter().any(|text| text.contains("Try a new")),
        "{title:?}"
    );
    // Space opens the chat that is marked for it, and its row is there.
    deck.key(Key::Space);
    let painted = deck.settle();
    assert_eq!(
        (folds(&deck, "shop"), picked(&deck)),
        ((false, true), "search")
    );
    left(&deck, &painted, "Try a new");
}

#[test]
fn the_hotkey_finds_the_one_that_waits_in_a_folded_chat() {
    let mut deck = deck(View::One, View::One);
    let pick = |deck: &Deck, last: &str| open_pick(&deck.lines(), Some(&Pick::Chat(last.into())));
    let search = Some(Pick::Chat("search".into()));
    assert_eq!(pick(&deck, "law"), search);
    fold::set(&mut deck.state, Side::List, "shop", true);
    deck.settle();
    assert_eq!(pick(&deck, "law"), search);
    mark(&mut deck, "search", Mark::Working);
    let price = Some(Pick::Chat("price".into()));
    assert_eq!(pick(&deck, "price"), price, "the one used last stays");
}

#[test]
fn a_search_shows_what_it_finds_in_a_folded_chat() {
    let mut deck = deck(View::One, View::Buttons);
    fold::set(&mut deck.state, Side::List, "shop", true);
    deck.settle();
    deck.key_with(Key::F, Modifiers::COMMAND);
    deck.frame(vec![Event::Text("price ch".into())]);
    let painted = deck.settle();
    left(&deck, &painted, "Price");
    assert_eq!(picked(&deck), "price");
    deck.key(Key::Escape);
    deck.settle();
    assert_eq!(lines_under(&deck, "shop"), 0);
}
