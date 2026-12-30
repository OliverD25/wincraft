//! The first start with the list "All chats": the copy of the old file,
//! what the user is told, and a file that cannot be copied.

use std::path::{Path, PathBuf};

use super::*;
use crate::plugins::fleet::one_list::step_at;
use crate::plugins::fleet::window::DeckUi;

/// A folder of its own for one test, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("wincraft-one-list-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a folder");
        Self(path)
    }

    fn list(&self) -> PathBuf {
        self.0.join("fleet.list.json")
    }

    fn copy(&self) -> PathBuf {
        self.0.join("fleet.list.before-one-list.json")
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
  "cold_open": true,
  "groups": [
    { "id": "new", "name": "New", "chats": ["n"] },
    { "id": "g1", "name": "Alpha", "folder": "e:\\a\\alpha", "chats": ["a"] },
    { "id": "g2", "name": "Mine", "keep": true, "chats": ["m"] }
  ]
}"#;

/// The state after a start with this file.
fn started(path: &Path) -> DeckUi {
    let (saved, writable) = load(path).start();
    let mut state = DeckUi::default();
    (state.saved, state.writable) = (saved, writable);
    state
}

fn names(state: &DeckUi) -> Vec<&str> {
    let groups = state.saved.groups.iter();
    groups.map(|group| group.name.as_str()).collect()
}

#[test]
fn the_old_list_is_copied_before_the_change_and_the_user_is_told_once() {
    let folder = Folder::new("copied");
    std::fs::write(folder.list(), OLD).expect("write");
    let mut state = started(&folder.list());
    let told = step_at(&mut state, &folder.list()).expect("a notice");
    assert!(
        told.contains("All chats") && told.contains("before-one-list"),
        "{told}"
    );
    assert_eq!(names(&state), ["Mine"]);
    assert!(state.writable);
    let read = |path: &Path| std::fs::read_to_string(path).expect("read");
    assert_eq!(read(&folder.copy()), OLD, "byte for byte");
    assert_eq!(read(&folder.list()), OLD, "the list is saved later");

    // An older version ran in between: moved again, with the first copy
    // left alone and no second notice.
    let later = OLD.replace("Mine", "Later");
    std::fs::write(folder.list(), &later).expect("write");
    let mut state = started(&folder.list());
    assert_eq!(step_at(&mut state, &folder.list()), None);
    assert_eq!(names(&state), ["Later"]);
    assert_eq!(read(&folder.copy()), OLD);
}

#[test]
fn a_file_that_cannot_be_copied_stays_as_it_is_and_the_user_is_told() {
    let folder = Folder::new("refused");
    // The list is a folder here, so nobody can read it as a file.
    std::fs::create_dir_all(folder.list()).expect("a folder");
    let mut state = DeckUi::default();
    state.saved = serde_json::from_str(OLD).expect("read");
    state.writable = true;
    let told = step_at(&mut state, &folder.list()).expect("a notice");
    assert!(told.contains("not saved"), "{told}");
    assert!(!state.writable, "nothing is written in this run");
    assert_eq!(names(&state), ["Mine"], "the new order still shows");
    assert!(!folder.copy().exists());
}

#[test]
fn a_new_list_needs_no_copy_and_no_notice() {
    let folder = Folder::new("fresh");
    let mut state = started(&folder.list());
    state.saved.favorites_ready = true;
    assert_eq!(step_at(&mut state, &folder.list()), None);
    assert!(state.saved.one_list && state.writable);
    assert!(!folder.copy().exists());
}
