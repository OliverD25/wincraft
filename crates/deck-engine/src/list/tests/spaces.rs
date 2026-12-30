//! What a row of an agent's spaces is picked by and opens, and the group
//! they had in the list before.

use super::super::spaces::{mark, SpaceLine, ThreadLine, GROUP_ID};
use super::*;
use crate::spaces::{Doing, Space, Thread};

#[test]
fn the_group_that_an_older_version_saved_goes_and_the_others_stay() {
    let chats = [chat("a", Some(r"E:\code\Alpha"), 1)];
    let mut saved = grouped(&chats);
    let group = Group {
        id: GROUP_ID.into(),
        name: "Spaces".into(),
        folded: true,
        ..Group::default()
    };
    saved.groups.insert(0, group);
    let text = text(&saved).expect("written");
    let read: Saved = serde_json::from_str(&text).expect("read");
    let names = |saved: &Saved| -> Vec<String> {
        saved
            .groups
            .iter()
            .map(|group| group.name.clone())
            .collect()
    };
    assert_eq!(names(&read), ["Spaces", "Alpha"]);
    assert_eq!(names(&arrange(&read, &chats, NOW)), ["Alpha"]);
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
        newest: Some(NOW),
        threads: vec![thread.clone()],
        link: "app://s".into(),
    };
    let row = SpaceLine::Thread(ThreadLine::new(&space, &thread));
    assert_eq!(row.key(), "s/t");
    assert_eq!((row.name(), row.link()), ("Water the beds", "app://s/t"));
    let row = SpaceLine::Space(space);
    assert_eq!(row.key(), "s");
    assert_eq!((row.name(), row.link()), ("Garden", "app://s"));
    assert_eq!(mark(Doing::Asks), Mark::AsksYou);
    assert_eq!(mark(Doing::Works), Mark::Working);
    assert_eq!(mark(Doing::Idle), Mark::Idle(Age::Fresh));
}
