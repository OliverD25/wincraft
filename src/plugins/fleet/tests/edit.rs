//! The user's changes to the arrangement. None of them may lose a chat.

use super::*;
use crate::plugins::fleet::edit::*;
use crate::plugins::fleet::order::ALL_ID;

const WC: &str = r"E:\code\WinCraft";
const NEWS: &str = r"E:\NewsHQ";

fn names(saved: &Saved) -> Vec<String> {
    saved
        .groups
        .iter()
        .map(|g| format!("{}: {}", g.name, g.chats.join(" ")))
        .collect()
}

fn start() -> (Vec<Chat>, Saved) {
    let chats = vec![
        chat("a", Some(WC), 1),
        chat("b", Some(WC), 2),
        chat("c", Some(WC), 3),
        chat("n", Some(NEWS), 4),
    ];
    let saved = grouped(&chats);
    (chats, saved)
}

fn group_id(saved: &Saved, name: &str) -> String {
    saved
        .groups
        .iter()
        .find(|g| g.name == name)
        .map(|g| g.id.clone())
        .expect("the group")
}

#[test]
fn a_chat_moves_into_a_group_and_out_of_it() {
    let (_, mut saved) = start();
    let news = group_id(&saved, "NewsHQ");
    move_to(&mut saved, "a", &news);
    assert_eq!(names(&saved), ["NewsHQ: n a", "WinCraft: b c"]);
    assert_eq!(group_of(&saved, "a"), news);
    move_to(&mut saved, "a", ALL_ID);
    assert_eq!(names(&saved), ["NewsHQ: n", "WinCraft: b c"]);
    assert_eq!(group_of(&saved, "a"), ALL_ID);
    move_to(&mut saved, "a", &news);
    move_to(&mut saved, "a", &news);
    assert_eq!(names(&saved), ["NewsHQ: n a", "WinCraft: b c"], "once");
    // A group that does not exist: nothing changes.
    let before = saved.clone();
    move_to(&mut saved, "a", "nope");
    assert_eq!(saved, before);
}

#[test]
fn moving_a_chat_leaves_the_old_pins_alone() {
    // Pins are only server chats' now: a move neither pins nor unpins.
    let (_, mut saved) = start();
    saved.pinned.insert("c".into());
    let news = group_id(&saved, "NewsHQ");
    move_to(&mut saved, "a", &news);
    move_to(&mut saved, "c", &news);
    assert!(!saved.pinned.contains("a") && saved.pinned.contains("c"));
}

#[test]
fn hide_fold_rename_and_colour_change_only_the_list() {
    let (_, mut saved) = start();
    hide(&mut saved, "a", true);
    assert!(saved.hidden.contains("a"));
    hide(&mut saved, "a", false);
    assert!(saved.hidden.is_empty());
    fold_chat(&mut saved, "a");
    assert!(saved.folded_chats.contains("a"));
    fold_chat(&mut saved, "a");
    assert!(saved.folded_chats.is_empty());
    let wc = group_id(&saved, "WinCraft");
    fold_group(&mut saved, &wc);
    assert!(saved.groups[1].folded);
    fold_all(&mut saved, false);
    assert!(saved.groups.iter().all(|g| !g.folded) && !saved.all_folded);
    fold_all(&mut saved, true);
    assert!(saved.groups.iter().all(|g| g.folded) && saved.all_folded);
    fold_group(&mut saved, ALL_ID);
    assert!(!saved.all_folded);
    rename(&mut saved, &wc, "   ");
    assert_eq!(saved.groups[1].name, "WinCraft");
    rename(&mut saved, &wc, "  Rust work ");
    assert_eq!(saved.groups[1].name, "Rust work");
    assert!(saved.groups[1].keep);
    colour(&mut saved, &wc, Some(Colour::Blue));
    assert_eq!(saved.groups[1].colour, Some(Colour::Blue));
}

#[test]
fn a_new_group_sits_below_its_group_and_can_take_a_chat() {
    let (_, mut saved) = start();
    let news = group_id(&saved, "NewsHQ");
    let id = new_group(&mut saved, Some(&news), Some("b"));
    assert_eq!(
        names(&saved),
        ["NewsHQ: n", "New group: b", "WinCraft: a c"]
    );
    assert!(saved.groups[1].keep);
    assert_ne!(id, news);
    let last = new_group(&mut saved, None, None);
    assert_eq!(saved.groups.last().map(|g| g.id.clone()), Some(last));
}

#[test]
fn groups_move_by_drag_and_one_step_at_a_time() {
    let (_, mut saved) = start();
    let news = group_id(&saved, "NewsHQ");
    let wc = group_id(&saved, "WinCraft");
    place_group(&mut saved, &news, &GroupSpot::End);
    assert_eq!(names(&saved), ["WinCraft: a b c", "NewsHQ: n"]);
    place_group(&mut saved, &news, &GroupSpot::Before(wc.clone()));
    assert_eq!(names(&saved), ["NewsHQ: n", "WinCraft: a b c"]);
    step_group(&mut saved, &wc, true);
    assert_eq!(names(&saved), ["WinCraft: a b c", "NewsHQ: n"]);
    step_group(&mut saved, &wc, true);
    assert_eq!(names(&saved), ["WinCraft: a b c", "NewsHQ: n"]);
    step_group(&mut saved, &news, false);
    assert_eq!(names(&saved), ["WinCraft: a b c", "NewsHQ: n"]);
}

#[test]
fn ungroup_leaves_its_chats_in_all_chats_and_loses_none() {
    let (chats, mut saved) = start();
    let wc = group_id(&saved, "WinCraft");
    ungroup(&mut saved, &wc);
    ungroup(&mut saved, ALL_ID);
    assert_eq!(names(&saved), ["NewsHQ: n"]);
    let view = View {
        saved: arrange(&saved, &chats, NOW),
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        [
            "G NewsHQ 1",
            "C n 0",
            "G All chats 3",
            "C a 0",
            "C b 0",
            "C c 0"
        ]
    );
}

#[test]
fn an_empty_group_the_user_made_shows_unless_only_open_windows_is_on() {
    let chats = vec![chat("a", Some(WC), 1)];
    let mut saved = grouped(&chats);
    new_group(&mut saved, None, None);
    let mut view = View {
        saved,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["G WinCraft 1", "C a 0", "G New group 0"]);
    view.only_open = true;
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["+ 1"], "only the Add line, for the chat");
}
