//! The file of the open tabs.

use std::path::PathBuf;

use super::super::save_now;
use super::super::saving::{load_from, RESTS};
use super::super::store::{load, of, Saved, SavedTab};
use super::*;
use crate::plugins::fleet::page::Page;

pub struct File(pub PathBuf);

impl File {
    pub fn new(name: &str) -> Self {
        let own = format!("wincraft-chat-tabs-{name}-{}.json", std::process::id());
        let path = std::env::temp_dir().join(own);
        let _ = std::fs::remove_file(&path);
        Self(path)
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A window that opens with this file, before anything is drawn.
pub fn opened(file: &File, chats: Vec<Chat>) -> Deck {
    let mut deck = Deck::new(chats, Settings::default());
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(1463.0, 900.0));
    let now = deck.now;
    load_from(&mut deck.state, file.0.clone(), now);
    deck.settle();
    deck
}

#[test]
fn the_kept_tabs_come_back_with_their_pages_and_the_picked_one() {
    let file = File::new("back");
    let mut deck = opened(&file, sample());
    for id in ["a1", "a2", "b1"] {
        pick(&mut deck, id);
        deck.key(egui::Key::T);
    }
    pick(&mut deck, "a2");
    deck.state.page.page = Page::Roadmap;
    deck.settle();
    pick(&mut deck, "h");
    assert_eq!(row(&deck), "a1 a2 b1 >h?");
    save_now(&mut deck.state);

    let saved = load(&file.0);
    assert_eq!(saved.picked.as_deref(), Some("a2"), "the last kept one");
    assert_eq!(saved.tabs[1].page, "roadmap");
    let mut again = opened(&file, sample());
    assert_eq!(row(&again), "a1 >a2 b1");
    assert_eq!(again.state.page.page, Page::Roadmap);
    agree(&again);
    again.key_with(egui::Key::Tab, CTRL);
    again.settle();
    assert_eq!(row(&again), ">a1 a2 b1", "the first one is next");
    assert_eq!(again.state.page.page, Page::Stats);
}

#[test]
fn a_change_is_saved_a_moment_later_and_once() {
    let file = File::new("soon");
    let mut deck = opened(&file, sample());
    pick(&mut deck, "a1");
    deck.key(egui::Key::T);
    let ctx = deck.screen.ctx.clone();
    super::super::save_soon(&ctx, &mut deck.state);
    assert!(!file.0.exists(), "not while the user goes on");
    std::thread::sleep(RESTS);
    super::super::save_soon(&ctx, &mut deck.state);
    assert_eq!(load(&file.0).tabs.len(), 1);

    std::fs::remove_file(&file.0).unwrap();
    pick(&mut deck, "h");
    std::thread::sleep(RESTS);
    super::super::save_soon(&ctx, &mut deck.state);
    save_now(&mut deck.state);
    assert!(!file.0.exists(), "a preview changes nothing in the file");
}

#[test]
fn a_missing_or_broken_file_gives_no_tabs() {
    let file = File::new("broken");
    assert_eq!(load(&file.0), Saved::default());
    std::fs::write(&file.0, "{\"tabs\": [{\"chat\": ").unwrap();
    assert_eq!(load(&file.0), Saved::default());
    let deck = opened(&file, sample());
    assert_eq!(row(&deck), "");
    assert!(deck.state.selected.is_none());
}

#[test]
fn a_file_with_too_many_twice_and_unknown_words_is_read_as_far_as_it_goes() {
    let file = File::new("odd");
    let tab = |chat: String, page: &str| SavedTab {
        chat,
        page: page.into(),
        ..SavedTab::default()
    };
    let mut tabs = vec![tab(String::new(), ""), tab("a1".into(), "nonsense")];
    tabs.push(tab("a1".into(), "tasks"));
    tabs.extend((0..40).map(|at| tab(format!("gone{at}"), "stats")));
    let text = serde_json::to_string(&Saved {
        tabs,
        ..Saved::default()
    })
    .unwrap();
    std::fs::write(&file.0, text).unwrap();
    let mut deck = opened(&file, sample());
    let row = &deck.state.chat_tabs.row;
    assert!(row.count() <= super::super::rules::MOST);
    assert_eq!(of(row, false).tabs[0].page, "stats");
    // The chats that never come are taken away after a while.
    for _ in 0..110 {
        deck.frame(Vec::new());
    }
    assert_eq!(super::row(&deck), "a1");
}

#[test]
fn a_saved_tab_waits_for_its_chat_and_goes_when_it_was_archived() {
    let file = File::new("waits");
    let text =
        r#"{"tabs":[{"chat":"a1","page":"stats"},{"chat":"b1","page":"stats"}],"picked":"b1"}"#;
    std::fs::write(&file.0, text).unwrap();
    let all = sample();
    let first = all
        .iter()
        .filter(|chat| chat.id != *"b1")
        .cloned()
        .collect();
    let mut deck = opened(&file, first);
    let painted = deck.settle();
    assert_eq!(deck.state.chat_tabs.row.count(), 2);
    assert!(!painted.has("Chat b1"), "it has no name yet");
    deck.state.chats = all;
    deck.settle();
    assert_eq!(row(&deck), "a1 >b1", "its reader was slow");
    deck.state.chats.retain(|chat| chat.id != *"b1");
    deck.settle();
    assert_eq!(row(&deck), ">a1", "archived now");
}
