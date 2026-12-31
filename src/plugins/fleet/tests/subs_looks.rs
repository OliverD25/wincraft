//! What the review of the three views found: buttons that change places, a
//! search that does not show what it found, a note box out of sight, two
//! views that look the same, and frames that say two things.

use egui::{pos2, vec2, Event, Key, Modifiers, Rect};

use super::deck::Deck;
use super::screen::Painted;
use super::subs::{in_block, mark, picked, row_at};
use super::subs_views::{contrast, healthy, left, many, pages, LARGER, SIZE};
use super::*;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::theme::{self, Tokens};
use crate::plugins::fleet::subs::view::{View, NEEDS_TEXT};
use crate::plugins::fleet::subs::{self, buttons};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{marks, note, Settings};

const KEYS: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};

fn message(deck: &mut Deck, id: &str) {
    deck.state.saved.messages.insert(id.into(), NOW + 5_000);
    mark(deck, id, Mark::AsksYou);
    deck.now += 60_000;
    deck.state.cache.built = None;
}

#[test]
fn a_new_message_moves_no_button_in_the_list() {
    let names = ["Payment", "Order", "New texts", "Photos", "Mail"];
    let places = |painted: &Painted| names.map(|name| left(painted, name));
    for (view, stays) in [(View::Buttons, true), (View::One, false)] {
        let mut deck = many(5, view, View::Buttons);
        let before = deck.settle();
        message(&mut deck, "s04");
        let after = deck.settle();
        assert_eq!(places(&before) == places(&after), stays, "{view:?}");
        let below = |painted: &Painted| left(painted, "News desk").top();
        assert_eq!(below(&before), below(&after), "{view:?}");
    }
    // Another view puts them in its own order at once.
    let mut deck = many(5, View::Buttons, View::Buttons);
    message(&mut deck, "s04");
    let first = |painted: &Painted| left(painted, "Mail").top() < left(painted, "Payment").top();
    assert!(!first(&deck.settle()));
    deck.settings.subs_list = View::One;
    assert!(first(&deck.settle()));
    deck.settings.subs_list = View::Buttons;
    assert!(!first(&deck.settle()));
}

#[test]
fn a_search_shows_each_sub_session_it_found_as_one_line() {
    let mut deck = many(5, View::Buttons, View::Buttons);
    let note = "Ask the bank first".to_string();
    deck.state.saved.notes.insert("s03".into(), note);
    deck.settle();
    assert!(!deck.state.subs.thin.is_empty());
    deck.key_with(Key::F, Modifiers::COMMAND);
    // The main chat has the letter too, so they stand under it.
    deck.frame(vec![Event::Text("a".into())]);
    let painted = deck.settle();
    healthy(&painted, "a search");
    let main = left(&painted, "Garden shop");
    let names = ["Payment test", "Photos", "Mail"].map(|name| left(&painted, name));
    let texts: Vec<Rect> = (painted.rects.iter())
        .filter(|(text, at)| text.starts_with("Which card") && at.left() < 400.0)
        .map(|(_, at)| *at)
        .collect();
    for name in names {
        assert!(name.top() > main.bottom());
        let beside = |text: &Rect| (text.center().y - name.center().y).abs() < 2.0;
        assert!(texts.iter().any(beside), "{name:?} {texts:?}");
    }
    let why = left(&painted, "Ask the bank first");
    let photos = names[1];
    assert!(why.top() >= photos.bottom() - 3.0, "the note it matched");
    assert!(deck.state.subs.thin.is_empty(), "no button is there to hit");
    for (name, id) in [("Mail", "s04"), ("Photos", "s03"), ("Payment test", "s00")] {
        let painted = deck.settle();
        deck.click(left(&painted, name).center());
        assert_eq!(picked(&deck), id);
    }
    // The buttons come back with the end of the search.
    deck.state.find.close();
    deck.settle();
    assert!(!deck.state.subs.thin.is_empty());
    assert_eq!(deck.settings.subs_list, View::Buttons);
}

/// The note box is in what shows of the block at the right.
fn box_shows(deck: &mut Deck, what: &str) {
    for _ in 0..20 {
        deck.settle();
    }
    let painted = deck.settle();
    assert!(deck.state.noting.is_some(), "{what}: the box closed");
    let hint = in_block(deck, &painted, note::HINT);
    let hint = hint.unwrap_or_else(|| panic!("{what}: {:?}", painted.texts));
    assert!(hint.bottom() <= pages(&painted), "{what}: {hint:?}");
    healthy(&painted, what);
}

#[test]
fn a_note_box_opens_in_sight_in_a_block_that_scrolls() {
    for view in View::ALL {
        for end in [Key::End, Key::Home] {
            let mut deck = many(25, View::One, view);
            deck.screen.size.y = 700.0;
            deck.settle();
            deck.key(Key::ArrowRight);
            deck.key(end);
            for _ in 0..20 {
                deck.settle();
            }
            deck.key(Key::N);
            box_shows(&mut deck, &format!("{view:?} {end:?}"));
        }
        // The picked one was scrolled away with the wheel.
        let mut deck = many(25, View::One, view);
        deck.screen.size.y = 700.0;
        deck.settle();
        deck.key(Key::ArrowRight);
        deck.key(Key::Home);
        let painted = deck.settle();
        let over = pos2(600.0, pages(&painted) - 40.0);
        deck.frame(vec![Event::PointerMoved(over)]);
        for _ in 0..12 {
            deck.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, -3.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
            }]);
        }
        let painted = deck.settle();
        assert!(
            in_block(&deck, &painted, "Order model 6").is_none(),
            "{view:?}"
        );
        deck.key(Key::N);
        box_shows(&mut deck, &format!("{view:?} after the wheel"));
    }
}

#[test]
fn two_lines_are_left_out_while_the_line_of_text_is_off() {
    let mut deck = many(2, View::Two, View::Two);
    deck.settings.text = false;
    let views = |deck: &Deck| (deck.settings.subs_list, deck.settings.subs_right);
    let painted = deck.settle();
    assert_eq!(views(&deck), (View::Two, View::Two), "the saved view stays");
    let heading = row_at(&deck, &painted, "Sub-sessions 2").center().y;
    let icon = |at: f32| pos2(SIZE[0] - (84.0 - 12.0 - at * 24.0) * LARGER, heading);
    let shown = deck.rest(icon(0.0), 60);
    assert!(shown.has(NEEDS_TEXT), "{:?}", shown.texts);
    for at in [0.0, 1.0] {
        deck.click(icon(at));
        assert_eq!(views(&deck), (View::Two, View::Two), "nothing to change");
    }
    for wanted in [View::Buttons, View::One, View::Buttons] {
        deck.key_with(Key::L, KEYS);
        deck.settle();
        assert_eq!(views(&deck), (wanted, View::Two));
    }
    deck.settings.text = true;
    deck.key_with(Key::L, KEYS);
    assert_eq!(views(&deck), (View::Two, View::Two));
}

#[test]
fn a_picked_button_has_a_line_and_never_the_frame_of_one_that_asks() {
    let button = Rect::from_min_size(pos2(0.0, 0.0), vec2(90.0, buttons::HIGH));
    for (selected, asks) in [(true, true), (true, false), (false, true), (false, false)] {
        let looks = buttons::Looks {
            selected,
            quiet: !selected,
            ..Default::default()
        };
        let line = buttons::line_of(button, asks, looks);
        assert_eq!(line.height(), if selected { 3.0 } else { 2.0 });
        let frame = if asks { 1.5 } else { 0.0 };
        assert_eq!(line.bottom(), button.bottom() - frame, "inside the frame");
    }
    // On both sides, picked at the right and picked in the list.
    for (keys, at_right) in [([Key::ArrowRight], true), ([Key::ArrowDown], false)] {
        let mut deck = many(5, View::Buttons, View::Buttons);
        for key in keys {
            deck.key(key);
        }
        let painted = deck.settle();
        let accent = {
            let ctx = egui::Context::default();
            theme::apply(&ctx, ThemeName::Classic, ThemeChoice::Dark);
            Tokens::get(&ctx).accent_hover
        };
        let names = [
            (left(&painted, "Payment test"), 1.0, !at_right),
            (row_at(&deck, &painted, "Payment test"), LARGER, at_right),
        ];
        for (name, scale, has_keys) in names {
            let high = if has_keys { 3.0 } else { 2.0 } * scale;
            let line = painted.boxes.iter().find(|(at, colour)| {
                *colour == accent
                    && at.x_range().contains(name.center().x)
                    && (at.top() - name.bottom()).abs() < 8.0
            });
            let line = line.unwrap_or_else(|| panic!("a line, right: {at_right}"));
            assert!((line.0.height() - high).abs() < 0.1, "{line:?} {high}");
        }
    }
}

#[test]
fn the_line_of_a_picked_button_can_be_seen_in_light_and_dark() {
    let ctx = egui::Context::default();
    for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
        theme::apply(&ctx, ThemeName::Classic, mode);
        let tokens = Tokens::get(&ctx);
        let filled = tokens.elevated_bg.blend(tokens.selection_bg);
        let line = contrast(tokens.accent_hover, filled);
        assert!(line >= 3.0, "{mode:?}: the line {line}");
        let words = contrast(tokens.text_primary, filled);
        assert!(words >= 4.5, "{mode:?}: the name {words}");
        for mark in [Mark::AsksYou, Mark::NeedsApproval] {
            let frame = contrast(marks::colour(mark, &tokens), filled);
            assert!(frame >= 3.0, "{mode:?} {mark:?}: {frame}");
        }
    }
}

#[test]
fn the_keys_reach_those_not_in_fleet() {
    let settings = Settings {
        only_open: true,
        ..super::subs_views::with(View::One, View::Buttons)
    };
    let outside = Some(Pick::Outside("shop".into()));
    let made = || super::subs::deck_of(SIZE, settings.clone());
    let mut deck = made();
    deck.key(Key::ArrowRight);
    deck.key(Key::End);
    assert_eq!(deck.state.selected, outside, "End");
    let mut deck = made();
    deck.key(Key::ArrowRight);
    for _ in 0..4 {
        deck.key(Key::ArrowRight);
    }
    assert_eq!(deck.state.selected, outside, "Right on the last one");
    assert!(subs::has_keys(&deck.state));
    deck.key(Key::Enter);
    let painted = deck.settle();
    row_at(&deck, &painted, "Trial page");
}
