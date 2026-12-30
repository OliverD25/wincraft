//! What makes rows rest and takes the keys is on the screen: a tab that was
//! left, or a field whose row is gone, holds nothing.

use egui::{vec2, Event, Key, Modifiers};

use super::deck::{sample, Deck};
use super::inbox_moves::{held_deck, mark};
use super::screen::Screen;
use super::subs::{deck as subs_deck, picked};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::note::NoteEdit;
use crate::plugins::fleet::subs::has_keys;
use crate::plugins::fleet::window::{Pick, Rename};
use crate::plugins::fleet::{edit, inbox, list, menu, Settings};

/// Long enough after a click.
fn wait(deck: &mut Deck) {
    for _ in 0..40 {
        deck.frame(Vec::new());
    }
}

#[test]
fn an_open_search_holds_the_rows_of_chats_only() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.in_front = true;
    deck.key_with(Key::F, Modifiers::COMMAND);
    wait(&mut deck);
    assert!(deck.state.find.open && deck.state.rows_rest);
    for (digit, tab) in [(Key::Num3, Tab::Tasks), (Key::Num2, Tab::Inbox)] {
        deck.key_with(digit, Modifiers::ALT);
        wait(&mut deck);
        assert_eq!(deck.state.news.tab, tab);
        assert!(deck.state.find.open && !deck.state.rows_rest);
    }
    assert!(!deck.settle().has("Chat h"));
    mark(&mut deck, "h", Mark::NeedsApproval);
    assert!(deck.settle().has("Chat h"), "a new question gets its row");
}

#[test]
fn a_tab_by_key_takes_the_keyboard_from_the_sub_sessions_at_the_right() {
    let mut deck = subs_deck();
    for digit in [Key::Num2, Key::Num1] {
        deck.state.selected = Some(Pick::Chat("search".into()));
        deck.settle();
        deck.key(Key::ArrowRight);
        if !has_keys(&deck.state) {
            // On the Inbox the first one shows the replies.
            deck.key(Key::ArrowRight);
        }
        assert!(has_keys(&deck.state), "{digit:?}");
        deck.key_with(digit, Modifiers::ALT);
        deck.settle();
        assert!(!has_keys(&deck.state), "{digit:?}");
    }
    deck.state.selected = Some(Pick::Chat("shop".into()));
    deck.settle();
    deck.key(Key::ArrowDown);
    assert_ne!(picked(&deck), "shop", "Down is for the list again");
    assert!(!has_keys(&deck.state));
}

#[test]
fn the_count_of_mini_mode_takes_the_keyboard_from_the_right_part_too() {
    let mut deck = subs_deck();
    deck.key(Key::ArrowRight);
    assert!(has_keys(&deck.state));
    deck.settings.mini = true;
    let painted = deck.settle();
    let count = inbox::count(&deck.state).to_string();
    deck.click(painted.at(&count));
    assert_eq!(deck.state.news.tab, Tab::Inbox);
    deck.settings.mini = false;
    deck.settle();
    assert!(!has_keys(&deck.state));
}

#[test]
fn a_button_of_an_answer_holds_nothing_after_the_inbox_is_left_by_key() {
    let (mut deck, dir) = held_deck("left");
    for _ in 0..80 {
        deck.key(Key::Tab);
        if deck.state.answer_focus.is_some() && !deck.state.answer_typing {
            break;
        }
    }
    wait(&mut deck);
    assert!(deck.state.answer_focus.is_some() && deck.state.rows_rest);
    deck.key_with(Key::Num1, Modifiers::ALT);
    wait(&mut deck);
    assert_eq!(deck.state.news.tab, Tab::Chats);
    assert!(deck.state.answer_focus.is_none() && !deck.state.rows_rest);
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(1000.0, 900.0));
    deck.state.selected = Some(Pick::Chat("n".into()));
    deck.settle();
    deck.key(Key::Enter);
    assert!(deck.state.page.focused, "Enter is the list's again");
    let _ = std::fs::remove_dir_all(dir);
}

/// "New group" of the menu.
fn new_group(deck: &mut Deck) -> String {
    let id = edit::new_group(&mut deck.state.saved, None, None);
    list::start_rename(&mut deck.state, &id, edit::NEW_GROUP_NAME);
    id
}

#[test]
fn a_new_group_has_its_name_field_with_only_open_windows_and_in_a_search() {
    for searched in [false, true] {
        let settings = Settings {
            only_open: true,
            ..Settings::default()
        };
        let mut chats = sample();
        chats[0].window = Some(7.into());
        let mut deck = Deck::new(chats, settings);
        if searched {
            deck.state.find.start("Chat", false);
            deck.settle();
        }
        let id = new_group(&mut deck);
        deck.settle();
        let rename = deck.state.renaming.as_ref().expect("its field");
        assert!(rename.focused, "{searched}");
        deck.frame(vec![Event::Text("Shop".into())]);
        deck.key(Key::Enter);
        wait(&mut deck);
        let group = deck.state.saved.groups.iter().find(|group| group.id == id);
        assert_eq!(group.expect("the group").name, "Shop");
        assert!(deck.state.renaming.is_none());
        assert!(searched || !deck.state.rows_rest);
        if searched {
            continue;
        }
        // It stays, says that it is empty, and has the keys of a group.
        let line = |deck: &Deck| {
            let lines = deck.lines();
            let mut all = lines.iter().filter_map(|line| match line {
                Line::Group(group) if group.key == id => Some((group.chats, group.folded)),
                _ => None,
            });
            all.next()
        };
        assert_eq!(line(&deck), Some((0, false)));
        deck.state.selected = Some(Pick::Group(id.clone()));
        deck.settle();
        deck.key(Key::Enter);
        deck.settle();
        assert_eq!(line(&deck), Some((0, true)), "Enter folds it");
        deck.key(Key::F2);
        assert!(deck.state.renaming.is_some());
        deck.key(Key::Escape);
        edit::move_to(&mut deck.state.saved, "a1", &id);
        deck.settle();
        assert_eq!(line(&deck).map(|line| line.0), Some(1));
        edit::ungroup(&mut deck.state.saved, &id);
        deck.settle();
        assert_eq!(line(&deck), None);
    }
}

#[test]
fn a_field_whose_row_is_gone_saves_and_lets_go() {
    let mut deck = Deck::new(sample(), Settings::default());
    let id = new_group(&mut deck);
    deck.settle();
    deck.frame(vec![Event::Text("Half".into())]);
    // As a click on a tab does.
    deck.state.news.tab = Tab::Stats;
    wait(&mut deck);
    assert!(deck.state.renaming.is_none() && !deck.state.rows_rest);
    let mut groups = deck.state.saved.groups.iter();
    assert_eq!(groups.find(|group| group.id == id).unwrap().name, "Half");

    deck.state.news.tab = Tab::Chats;
    deck.state.renaming = Some(Rename {
        id: "no such group".into(),
        text: "x".into(),
        fresh: true,
        focused: false,
    });
    wait(&mut deck);
    assert!(deck.state.renaming.is_none() && !deck.state.rows_rest);

    deck.state.noting = Some(NoteEdit {
        id: "no such chat".into(),
        text: "A thought".into(),
        fresh: true,
        focused: false,
    });
    wait(&mut deck);
    assert!(deck.state.noting.is_none() && !deck.state.rows_rest);
    assert_eq!(deck.state.saved.notes["no such chat"], "A thought");
}

#[test]
fn a_menu_and_a_drag_of_another_tab_hold_nothing() {
    let mut deck = Deck::new(sample(), Settings::default());
    let painted = deck.settle();
    deck.right_click(painted.at("Chat n"));
    assert!(deck.settle().has(menu::COPY) && deck.state.rows_rest);
    deck.key(Key::Escape);
    deck.state.news.tab = Tab::Stats;
    deck.state.menu_for = Some(Pick::Chat("n".into()));
    deck.state.drag = Some(Pick::Chat("n".into()));
    wait(&mut deck);
    assert!(deck.state.menu_for.is_none() && deck.state.drag.is_none());
    assert!(!deck.state.rows_rest);
}
