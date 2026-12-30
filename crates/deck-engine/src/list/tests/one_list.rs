//! The move from the old list, where every chat stood in a group, to the
//! user's own groups and "All chats".

use super::*;
use crate::list::one_list::{apply, had_groups, wanted};
use crate::list::order::ALL_ID;

const PINS: &str = "home2/-home-x/1";

/// A list as an older version saved it: an automatic folder group left
/// alone, one of each kind the user changed, "New", a group made by hand,
/// and the place of the spaces.
const OLD: &str = r#"{
  "version": 1,
  "groups": [
    {"id": "new", "name": "New", "folded": true, "chats": ["n1", "n2", "hid"]},
    {"id": "g1", "name": "Alpha", "folder": "e:\\code\\alpha", "chats": ["a1", "fav", "cold"]},
    {"id": "g2", "name": "My beta", "folder": "e:\\code\\beta", "keep": true, "chats": ["b1", "favb"]},
    {"id": "g3", "name": "Gamma", "folder": "e:\\code\\gamma", "colour": "red", "keep": true, "chats": ["c1"]},
    {"id": "g4", "name": "Delta", "folder": "e:\\code\\delta", "icon": "X", "chats": ["d1", "gone"]},
    {"id": "spaces", "name": "Projects"},
    {"id": "g5", "name": "By hand", "keep": true, "folded": true, "chats": ["h1", "coldh"]},
    {"id": "g6", "name": "Empty", "keep": true, "chats": []}
  ],
  "folded_chats": ["a1"],
  "hidden": ["hid", "h1"],
  "pinned": ["home2/-home-x/1"],
  "favorites_ready": true,
  "favorites_folded": true,
  "cold_open": true,
  "gone": {"gone": 5},
  "warm": {"cold": 7},
  "notes": {"n1": "a note"},
  "kept": {"n2": "Kept"},
  "icons": {"a1": "Y"}
}"#;

fn old() -> Saved {
    serde_json::from_str(OLD).expect("read")
}

fn names(saved: &Saved) -> Vec<String> {
    let one = |g: &Group| format!("{} {}: {}", g.id, g.name, g.chats.join(" "));
    saved.groups.iter().map(one).collect()
}

#[test]
fn only_the_groups_the_user_did_not_touch_go() {
    let mut saved = old();
    assert!(wanted(&saved) && had_groups(&saved));
    apply(&mut saved);
    assert_eq!(
        names(&saved),
        [
            "g2 My beta: b1 favb",
            "g3 Gamma: c1",
            "g4 Delta: d1 gone",
            "spaces Projects: ",
            "g5 By hand: h1 coldh",
            "g6 Empty: "
        ]
    );
    assert!(saved.groups[4].folded && saved.groups[1].colour == Some(Colour::Red));
    assert!(!wanted(&saved), "once");
    let after = saved.clone();
    apply(&mut saved);
    assert_eq!(saved, after, "a second time changes nothing");
}

#[test]
fn nothing_else_the_user_set_changes() {
    let (before, mut saved) = (old(), old());
    apply(&mut saved);
    let back = Saved {
        groups: before.groups.clone(),
        one_list: false,
        ..saved.clone()
    };
    assert_eq!(back, before);
    assert!(saved.pinned.contains(PINS) && saved.hidden.contains("hid"));
}

#[test]
fn every_chat_is_still_listed_once() {
    let ids = [
        "n1", "n2", "hid", "a1", "fav", "cold", "b1", "favb", "c1", "d1", "h1", "coldh",
    ];
    let mut chats: Vec<Chat> = ids.iter().map(|id| chat(id, None, 1)).collect();
    chats[5] = cold("cold", None, 9);
    chats[11] = cold("coldh", None, 9);
    let mut saved = old();
    apply(&mut saved);
    saved.groups[4].folded = false;
    saved.favorites_folded = false;
    let view = View {
        saved,
        hidden_open: true,
        favorites: vec!["favb".into(), "fav".into()],
        ..View::default()
    };
    let got = shape(&lines(&chats, &Archived::new(), &view, NOW));
    assert_eq!(
        got,
        [
            "G Favorites 2",
            "C favb 0",
            "C fav 0",
            "G My beta 1",
            "C b1 0",
            "G Gamma 1",
            "C c1 0",
            "G Delta 1",
            "C d1 0",
            "G By hand 1",
            "C coldh 0",
            "G Empty 0",
            "G All chats 4",
            "C a1 0",
            "C n1 0",
            "C n2 0",
            "C cold 0",
            "H 2",
            "C h1 0",
            "C hid 0"
        ]
    );
}

#[test]
fn the_group_new_stays_only_when_the_user_gave_it_a_look_or_a_name() {
    let with = |change: &dyn Fn(&mut Group)| {
        let mut saved = old();
        change(&mut saved.groups[0]);
        apply(&mut saved);
        let first = saved.groups.remove(0);
        (first.id, first.name)
    };
    let new = ("g1".to_string(), "New".to_string());
    assert_eq!(with(&|g| g.colour = Some(Colour::Blue)), new);
    assert_eq!(with(&|g| g.icon = Some("X".into())), new);
    let named = with(&|g| g.name = "Payments".into());
    assert_eq!(named, ("g1".to_string(), "Payments".to_string()));
    // A colour that was taken away again leaves only this mark.
    assert_eq!(with(&|g| g.keep = true).1, "My beta");
}

#[test]
fn it_waits_until_the_pinned_chats_are_favorites() {
    let mut saved = old();
    saved.favorites_ready = false;
    assert!(!wanted(&saved));
}

#[test]
fn a_list_an_older_version_wrote_in_between_is_moved_again() {
    let mut saved = old();
    apply(&mut saved);
    // It does not know the mark, and puts new chats into "New" again.
    saved.one_list = false;
    let new = Group {
        id: "new".into(),
        name: "New".into(),
        chats: vec!["n1".into()],
        ..Group::default()
    };
    let mine = saved.groups.clone();
    saved.groups.insert(0, new);
    assert!(wanted(&saved));
    apply(&mut saved);
    assert_eq!(saved.groups, mine);
    assert!(saved.groups.iter().all(|group| group.id != ALL_ID));
}
