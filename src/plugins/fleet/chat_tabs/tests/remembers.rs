//! Nothing is lost with a tab: the page and the step of a chat that had one,
//! and a note that was begun, also after a restart.

use std::path::{Path, PathBuf};

use egui::Key;

use super::super::saving::load_from;
use super::super::store::{load, SavedTab};
use super::super::{save_now, stay_picked};
use super::store::File;
use super::window::{chats_of, demo_scene, page, WEATHER};
use super::*;
use crate::plugins::fleet::page::{on, walk, Page};
use crate::plugins::fleet::tests::pictures;

const TITLE: &str = "Search for this town";
const NOTE: &str = "Half a note";
const DAY: u64 = 24 * 60 * 60 * 1000;

struct Files {
    tabs: File,
    drafts: File,
}

impl Files {
    fn new(name: &str) -> Self {
        Self {
            tabs: File::new(name),
            drafts: File::new(&format!("{name}-drafts")),
        }
    }

    /// The demo's window as it opens with these files.
    fn opened(&self, now: Option<u64>) -> Deck {
        let mut deck = pictures::deck("parts", ThemeChoice::Dark, None);
        deck.now = now.unwrap_or(deck.now);
        let now = deck.now;
        deck.state.selected = None;
        load_from(&mut deck.state, self.tabs.0.clone(), now);
        let drafts: PathBuf = self.drafts.0.clone();
        deck.state.page.walk.drafts.load_from(drafts);
        deck.settle();
        deck
    }
}

/// The open task of the project on the page Tasks, with a note begun.
fn begin_note(deck: &mut Deck) {
    page(deck, Page::Tasks);
    walk::open(&mut deck.state, Path::new(WEATHER), 2);
    deck.settle();
    deck.key(Key::W);
    deck.settle();
    deck.frame(vec![Event::Text(NOTE.into())]);
}

#[test]
fn a_replaced_preview_leaves_its_page_and_its_open_task() {
    let mut deck = demo_scene();
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    page(&mut deck, Page::Tasks);
    walk::open(&mut deck.state, Path::new(WEATHER), 2);
    deck.settle();
    assert!(row(&deck).ends_with('?'));

    pick(&mut deck, &own[1]);
    walk::open_list(&mut deck.state, Path::new(WEATHER));
    deck.settle();
    page(&mut deck, Page::Stats);
    assert!(row(&deck).ends_with(&format!(">{}?", own[1])));

    let painted = pick(&mut deck, &own[0]);
    assert_eq!(on(&deck.state), Page::Tasks);
    assert!(painted.has(TITLE));
    pick(&mut deck, &own[1]);
    assert_eq!(on(&deck.state), Page::Stats, "and so does the other one");
}

#[test]
fn a_chat_that_was_only_passed_shows_the_page_of_the_one_before() {
    let mut deck = demo_scene();
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    pick(&mut deck, &own[1]);
    page(&mut deck, Page::Tasks);
    pick(&mut deck, &own[0]);
    assert_eq!(on(&deck.state), Page::Tasks);
}

#[test]
fn a_closed_tab_comes_back_with_its_page_step_and_note_after_a_restart() {
    let files = Files::new("whole");
    let mut deck = files.opened(None);
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    begin_note(&mut deck);
    pick(&mut deck, &own[1]);
    stay_picked(&mut deck.state);
    page(&mut deck, Page::Stats);
    pick(&mut deck, &own[0]);
    stay_picked(&mut deck.state);
    deck.settle();
    let slot = deck.state.chat_tabs.slot();
    super::super::close(&mut deck.state, &[slot], slot);
    deck.settle();
    assert_eq!(row(&deck), format!(">{}", own[1]));
    save_now(&mut deck.state);
    let saved = load(&files.tabs.0);
    assert_eq!(saved.closed.len(), 1);
    let place: &SavedTab = saved.places.last().unwrap();
    assert_eq!(
        (place.chat.as_str(), place.task),
        (own[0].as_str(), Some(2))
    );

    let mut again = files.opened(None);
    assert!(!again.settle().has(NOTE));
    again.key_with(Key::T, CTRL_SHIFT);
    let painted = again.settle();
    assert_eq!(row(&again), format!("{} >{}", own[1], own[0]));
    assert_eq!(on(&again.state), Page::Tasks);
    assert!(
        painted.has(TITLE) && painted.has(NOTE),
        "{:?}",
        painted.texts
    );
}

#[test]
fn a_tab_with_a_note_that_was_begun_never_closes_by_itself() {
    let files = Files::new("note");
    let mut deck = files.opened(None);
    let own = chats_of(&deck, WEATHER);
    let other = deck
        .state
        .chats
        .iter()
        .find(|chat| !own.contains(&chat.id.to_string()));
    let other = other.unwrap().id.to_string();
    for id in [&other, &own[0], &own[1]] {
        pick(&mut deck, id);
        stay_picked(&mut deck.state);
        if *id == own[0] {
            begin_note(&mut deck);
        }
        deck.settle();
    }
    page(&mut deck, Page::Stats);
    save_now(&mut deck.state);
    let late = deck.now + 30 * DAY;
    deck.now = late;
    deck.settle();
    assert_eq!(row(&deck), format!("{} >{}", own[0], own[1]));

    let mut again = files.opened(Some(late));
    assert_eq!(row(&again), format!("{} >{}", own[0], own[1]));
    let painted = pick(&mut again, &own[0]);
    assert!(painted.has(NOTE));
}

#[test]
fn a_note_waits_in_a_replaced_preview_and_until_it_is_saved_or_cancelled() {
    for saves in [true, false] {
        let files = Files::new(if saves { "saves" } else { "cancels" });
        let mut deck = files.opened(None);
        let own = chats_of(&deck, WEATHER);
        pick(&mut deck, &own[0]);
        begin_note(&mut deck);
        save_now(&mut deck.state);
        // The app ends without a word.
        let mut deck = files.opened(None);
        let painted = pick(&mut deck, &own[0]);
        assert!(painted.has(NOTE), "{:?}", painted.texts);
        assert!(row(&deck).ends_with('?'), "a note keeps no tab");
        deck.state.page.focused = true;
        deck.settle();
        deck.key(if saves { Key::Enter } else { Key::Escape });
        deck.settle();
        assert!(!deck.state.page.walk.drafts.has((Path::new(WEATHER), 2)));
        save_now(&mut deck.state);
        assert_eq!(std::fs::read_to_string(&files.drafts.0).unwrap(), "[]");
    }
}

#[test]
fn a_window_that_closes_keeps_the_note() {
    let mut deck = demo_scene();
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    begin_note(&mut deck);
    let page = deck.state.page.carry();
    assert!(page.walk.drafts.has((Path::new(WEATHER), 2)));
}

#[test]
fn a_file_of_notes_that_cannot_be_read_is_put_aside() {
    let file = File::new("broken-notes");
    std::fs::write(&file.0, "[{\"text\": \"my wor").unwrap();
    let mut deck = scene();
    deck.state.page.walk.drafts.load_from(file.0.clone());
    let aside = file.0.with_extension("json.unread");
    let kept = std::fs::read_to_string(&aside).unwrap();
    std::fs::remove_file(&aside).unwrap();
    assert!(kept.contains("my wor"));
}

#[test]
fn a_file_of_notes_another_program_holds_is_never_written_over() {
    use std::os::windows::fs::OpenOptionsExt;
    let file = File::new("held-notes");
    let words = "[{\"text\": \"my words\"}]";
    std::fs::write(&file.0, words).unwrap();
    let mut alone = std::fs::OpenOptions::new();
    let held = alone.read(true).share_mode(0).open(&file.0).unwrap();
    let mut deck = demo_scene();
    deck.state.page.walk.drafts.load_from(file.0.clone());
    drop(held);
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    begin_note(&mut deck);
    deck.state.page.walk.drafts.save();
    assert_eq!(std::fs::read_to_string(&file.0).unwrap(), words);
}

#[test]
fn a_change_of_page_alone_is_saved_for_the_preview() {
    let files = Files::new("preview");
    let mut deck = files.opened(None);
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    page(&mut deck, Page::Roadmap);
    save_now(&mut deck.state);
    let mut again = files.opened(None);
    assert!(!row(&again).contains(&own[0]), "it has no tab");
    pick(&mut again, &own[0]);
    assert_eq!(on(&again.state), Page::Roadmap);
}
