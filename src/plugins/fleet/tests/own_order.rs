//! The one-time move of the groups' order with its files: a stop after each
//! step, a write that fails, an older version in between, and a list of a
//! real shape.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use deck_engine::agent::{AgentChat, Last, Told};
use deck_engine::chats::{ChatId, ChatRecord};
use deck_engine::list::own_order as engine_order;

use super::deck::Deck;
use super::*;
use crate::plugins::fleet::edit::fold_group;
use crate::plugins::fleet::group_order::{place, Spot};
use crate::plugins::fleet::one_list;
use crate::plugins::fleet::own_order::{begin, copied, copy_of, done_of, step_at};
use crate::plugins::fleet::store::save;
use crate::plugins::fleet::window::DeckUi;
use crate::plugins::fleet::Settings;

/// A folder of its own for one test, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("wincraft-own-order-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a folder");
        Self(path)
    }

    fn with_old(name: &str) -> (Self, PathBuf) {
        let folder = Self::new(name);
        let list = folder.list();
        std::fs::write(&list, OLD).expect("write");
        (folder, list)
    }

    fn list(&self) -> PathBuf {
        self.0.join("fleet.list.json")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const OLD: &str = r#"{
  "version": 1,
  "favorites_ready": true,
  "one_list": true,
  "groups": [{ "id": "g1", "name": "Mine", "keep": true, "chats": ["a", "b", "away"] }],
  "messages": { "a": 1, "b": 3, "away": 2 }
}"#;

const FORGOTTEN: [&str; 3] = ["a", "b", "away"];
const SEEN: [&str; 3] = ["b", "away", "a"];

/// The chats as their agents tell them, all read.
fn known() -> Vec<AgentChat> {
    let chat = |id: &str| AgentChat {
        record: ChatRecord {
            id: ChatId::from(id),
            ..ChatRecord::default()
        },
        told: Told {
            last: Some(Last::default()),
            ..Told::default()
        },
    };
    vec![chat("a"), chat("b")]
}

/// The state right after the list was read, with no chats yet.
fn opened(path: &Path) -> DeckUi {
    let (mut saved, writable) = load(path).start();
    let mut state = DeckUi::default();
    // The favorites come from the older pins first.
    saved.favorites_ready = true;
    state.written = Some(saved.clone());
    (state.saved, state.writable) = (saved, writable);
    if deck_engine::list::one_list::wanted(&state.saved) {
        assert_eq!(one_list::step_at(&mut state, path), None);
    }
    begin(&mut state, path);
    state
}

/// The same after the chats were read. Nothing commits, as while the window
/// is hidden in the tray.
fn started(path: &Path) -> DeckUi {
    let mut state = opened(path);
    state.chats = vec![chat("a", None, 1), chat("b", None, 2)];
    assert_eq!(step_at(&mut state, &known(), NOW, path), None);
    state
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("read")
}

fn in_file(path: &Path) -> Saved {
    serde_json::from_str(&read(path)).expect("a list")
}

/// The file as an older version writes it: it knows no such mark.
fn older_version(path: &Path) {
    let text = read(path);
    let less = text.replace("  \"own_order\": true,\n", "");
    assert_ne!(less, text);
    std::fs::write(path, less).expect("write");
}

#[test]
fn a_hidden_start_saves_the_order_at_once_and_the_second_changes_nothing() {
    let (_folder, list) = Folder::with_old("hidden");
    let state = started(&list);
    assert_eq!(state.saved.groups[0].chats, SEEN);
    assert_eq!(state.written.as_ref(), Some(&state.saved));
    assert_eq!(in_file(&list).groups[0].chats, SEEN);
    assert!(in_file(&list).own_order && done_of(&list).exists());
    assert_eq!(read(&copy_of(&list)), OLD, "byte for byte");
    let before = read(&list);
    let again = started(&list);
    assert_eq!(again.saved, state.saved);
    assert_eq!(read(&list), before);
    assert_eq!(read(&copy_of(&list)), OLD);
}

#[test]
fn a_stop_after_each_step_loses_nothing() {
    // After the copy, or in the middle of it.
    for copy in [OLD, "{ \"ver"] {
        let (_folder, list) = Folder::with_old("copy");
        std::fs::write(copy_of(&list), copy).expect("write");
        assert_eq!(started(&list).saved.groups[0].chats, SEEN);
        assert_eq!(read(&copy_of(&list)), OLD);
    }
    // After the list: the next start makes the small file.
    let (_folder, list) = Folder::with_old("list");
    started(&list);
    std::fs::remove_file(done_of(&list)).expect("remove");
    let state = opened(&list);
    assert!(done_of(&list).exists() && state.saved.own_order);
    assert_eq!(started(&list).saved.groups[0].chats, SEEN);
}

#[test]
fn an_older_version_in_between_does_not_make_the_move_again() {
    let (_folder, list) = Folder::with_old("older");
    let mut saved = started(&list).saved;
    place(&mut saved, "a", "g1", &Spot::First);
    save(&list, &saved);
    for _ in 0..2 {
        older_version(&list);
        let state = started(&list);
        assert_eq!(state.saved.groups[0].chats, FORGOTTEN, "as the user put it");
        assert!(state.saved.own_order);
        save(&list, &state.saved);
    }
}

#[test]
fn a_new_list_is_marked_also_for_an_older_version() {
    let folder = Folder::new("new");
    let list = folder.list();
    let state = started(&list);
    assert!(state.saved.own_order && done_of(&list).exists());
    assert!(!copy_of(&list).exists());
    std::fs::write(&list, OLD).expect("write");
    assert_eq!(started(&list).saved.groups[0].chats, FORGOTTEN);
}

/// Nothing moved, the user is told once, and no try follows at once.
fn fails(list: &Path) -> DeckUi {
    let mut state = opened(list);
    state.chats = vec![chat("a", None, 1), chat("b", None, 2)];
    let before = state.saved.clone();
    let told = step_at(&mut state, &known(), NOW, list).expect("a notice");
    assert!(told.contains("tries again"), "{told}");
    assert_eq!(state.saved, before);
    assert_eq!(state.written.as_ref(), Some(&before));
    assert!(state.writable, "what the user does is still saved");
    assert!(!done_of(list).exists());
    let tried = state.own_order.tried;
    assert_eq!(step_at(&mut state, &known(), NOW, list), None);
    assert_eq!(state.own_order.tried, tried, "not on each frame");
    state.own_order.tried = Instant::now().checked_sub(Duration::from_secs(61));
    state
}

#[test]
fn a_copy_or_a_save_that_fails_is_tried_again_later() {
    // A folder stands where the copy goes.
    let (_folder, list) = Folder::with_old("no-copy");
    std::fs::create_dir_all(copy_of(&list)).expect("a folder");
    let mut state = fails(&list);
    assert_eq!(read(&list), OLD);
    assert_eq!(step_at(&mut state, &known(), NOW, &list), None, "told once");
    std::fs::remove_dir(copy_of(&list)).expect("remove");
    state.own_order.tried = None;
    assert_eq!(step_at(&mut state, &known(), NOW, &list), None);
    assert_eq!(in_file(&list).groups[0].chats, SEEN);

    // The list may be read and not written.
    let (_folder, list) = Folder::with_old("no-save");
    let may_write = |on: bool| {
        let mut rights = std::fs::metadata(&list).expect("the list").permissions();
        rights.set_readonly(!on);
        std::fs::set_permissions(&list, rights).expect("rights");
    };
    may_write(false);
    let mut state = fails(&list);
    may_write(true);
    assert_eq!(read(&list), OLD);
    assert_eq!(read(&copy_of(&list)), OLD, "the copy alone proves nothing");
    assert_eq!(started(&list).saved.groups[0].chats, SEEN, "a new start");
    std::fs::remove_file(done_of(&list)).expect("remove");
    assert_eq!(step_at(&mut state, &known(), NOW, &list), None);
    assert_eq!(state.saved.groups[0].chats, SEEN);
    assert_eq!(read(&copy_of(&list)), OLD, "not the sorted list");
}

#[test]
fn the_wait_starts_with_the_first_chats_and_ends() {
    let (_folder, list) = Folder::with_old("wait");
    let mut state = opened(&list);
    state.started = Instant::now().checked_sub(Duration::from_secs(600));
    assert_eq!(step_at(&mut state, &[], NOW, &list), None);
    assert!(state.own_order.listed.is_none(), "no chats yet");
    state.chats = vec![chat("a", None, 1), chat("b", None, 2)];
    let mut slow = known();
    slow[0].told.last = None;
    slow[0].record.last_activity = Some(NOW - 5);
    assert_eq!(step_at(&mut state, &slow, NOW, &list), None);
    assert!(!state.saved.own_order && read(&list) == OLD);
    state.own_order.listed = Instant::now().checked_sub(Duration::from_secs(21));
    assert_eq!(step_at(&mut state, &slow, NOW, &list), None);
    assert!(state.saved.own_order);
}

#[test]
fn a_copied_list_has_its_own_state_of_the_move() {
    let (folder, list) = Folder::with_old("copied");
    let mut state = started(&list);
    let source = folder.0.join("other.list.json");
    let copy = |state: &mut DeckUi| {
        std::fs::write(&list, OLD).expect("write");
        state.saved = serde_json::from_str(OLD).expect("a list");
        state.written = Some(state.saved.clone());
        copied(state, &list, &source);
    };
    copy(&mut state);
    assert_eq!(in_file(&list).groups[0].chats, SEEN);
    assert!(done_of(&list).exists());
    // With no chats yet it waits, and a start after that makes the move.
    state.chats.clear();
    copy(&mut state);
    assert!(!state.saved.own_order && !done_of(&list).exists());
    assert_eq!(started(&list).saved.groups[0].chats, SEEN);
    // The other app made the move, and an older version of it ran since.
    std::fs::write(done_of(&source), "{}").expect("write");
    copy(&mut state);
    assert!(state.saved.own_order);
    assert_eq!(state.saved.groups[0].chats, FORGOTTEN);
}

/// Groups, folded ones, favorites that stand in a group, sub-sessions, a
/// stand-in, hidden chats and ones that are not listed: as long used.
fn long_used() -> Deck {
    let mut chats = Vec::new();
    for (at, name) in ["Bakery", "Garden", "Radio"].iter().enumerate() {
        let folder = format!(r"E:\{at}\{name}");
        for n in 0..6 {
            let id = format!("{}{n}", name.to_lowercase());
            let mut one = chat(&id, Some(&folder), 3 + n);
            one.window = (n % 2 == 0).then(|| (100 + n as isize).into());
            chats.push(one);
        }
        for (sub, main) in [("x", 1), ("y", 1), ("z", 4)] {
            let id = format!("{}-{sub}", name.to_lowercase());
            chats.push(fork(&id, &format!("{}{main}", name.to_lowercase()), 9));
        }
    }
    let mut lost = fork("lost-sub", "lost-main", 9);
    lost.folder = Some(r"E:\1\Garden".into());
    chats.push(lost);
    chats.extend((0..5).map(|n| chat(&format!("loose{n}"), None, n)));
    chats.push(fork("loose-sub", "loose2", 9));
    let mut deck = Deck::new(chats, Settings::default());
    let saved = &mut deck.state.saved;
    saved.own_order = false;
    saved.shown_subs.remove("garden-z");
    for (at, group) in saved.groups.iter_mut().enumerate() {
        // An order nobody saw, with entries that are not in the list.
        group.chats.rotate_left(at + 1);
        group.chats.insert(2, format!("unlisted{at}"));
        group.chats.push(format!("unlisted-old{at}"));
    }
    // Written by a version that had sub-sessions as chats of their own.
    saved.groups[0].chats.insert(1, "loose-sub".into());
    saved.groups[1].chats.insert(0, "radio-x".into());
    saved.hidden = ["bakery2", "radio0", "loose4"].map(String::from).into();
    let ids: Vec<String> = deck
        .state
        .chats
        .iter()
        .map(|one| one.id.to_string())
        .collect();
    for (at, id) in ids.iter().enumerate().filter(|(at, _)| at % 4 != 3) {
        let ago = (at as u64 * 37) % 23;
        saved.messages.insert(id.clone(), NOW - ago * 60_000);
    }
    saved.messages.insert("unlisted1".into(), NOW - 90_000);
    fold_group(&mut deck.state.saved, "g3");
    deck.settings.favorites = ["garden3", "radio2", "loose1"].map(String::from).into();
    deck
}

#[test]
fn a_long_used_list_looks_the_same_after_the_update_and_after_the_next_start() {
    let folder = Folder::new("real");
    let list = folder.list();
    let mut deck = long_used();
    deck.build();
    save(&list, &deck.state.saved);
    let seen = |deck: &mut Deck| {
        deck.settle();
        let folded = deck.lines().iter().any(|line| match line {
            Line::Group(group) => group.folded && group.key == "g3",
            _ => false,
        });
        assert!(folded);
        let folded_too = {
            fold_group(&mut deck.state.saved, "g3");
            deck.settle();
            let lines = shape(&deck.lines());
            fold_group(&mut deck.state.saved, "g3");
            lines
        };
        deck.settle();
        (shape(&deck.lines()), folded_too)
    };
    let before = seen(&mut deck);
    assert!(before.1.len() > 25, "{:?}", before.1);
    let old = deck.state.saved.groups.clone();

    deck.state.written = Some(deck.state.saved.clone());
    deck.state.writable = true;
    begin(&mut deck.state, &list);
    deck.state.own_order.listed = Instant::now().checked_sub(Duration::from_secs(21));
    assert_eq!(step_at(&mut deck.state, &[], NOW, &list), None);
    assert!(deck.state.saved.own_order);
    assert_ne!(deck.state.saved.groups, old);
    assert_eq!(seen(&mut deck), before, "the update");
    let kept = deck.state.saved.groups[1].chats.clone();
    assert!(kept.contains(&"unlisted1".into()) && kept.contains(&"unlisted-old1".into()));

    let text = read(&list);
    let mut next = long_used();
    next.state.saved = in_file(&list);
    next.state.written = Some(next.state.saved.clone());
    next.state.writable = true;
    begin(&mut next.state, &list);
    assert!(!engine_order::wanted(&next.state.saved));
    assert_eq!(step_at(&mut next.state, &[], NOW, &list), None);
    assert_eq!(seen(&mut next), before, "the next start");
    assert_eq!(next.state.saved.groups, deck.state.saved.groups);
    assert_eq!(read(&list), text);
}
