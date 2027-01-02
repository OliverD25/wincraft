//! The family of a chat, for the page Sessions.

use std::collections::HashSet;
use std::sync::Arc;

use super::*;
use crate::chats::ChatRecord;
use crate::list::kin::{kin, Came, Given, Kin, Member, FOLDER_MOST};
use crate::list::outside::Attic;

const GARDEN: &str = r"E:\code\Garden";

fn open(id: &str) -> Chat {
    Chat {
        window: Some(7.into()),
        ..chat(id, Some(GARDEN), 1)
    }
}

fn sub(id: &str, parent: &str, days: u64) -> Chat {
    Chat {
        since: Some(NOW - days * DAY_MS),
        folder: Some(GARDEN.to_lowercase()),
        ..fork(id, parent, 2)
    }
}

fn gone(id: &str, parent: &str, started: bool) -> (String, ChatRecord) {
    let record = ChatRecord {
        id: id.into(),
        title: format!("Old {id}"),
        parent: Some(parent.into()),
        started,
        archived: true,
        last_activity: Some(NOW - 8 * DAY_MS),
        ..ChatRecord::default()
    };
    (id.to_string(), record)
}

/// The shop, its sub-sessions, and two chats of the folder with no link.
fn shop() -> Vec<Chat> {
    vec![
        open("shop"),
        sub("design", "shop", 1),
        sub("feed", "shop", 0),
        sub("price", "feed", 6),
        Chat {
            since: Some(NOW - 4 * DAY_MS),
            ..chat("texts", Some(GARDEN), 1)
        },
        Chat {
            since: Some(NOW - 40 * DAY_MS),
            ..chat("ancient", Some(GARDEN), 1)
        },
        Chat {
            folder: Some(r"E:\code\law".into()),
            ..open("law")
        },
    ]
}

fn view(saved: Saved) -> View {
    let attic = [
        gone("old1", "shop", true),
        gone("old2", "old1", false),
        gone("other", "law", false),
    ];
    View {
        only_open: true,
        attic: Arc::new(Attic::from(attic)),
        saved,
        ..View::default()
    }
}

fn of(id: &str, chats: &[Chat], view: &View, stays: Option<&str>) -> Kin {
    let given = Given {
        chats,
        archived: &Archived::new(),
        started: &HashSet::from(["feed".to_string()]),
        view,
        times: (NOW, 2 * DAY_MS),
        stays,
    };
    kin(id, &given)
}

fn names(part: &[Member]) -> Vec<&str> {
    part.iter().map(|one| one.chat.id.key()).collect()
}

/// The same with no window for the shop: it is not in the list.
fn closed() -> Vec<Chat> {
    let mut chats = shop();
    chats[0].window = None;
    chats
}

#[test]
fn every_one_of_a_listed_chat_is_in_the_list() {
    let kin = of("shop", &shop(), &view(Saved::default()), None);
    assert!(kin.outside.is_empty() && kin.missing() == 0);
    assert_eq!(names(&kin.inside), ["feed", "design", "price"]);
}

/// Also one with a window, which is in the list for its own reason.
#[test]
fn a_hidden_one_is_among_the_hidden_ones_only() {
    let mut chats = shop();
    chats[1].window = Some(8.into());
    let saved = Saved {
        not_needed: BTreeSet::from(["design".to_string()]),
        ..Saved::default()
    };
    let kin = of("shop", &chats, &view(saved), None);
    assert_eq!(names(&kin.inside), ["feed", "price"]);
    assert_eq!(names(&kin.unneeded), ["design"]);
}

#[test]
fn the_parts_of_a_family() {
    let kin = of("shop", &closed(), &view(Saved::default()), None);
    assert_eq!(kin.main, None);
    assert_eq!(names(&kin.outside), ["feed", "design", "price"]);
    assert!(kin.inside.is_empty());
    assert_eq!(names(&kin.folder), ["texts"]);
    assert_eq!(kin.older, 1, "quiet for more than 30 days");
    assert_eq!(names(&kin.archived), ["old1", "old2"]);
    assert_eq!(kin.missing(), 3);
    let came = |part: &[Member]| -> Vec<(Came, bool)> {
        part.iter().map(|one| (one.came, one.direct)).collect()
    };
    assert_eq!(
        came(&kin.outside),
        [
            (Came::Started, true),
            (Came::Forked, true),
            (Came::Forked, false)
        ]
    );
    assert_eq!(
        came(&kin.archived),
        [(Came::Started, true), (Came::Forked, false)]
    );
    assert_eq!(kin.folder[0].came, Came::Opened);
}

#[test]
fn a_sub_session_shows_the_family_of_its_main_chat() {
    let whole = of("shop", &shop(), &view(Saved::default()), None);
    for id in ["feed", "price", "design"] {
        let mut kin = of(id, &shop(), &view(Saved::default()), None);
        let main = kin.main.take().expect("its main chat");
        assert_eq!(main.chat.id, "shop");
        assert!(main.in_list && !main.direct);
        assert_eq!(kin, whole, "{id}");
    }
}

#[test]
fn a_mark_moves_it_away_unless_it_was_made_now() {
    let saved = Saved {
        not_needed: BTreeSet::from(["feed".to_string(), "texts".to_string()]),
        ..Saved::default()
    };
    let kin = of("shop", &closed(), &view(saved.clone()), None);
    assert_eq!(names(&kin.outside), ["design", "price"]);
    assert_eq!(names(&kin.folder), [] as [&str; 0]);
    assert_eq!(names(&kin.unneeded), ["feed", "texts"]);
    let kin = of("shop", &closed(), &view(saved), Some("feed"));
    assert_eq!(names(&kin.outside), ["feed", "design", "price"]);
    assert!(kin.outside[0].unneeded);
    assert_eq!(kin.missing(), 2);
    assert_eq!(names(&kin.unneeded), ["texts"]);
}

#[test]
fn a_chat_with_nobody_has_no_family() {
    let mut chats = shop();
    let mut bare = view(Saved::default());
    assert!(!of("law", &chats, &bare, None).is_empty(), "one archived");
    bare.attic = Arc::default();
    assert!(of("law", &chats, &bare, None).is_empty());
    assert!(of("nobody", &chats, &bare, None).is_empty());
    let mut no_folder = open("bare");
    no_folder.folder = None;
    chats.push(no_folder.clone());
    chats.push(Chat {
        id: "bare2".into(),
        ..no_folder
    });
    assert!(of("bare", &chats, &bare, None).is_empty());
}

#[test]
fn an_archived_main_chat_has_a_row() {
    let chats = vec![sub("one", "gone", 1), sub("two", "gone", 1)];
    let archived = Archived::from([("gone".to_string(), "Garden plan".to_string())]);
    let given = Given {
        chats: &chats,
        archived: &archived,
        started: &HashSet::new(),
        view: &view(Saved::default()),
        times: (NOW, DAY_MS),
        stays: None,
    };
    let kin = kin("one", &given);
    let main = kin.main.expect("a row");
    assert_eq!(main.chat.title, "Garden plan \u{b7} archived");
    assert_eq!(main.chat.away, Some(Away::Archived));
    assert_eq!(names(&kin.outside), ["one", "two"]);
}

#[test]
fn loops_end_and_the_folder_has_at_most_twenty() {
    let mut chats = vec![sub("a", "b", 1), sub("b", "a", 1), sub("c", "b", 1)];
    let bare = View {
        only_open: true,
        ..View::default()
    };
    for id in ["a", "b", "c"] {
        let kin = of(id, &chats, &bare, None);
        let main = kin.main.as_ref().map_or(id, |main| main.chat.id.key());
        assert_eq!(main, "a", "{id}");
    }
    chats = (0..30)
        .map(|at| Chat {
            since: Some(NOW - at * MIN),
            ..chat(&format!("c{at}"), Some(GARDEN), 1)
        })
        .collect();
    let kin = of("c0", &chats, &bare, None);
    assert_eq!((kin.folder.len(), kin.older), (FOLDER_MOST, 9));
    assert_eq!(kin.folder[0].chat.id, "c1");
}
