//! The lines of the list: groups, stand-ins, and folds.

use super::*;
use crate::chats::{Activity, Ask, ChatRecord, Doing, Wait};
use crate::list::listed::{counts, in_list};

#[test]
fn the_users_groups_come_first_and_all_other_chats_after_them() {
    let chats = vec![
        chat("z", Some(r"E:\b\zeta"), 1),
        chat("a2", Some(r"E:\a\Alpha"), 5),
        chat("n", None, 3),
        chat("a0", Some(r"E:\a\Alpha"), 2),
    ];
    let mut saved = grouped(&chats[..2]);
    saved.groups.reverse();
    let mut view = View {
        saved,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        [
            "G zeta 1",
            "C z 0",
            "G Alpha 1",
            "C a2 0",
            "G All chats 2",
            "C a0 0",
            "C n 0"
        ],
        "a chat of a group's project does not go into the group by itself"
    );
    view.saved.all_folded = true;
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got)[4..], ["G All chats 2"]);
}

#[test]
fn a_folded_group_shows_its_count_and_most_urgent_status() {
    let mut chats = vec![
        chat("a", Some(r"E:\NewsHQ"), 1),
        chat("b", Some(r"E:\NewsHQ"), 2),
    ];
    chats[1].mark = Mark::Background;
    let mut saved = grouped(&chats);
    saved.groups[0].folded = true;
    let view = View {
        saved,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["G NewsHQ 2"]);
    let Line::Group(group) = &got[0] else {
        panic!("a group");
    };
    assert!(group.folded);
    assert_eq!(group.roll, Mark::Background);
}

#[test]
fn a_fork_of_an_archived_or_missing_chat_keeps_a_stand_in() {
    let chats = vec![
        fork("deck", "gone", 30),
        fork("other", "gone", 10),
        fork("lost", "never", 40),
    ];
    let archived = Archived::from([("gone".to_string(), "WinCraft Rust".to_string())]);
    let view = View {
        saved: all_subs(&chats, Saved::default()),
        ..View::default()
    };
    let got = lines(&chats, &archived, &view, NOW);
    assert_eq!(
        shape(&got),
        [
            "G All chats 2",
            "S WinCraft Rust \u{b7} archived",
            "C other 1",
            "C deck 1",
            "S Chat not found",
            "C lost 1",
        ]
    );
}

#[test]
fn a_chat_that_names_itself_or_a_loop_still_shows_once() {
    let mut own = chat("self", Some(r"E:\x"), 1);
    own.parent = Some("self".into());
    let mut a = chat("a", Some(r"E:\x"), 2);
    a.parent = Some("b".into());
    let mut b = chat("b", Some(r"E:\x"), 3);
    b.parent = Some("a".into());
    let chats = [own, a, b];
    let view = View {
        saved: all_subs(&chats, Saved::default()),
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    let ids: Vec<String> = shape(&got);
    assert_eq!(ids.iter().filter(|line| line.starts_with("C ")).count(), 3);
    assert_eq!(ids[0], "G All chats 2");
}

#[test]
fn only_open_windows_keeps_the_chats_above_an_open_one() {
    let mut chats = vec![
        chat("rust", Some(r"E:\code\WinCraft"), 1),
        fork("design", "rust", 20),
        fork("deck", "rust", 30),
        chat("other", Some(r"E:\code\Other"), 2),
    ];
    chats[1].window = Some(5.into());
    let view = View {
        only_open: true,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        ["G All chats 1", "C rust 0", "C design 1", "C deck 1", "+ 1"],
        "the fork's window keeps it, and with it the quiet fork"
    );
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(true, Saved::default()))),
        vec![]
    );
    chats[1].mark = Mark::Working;
    chats[3].mark = Mark::Working;
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(true, Saved::default()))),
        vec![(Mark::Working, 1)]
    );
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(false, Saved::default()))),
        vec![(Mark::Working, 2)]
    );
}

#[test]
fn a_chat_that_is_idle_for_long_stands_among_the_others() {
    let chats = vec![
        cold("old9", Some(r"E:\b"), 9),
        chat("live", Some(r"E:\a"), 1),
        cold("old1", None, 1),
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(
        shape(&got),
        ["G All chats 3", "C live 0", "C old1 0", "C old9 0"]
    );
}

#[test]
fn the_header_counts_only_the_marks_it_shows_in_its_order() {
    let mut chats: Vec<Chat> = (0..5).map(|n| chat(&n.to_string(), None, n)).collect();
    chats[0].mark = Mark::DoneNotSeen;
    chats[1].mark = Mark::Working;
    chats[2].mark = Mark::NeedsApproval;
    chats[3].mark = Mark::Working;
    chats[4].mark = Mark::Failed;
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(false, Saved::default()))),
        vec![
            (Mark::NeedsApproval, 1),
            (Mark::Working, 2),
            (Mark::DoneNotSeen, 1)
        ]
    );
}

#[test]
fn a_chats_status_comes_from_its_wait_then_from_what_its_agent_does() {
    let record = ChatRecord {
        id: "a".into(),
        title: "A chat".into(),
        last_activity: Some(NOW - 90 * MIN),
        ..ChatRecord::default()
    };
    let does = |doing: Option<Doing>, jobs: usize| Activity {
        doing,
        since: Some(NOW - 5 * MIN),
        jobs,
    };
    let of = |activity: Activity, wait: Option<Wait>| {
        let chat = Chat::new(&record, &activity, wait.as_ref(), (NOW, DAY_MS));
        (chat.mark, chat.since, chat.jobs)
    };
    let began = Some(NOW - 5 * MIN);
    let last = record.last_activity;
    let idle = Mark::Idle(Age::Cooling);
    let working = does(Some(Doing::Working), 0);
    assert_eq!(of(working, None), (Mark::Working, began, 0));
    let background = does(Some(Doing::Background), 2);
    assert_eq!(of(background, None), (Mark::Background, began, 2));
    assert_eq!(of(does(Some(Doing::Idle), 0), None), (idle, last, 0));
    // Nothing known: an hour without activity means idle.
    assert_eq!(of(does(None, 0), None), (idle, last, 0));

    let wait = |ask: Ask| {
        Some(Wait {
            ask,
            text: Some("Which one?".into()),
            since: NOW - MIN,
        })
    };
    let asked = Some(NOW - MIN);
    assert_eq!(
        of(background, wait(Ask::Question)),
        (Mark::AsksYou, asked, 0)
    );
    assert_eq!(
        of(working, wait(Ask::Approval)),
        (Mark::NeedsApproval, asked, 0)
    );
    let question = wait(Ask::Question);
    let chat = Chat::new(&record, &working, question.as_ref(), (NOW, DAY_MS));
    assert_eq!(chat.text.as_deref(), Some("Which one?"));
    assert_eq!(chat.created, NOW - 90 * MIN, "no time of its own");

    let fresh = ChatRecord {
        last_activity: Some(NOW - 5 * MIN),
        ..ChatRecord::default()
    };
    let chat = Chat::new(&fresh, &does(None, 0), None, (NOW, DAY_MS));
    assert_eq!((chat.mark, chat.since), (Mark::Unknown, None));
}
