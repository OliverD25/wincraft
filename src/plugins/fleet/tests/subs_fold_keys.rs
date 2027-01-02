//! What goes around a folded chat: Space while a button has the keyboard, the
//! chat in front and a Quick access digit inside it, and the menu on its
//! arrow.

use egui::Key;

use super::subs::{mark, picked};
use super::subs_fold::{arrow, deck, folds, select};
use super::subs_fold_tells::with_a_stand_in;
use super::*;
use crate::core::quick_pins::Held;
use crate::plugins::fleet::front::pick_of;
use crate::plugins::fleet::keys::picks;
use crate::plugins::fleet::subs::view::{Side, View};
use crate::plugins::fleet::subs::{fold, marked_main, quick_pick};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{menu, Settings};

#[test]
fn space_on_a_button_that_tab_went_to_folds_nothing() {
    let mut deck = deck(View::One, View::Buttons);
    deck.settle();
    let group = deck.state.saved.groups[0].id.clone();
    for pick in [Pick::Chat("shop".into()), Pick::Group(group.clone())] {
        deck.state.selected = Some(pick);
        deck.settle();
        deck.key(Key::Tab);
        deck.settle();
        assert!(deck.screen.ctx.memory(|memory| memory.focused().is_some()));
        deck.key(Key::Space);
        deck.settle();
        assert_eq!(folds(&deck, "shop"), (false, false));
        assert!(!deck.state.saved.is_folded(&group));
        deck.screen.ctx.memory_mut(|memory| {
            if let Some(id) = memory.focused() {
                memory.surrender_focus(id);
            }
        });
    }
}

#[test]
fn the_main_window_marks_the_sub_session_it_shows_in_a_folded_chat() {
    const HOME: isize = 0x40;
    for hidden in [false, true] {
        let mut deck = deck(View::One, View::Buttons);
        match hidden {
            true => deck.state.saved.not_needed = ["price".to_string()].into(),
            false => fold::set(&mut deck.state, Side::List, "shop", true),
        }
        select(&mut deck, "desk");
        let lines = deck.lines();
        let pick = |front, shows| pick_of(&deck.state, &lines, front, Some((HOME, shows)));
        assert_eq!(pick(HOME, "price"), Some(Pick::Chat("price".into())));
        assert_eq!(pick(HOME, "shop"), Some(Pick::Chat("shop".into())));
        assert_eq!(pick(0x99, "price"), None, "another window");
        select(&mut deck, "price");
        assert_eq!(
            marked_main(&deck.state, &deck.lines()).as_deref(),
            Some("shop")
        );
    }
}

#[test]
fn a_digit_picks_the_sub_session_in_a_folded_chat() {
    let mut deck = deck(View::One, View::Buttons);
    fold::set(&mut deck.state, Side::List, "shop", true);
    deck.settle();
    let held = [Held {
        slot: 2,
        session: Some("price".into()),
        ..Held::default()
    }];
    let pick = |deck: &super::deck::Deck, digit| {
        quick_pick(&deck.state, digit, &held, &picks(&deck.lines()))
    };
    assert_eq!(pick(&deck, 3), Some(Pick::Chat("price".into())));
    assert_eq!(pick(&deck, 4), None);
    for group in &mut deck.state.saved.groups {
        group.folded = true;
    }
    deck.settle();
    assert_eq!(pick(&deck, 3), None, "a folded group unfolds for nobody");
}

#[test]
fn in_mini_mode_the_pick_goes_from_an_unfolded_stand_in_to_its_first_one() {
    let mut deck = with_a_stand_in(Settings {
        mini: true,
        ..Settings::default()
    });
    let lines = deck.lines();
    let stand_in = lines.iter().find_map(|line| match line {
        Line::Chat(row) if row.stand_in && row.subs.count > 0 => Some(row.chat.id.to_string()),
        _ => None,
    });
    let stand_in = stand_in.expect("a stand-in");
    fold::set(&mut deck.state, Side::List, &stand_in, true);
    select(&mut deck, &stand_in);
    deck.key(Key::Space);
    deck.settle();
    assert!(!folds(&deck, &stand_in).0);
    let lines = deck.lines();
    let row = lines.iter().find_map(|line| match line {
        Line::Chat(row) if row.chat.id == *picked(&deck) => Some(row),
        _ => None,
    });
    assert_eq!(row.map(|row| row.depth), Some(1), "one with a mark");
}

#[test]
fn a_right_click_on_the_arrow_opens_the_menu_of_the_row() {
    let mut deck = deck(View::One, View::Buttons);
    select(&mut deck, "desk");
    mark(&mut deck, "shop", Mark::Working);
    let painted = deck.settle();
    deck.right_click(arrow(&deck, &painted, "Garden shop"));
    let painted = deck.settle();
    assert!(painted.has(menu::HIDE), "{:?}", painted.texts);
    assert_eq!(picked(&deck), "shop");
    assert_eq!(folds(&deck, "shop"), (false, false));
}
