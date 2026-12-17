use super::super::card::{first_letter, icon_alpha, title_colour};
use super::super::sections::Sections;
use super::super::NOT_OPEN;
use super::*;

/// The numbers of `count` cards at 1, 2, 3 and on.
fn first(count: usize) -> Vec<usize> {
    (0..count).collect()
}

#[test]
fn arrows_move_in_rows_of_four() {
    // Six cards: 0 1 2 3 / 4 5.
    assert_eq!(step(ListKey::Right, 0, &first(6), false), Step::Select(1));
    assert_eq!(step(ListKey::Right, 5, &first(6), false), Step::Select(5));
    assert_eq!(step(ListKey::Left, 0, &first(6), false), Step::Select(0));
    assert_eq!(step(ListKey::Down, 1, &first(6), false), Step::Select(5));
    assert_eq!(
        step(ListKey::Down, 3, &first(6), false),
        Step::Select(5),
        "shorter row"
    );
    assert_eq!(step(ListKey::Down, 5, &first(6), false), Step::Select(5));
    assert_eq!(step(ListKey::Up, 5, &first(6), false), Step::Select(1));
    assert_eq!(step(ListKey::Up, 2, &first(6), false), Step::Select(2));
    assert_eq!(
        step(ListKey::Down, 9, &first(6), false),
        Step::Select(5),
        "past the end"
    );
}

#[test]
fn ctrl_arrows_reorder_and_the_other_keys_jump_unpin_or_close() {
    assert_eq!(
        step(ListKey::CtrlRight, 0, &first(6), false),
        Step::Move { from: 0, to: 1 }
    );
    assert_eq!(
        step(ListKey::CtrlDown, 2, &first(6), false),
        Step::Move { from: 2, to: 5 }
    );
    assert_eq!(step(ListKey::CtrlLeft, 0, &first(6), false), Step::Nothing);
    assert_eq!(step(ListKey::Enter, 2, &first(6), false), Step::Jump(2));
    assert_eq!(step(ListKey::Digit(3), 0, &first(6), false), Step::Jump(2));
    assert_eq!(step(ListKey::Digit(9), 0, &first(6), false), Step::Nothing);
    assert_eq!(step(ListKey::Digit(0), 0, &first(10), false), Step::Jump(9));
    assert_eq!(step(ListKey::Delete, 4, &first(6), false), Step::Remove(4));
    assert_eq!(step(ListKey::F2, 1, &first(6), false), Step::Details(1));
    assert_eq!(
        step(ListKey::Escape, 0, &first(6), true),
        Step::CloseDetails
    );
    assert_eq!(step(ListKey::Escape, 0, &first(6), false), Step::Close);
    assert_eq!(step(ListKey::Enter, 0, &first(0), false), Step::Nothing);
    assert_eq!(step(ListKey::Escape, 0, &first(0), false), Step::Close);
}

#[test]
fn with_gaps_ctrl_arrows_step_one_number_and_digits_find_their_card() {
    // Cards at numbers 2, 5 and 9.
    let numbers = [1, 4, 8];
    let ctrl = |key, at| step(key, at, &numbers, false);
    assert_eq!(ctrl(ListKey::CtrlLeft, 0), Step::Move { from: 0, to: 0 });
    assert_eq!(ctrl(ListKey::CtrlRight, 1), Step::Move { from: 1, to: 5 });
    assert_eq!(ctrl(ListKey::CtrlRight, 2), Step::Move { from: 2, to: 9 });
    assert_eq!(ctrl(ListKey::CtrlUp, 1), Step::Nothing);
    assert_eq!(step(ListKey::Digit(5), 0, &numbers, false), Step::Jump(1));
    assert_eq!(step(ListKey::Digit(1), 0, &numbers, false), Step::Nothing);
    assert_eq!(
        step(ListKey::CtrlRight, 0, &[9], false),
        Step::Nothing,
        "number 10 is the last"
    );
}

#[test]
fn the_header_counts_of_ten_and_lists_the_keys_that_work() {
    assert_eq!(count_line(0, 0), "0 of 10");
    assert_eq!(count_line(7, 0), "7 of 10");
    let keys: Vec<&str> = hints(3, false).iter().map(|(key, _)| *key).collect();
    assert_eq!(
        keys,
        ["Esc", "Del", "F2", "1\u{2013}0 \u{b7} A\u{2013}Z"],
        "right to left"
    );
    assert_eq!(count_line(8, 4), "8 pinned", "letters are not out of ten");
    assert_eq!(hints(3, false)[3].1, "Switch");
    assert_eq!(
        hints(3, true)[4],
        ("Shift+R", "Re-pin"),
        "a card that is not open"
    );
    assert_eq!(
        hints(0, true),
        [("Esc", "Close")],
        "an empty list has only Esc"
    );
    assert_eq!(step(ListKey::Repin, 2, &first(6), false), Step::Repin(2));
}

#[test]
fn a_card_that_is_not_open_has_the_quiet_title() {
    let tokens = Tokens::dark();
    assert_eq!(title_colour(State::NotOpen, &tokens), tokens.text_secondary);
    assert_eq!(title_colour(State::Open, &tokens), tokens.text_primary);
}

#[test]
fn the_window_fits_the_rows_of_cards() {
    assert_eq!(
        window_size(Sections::new(0, 0), false).x,
        660.0,
        "empty: the two-card width"
    );
    assert_eq!(
        window_size(Sections::new(0, 0), false).x,
        window_size(Sections::new(2, 0), false).x
    );
    assert_eq!(
        window_size(Sections::new(0, 0), false).y,
        538.0,
        "the design's empty window"
    );
    assert_eq!(
        window_size(Sections::new(1, 0), false).x,
        660.0,
        "two columns at least"
    );
    assert_eq!(window_size(Sections::new(4, 0), false).x, 1300.0);
    assert_eq!(window_size(Sections::new(10, 0), false).x, 1300.0);
    assert!(window_size(Sections::new(5, 0), false).y > window_size(Sections::new(4, 0), false).y);
    assert_eq!(window_size(Sections::new(3, 0), true).x, 980.0 + DETAILS);
    let second = card_rect(pos2(0.0, 0.0), 4);
    assert_eq!(second.left(), 0.0);
    assert!(second.top() > CARD_H + CAP);
}

#[test]
fn a_card_icon_is_faded_only_when_the_window_is_not_open() {
    assert_eq!(icon_alpha(State::Open), 1.0);
    assert_eq!(icon_alpha(State::InFront), 1.0);
    assert_eq!(icon_alpha(State::NotOpen), NOT_OPEN);
}

#[test]
fn the_fallback_icon_shows_the_apps_first_letter() {
    assert_eq!(first_letter("notepad"), "N");
    assert_eq!(first_letter("  .Ärger"), "Ä");
    assert_eq!(first_letter(""), "?");
}

#[test]
fn the_title_starts_right_of_the_icon_with_a_10_px_gap() {
    assert_eq!(TEXT_SHIFT, 42.0);
}

#[test]
fn a_plain_letter_jumps_to_its_card_and_a_free_letter_does_nothing() {
    // Cards at numbers 1 and 2, and at letters B and T.
    let cards = [0, 1, 11, 29];
    assert_eq!(step(ListKey::Letter(1), 0, &cards, false), Step::Jump(2));
    assert_eq!(step(ListKey::Letter(19), 0, &cards, false), Step::Jump(3));
    assert_eq!(step(ListKey::Letter(0), 0, &cards, false), Step::Nothing);
    assert_eq!(step(ListKey::Repin, 3, &cards, false), Step::Repin(3));
}

#[test]
fn the_letters_sit_in_their_own_rows_and_only_numbers_move_by_keys() {
    // Numbers 1 to 5 (0 1 2 3 / 4), then letters A and B in a row of
    // their own.
    let cards = [0, 1, 2, 3, 4, 10, 11];
    assert_eq!(step(ListKey::Down, 4, &cards, false), Step::Select(5));
    assert_eq!(step(ListKey::Down, 1, &cards, false), Step::Select(4));
    assert_eq!(step(ListKey::Up, 6, &cards, false), Step::Select(4));
    assert_eq!(step(ListKey::Right, 4, &cards, false), Step::Select(5));
    assert_eq!(step(ListKey::CtrlLeft, 5, &cards, false), Step::Nothing);
    assert_eq!(step(ListKey::CtrlUp, 6, &cards, false), Step::Nothing);
    assert_eq!(step(ListKey::CtrlDown, 4, &cards, false), Step::Nothing);
    assert_eq!(
        step(ListKey::CtrlDown, 0, &cards, false),
        Step::Move { from: 0, to: 4 }
    );
}

#[test]
fn letters_make_the_window_taller_by_their_rows_and_headings() {
    let numbers = window_size(Sections::new(5, 0), false);
    let both = window_size(Sections::new(5, 2), false);
    assert_eq!(numbers.x, both.x);
    assert!(both.y > numbers.y + CARD_H);
}
