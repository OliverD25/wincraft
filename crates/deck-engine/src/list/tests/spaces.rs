//! The group of an agent's spaces in the arrangement, and what a row of it
//! is picked by and opens.

use super::super::spaces::{mark, place, SpaceLine, ThreadLine, GROUP_ID};
use super::*;
use crate::spaces::{Doing, Space, Thread};

fn ids(saved: &Saved) -> Vec<&str> {
    saved.groups.iter().map(|g| g.name.as_str()).collect()
}

#[test]
fn the_group_gets_one_place_at_the_end_and_a_new_folder_comes_before_it() {
    let chats = [chat("a", Some(r"E:\code\Alpha"), 1)];
    let mut saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    place(&mut saved, "Spaces");
    place(&mut saved, "Another name");
    assert_eq!(ids(&saved), ["Alpha", "Spaces"]);
    let more = [chats[0].clone(), chat("b", Some(r"E:\code\Beta"), 2)];
    let saved = arrange(&saved, &more, NOW, DAY_MS);
    assert_eq!(saved.groups.last().unwrap().id, GROUP_ID);
    assert_eq!(saved.groups.len(), 3);
}

#[test]
fn an_empty_group_of_spaces_stays_where_the_user_put_it_and_folded() {
    let chats = [
        chat("a", Some(r"E:\code\Alpha"), 1),
        chat("b", Some(r"E:\code\Beta"), 2),
    ];
    let mut saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    place(&mut saved, "Spaces");
    saved.groups.swap(1, 2);
    saved.groups[1].folded = true;
    let again = arrange(&saved, &chats, NOW, DAY_MS);
    assert_eq!(again.groups[1].id, GROUP_ID);
    assert!(again.groups[1].folded);
}

#[test]
fn a_row_is_picked_by_its_ids_and_opens_its_own_link() {
    let thread = Thread {
        id: "t".into(),
        name: "Water the beds".into(),
        doing: Doing::Asks,
        since: Some(NOW),
        link: "app://s/t".into(),
    };
    let space = Space {
        id: "s".into(),
        name: "Garden".into(),
        doing: Doing::Works,
        as_of: NOW,
        threads: vec![thread.clone()],
        link: "app://s".into(),
    };
    let row = SpaceLine::Thread(ThreadLine::new(&space, &thread));
    assert_eq!(row.key().as_deref(), Some("s/t"));
    assert_eq!(
        (row.name(), row.link()),
        ("Water the beds", Some("app://s/t"))
    );
    let row = SpaceLine::Space(space);
    assert_eq!(row.key().as_deref(), Some("s"));
    assert_eq!((row.name(), row.link()), ("Garden", Some("app://s")));
    let row = SpaceLine::Says("No spaces".into());
    assert_eq!((row.key(), row.link()), (None, None));
    assert_eq!(mark(Doing::Asks), Mark::AsksYou);
    assert_eq!(mark(Doing::Works), Mark::Working);
    assert_eq!(mark(Doing::Idle), Mark::Idle(Age::Fresh));
}
