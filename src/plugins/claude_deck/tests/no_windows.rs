//! All chats show when "Only open windows" is on and no chat window is
//! open (design section 23).

use super::deck::{sample, Deck};
use super::*;
use crate::plugins::claude_deck::no_windows::{self, LINE};
use crate::plugins::claude_deck::{mini, Settings};

fn only_open() -> Settings {
    Settings {
        only_open: true,
        ..Settings::default()
    }
}

/// The sample with every chat window closed.
fn closed() -> Vec<Chat> {
    let mut chats = sample();
    for chat in &mut chats {
        chat.window = None;
    }
    chats
}

fn chat_ids(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| match line {
            Line::Chat(line) => Some(line.chat.id.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn all_chats_show_under_the_line_when_no_window_is_open() {
    let all = Deck::new(closed(), Settings::default());
    let mut deck = Deck::new(closed(), only_open());
    assert!(deck.state.cache.all_shown);
    assert_eq!(chat_ids(&deck.lines()), chat_ids(&all.lines()));
    assert_eq!(deck.state.cache.counts, all.state.cache.counts);
    let painted = deck.settle();
    assert!(painted.has(LINE));
    assert!(!painted.has("No chat has a window open."));
    assert!(deck.settings.only_open, "the setting never changes");
}

#[test]
fn the_list_goes_back_to_open_windows_when_one_opens() {
    let mut deck = Deck::new(closed(), only_open());
    assert!(deck.state.cache.all_shown);
    deck.state.chats[0].window = Some(1234.into());
    deck.state.built = Some(std::time::Instant::now());
    deck.build();
    assert!(!deck.state.cache.all_shown);
    assert!(chat_ids(&deck.lines()).len() < closed().len());
    assert!(!deck.settle().has(LINE));
    deck.state.chats[0].window = None;
    deck.state.built = Some(std::time::Instant::now() + std::time::Duration::from_secs(1));
    deck.build();
    assert!(deck.state.cache.all_shown, "and back again");
}

#[test]
fn with_the_setting_off_nothing_changes() {
    let mut deck = Deck::new(closed(), Settings::default());
    assert!(!deck.state.cache.all_shown);
    assert!(!deck.settle().has(LINE));
    let open = Deck::new(sample(), only_open());
    assert!(!open.state.cache.all_shown, "a window is open");
}

#[test]
fn no_chats_at_all_still_says_so_and_hidden_chats_do_not_count() {
    let mut empty = Deck::new(Vec::new(), only_open());
    assert!(!empty.state.cache.all_shown);
    let words = empty.settle();
    assert!(!words.has(LINE));
    assert!(words.has("No Claude chats yet."), "{:?}", words.texts);
    let mut deck = Deck::new(closed(), only_open());
    for chat in &deck.state.chats {
        deck.state.saved.hidden.insert(chat.id.to_string());
    }
    assert!(!no_windows::all_shown(&deck.state, true));
}

#[test]
fn the_line_text_and_the_view_it_uses() {
    assert_eq!(LINE, "No chat windows are open. Showing all chats.");
    assert!(!no_windows::only_open(true, true));
    assert!(no_windows::only_open(true, false));
    assert!(!no_windows::only_open(false, false));
    assert_eq!(no_windows::mini_room(false), 0.0);
    assert_eq!(no_windows::mini_room(true), no_windows::MINI);
}

#[test]
fn mini_mode_shows_all_marks_with_the_info_icon_and_its_tip() {
    let settings = Settings {
        mini: true,
        ..only_open()
    };
    let mut deck = Deck::new(closed(), settings);
    assert!(!mini::items(&deck.lines()).is_empty());
    let icon = egui::pos2(mini::WIDTH / 2.0, mini::TOP + no_windows::MINI / 2.0);
    let painted = deck.rest(icon, 30);
    assert!(painted.has(LINE), "the tooltip: {:?}", painted.texts);
}
