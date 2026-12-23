//! The lines of the list: groups, the fork tree, folds and the cold line.

use super::*;
use crate::chats::{Activity, Ask, ChatRecord, Doing, Wait};
use crate::list::listed::counts;

#[test]
fn groups_go_new_first_then_by_name_and_chats_by_creation() {
    let chats = vec![
        chat("z", Some(r"E:\b\zeta"), 1),
        chat("a2", Some(r"E:\a\Alpha"), 5),
        chat("a1", Some(r"E:\a\alpha"), 9),
        chat("n", None, 3),
        chat("a0", Some(r"E:\a\Alpha"), 2),
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(
        shape(&got),
        [
            "G New 1",
            "C n 0",
            "G Alpha 3",
            "C a0 0",
            "C a2 0",
            "C a1 0",
            "G zeta 1",
            "C z 0"
        ]
    );
}

#[test]
fn forks_hang_under_their_chat_with_tree_lines() {
    let chats = vec![
        chat("rust", Some(r"E:\code\WinCraft"), 1),
        fork("deck", "rust", 30),
        fork("design", "rust", 20),
        fork("coder", "design", 25),
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(
        shape(&got),
        [
            "G WinCraft 4",
            "C rust 0",
            "C design 1",
            "C coder 2",
            "C deck 1"
        ]
    );
    let design = chat_line(&got, "design");
    assert_eq!(design.fold, Fold::Open);
    assert!(!design.last);
    assert!(design.rails.is_empty());
    let coder = chat_line(&got, "coder");
    assert!(coder.last);
    assert_eq!(coder.rails, vec![true], "design's line goes on to deck");
    let deck = chat_line(&got, "deck");
    assert!(deck.last);
    assert_eq!(deck.fold, Fold::None);
    assert_eq!(chat_line(&got, "rust").fold, Fold::Open);
}

#[test]
fn a_folded_chat_shows_its_forks_most_urgent_status() {
    let mut chats = vec![
        Chat {
            mark: Mark::Working,
            ..chat("rust", Some(r"E:\code\WinCraft"), 1)
        },
        fork("design", "rust", 20),
        fork("coder", "design", 25),
    ];
    chats[2].mark = Mark::AsksYou;
    chats[2].since = Some(NOW - 7 * MIN);
    let view = View {
        saved: folded_chat("rust"),
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["G WinCraft 3", "C rust 0"]);
    let rust = chat_line(&got, "rust");
    assert_eq!(rust.fold, Fold::Folded(2));
    assert_eq!(rust.chat.mark, Mark::AsksYou);
    assert_eq!(rust.chat.since, Some(NOW - 7 * MIN));
}

#[test]
fn a_folded_group_shows_its_count_and_most_urgent_status() {
    let mut chats = vec![
        chat("a", Some(r"E:\NewsHQ"), 1),
        chat("b", Some(r"E:\NewsHQ"), 2),
    ];
    chats[1].mark = Mark::Background;
    let mut saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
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
    let got = lines(&chats, &archived, &View::default(), NOW);
    assert_eq!(
        shape(&got),
        [
            "G WinCraft 3",
            "S WinCraft Rust \u{b7} archived",
            "C other 1",
            "C deck 1",
            "S Chat not found",
            "C lost 1",
        ]
    );
    assert!(chat_line(&got, "deck").last);
    assert!(!chat_line(&got, "other").last);

    let view = View {
        saved: folded_chat("gone"),
        ..View::default()
    };
    let mut urgent = chats.clone();
    urgent[0].mark = Mark::Working;
    let got = lines(&urgent, &archived, &view, NOW);
    let stand_in = chat_line(&got, "gone");
    assert!(stand_in.stand_in);
    assert_eq!(stand_in.fold, Fold::Folded(2));
    assert_eq!(stand_in.chat.mark, Mark::Working);
}

#[test]
fn a_chat_that_names_itself_or_a_loop_still_shows_once() {
    let mut own = chat("self", Some(r"E:\x"), 1);
    own.parent = Some("self".into());
    let mut a = chat("a", Some(r"E:\x"), 2);
    a.parent = Some("b".into());
    let mut b = chat("b", Some(r"E:\x"), 3);
    b.parent = Some("a".into());
    let got = lines(&[own, a, b], &Archived::new(), &View::default(), NOW);
    let ids: Vec<String> = shape(&got);
    assert_eq!(ids.iter().filter(|line| line.starts_with("C ")).count(), 3);
    assert_eq!(ids[0], "G x 3");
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
        [
            "G WinCraft 2",
            "C rust 0",
            "C design 1",
            "> rust 1 1",
            "+ 2"
        ]
    );
    assert!(chat_line(&got, "design").last);
    assert_eq!(counts(&chats, true, &Default::default()), vec![]);
    chats[1].mark = Mark::Working;
    chats[3].mark = Mark::Working;
    assert_eq!(
        counts(&chats, true, &Default::default()),
        vec![(Mark::Working, 1)]
    );
    assert_eq!(
        counts(&chats, false, &Default::default()),
        vec![(Mark::Working, 2)]
    );
}

#[test]
fn chats_idle_over_a_day_fold_into_one_line_at_the_end() {
    let mut chats = vec![
        chat("live", Some(r"E:\a"), 1),
        cold("old1", Some(r"E:\a"), 1),
        cold("old9", Some(r"E:\b"), 9),
        cold("parent", Some(r"E:\a"), 4),
        fork("kid", "parent", 50),
    ];
    chats[4].folder = Some(r"E:\a".into());
    let view = View {
        fold_cold: true,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        ["G a 3", "C live 0", "C parent 0", "C kid 1", "~ 2"],
        "a cold chat with a fresh fork stays"
    );
    let Some(Line::Cold(line)) = got.last() else {
        panic!("the cold line");
    };
    assert_eq!(line.days, (1, 9));
    assert!(!line.open);

    let mut open = view.clone();
    open.saved.cold_open = true;
    let got = lines(&chats, &Archived::new(), &open, NOW);
    assert_eq!(&shape(&got)[4..], ["~ 2", "C old1 0", "C old9 0"]);

    let off = View::default();
    let got = lines(&chats, &Archived::new(), &off, NOW);
    assert!(!shape(&got).iter().any(|line| line.starts_with('~')));
}

#[test]
fn a_chat_dragged_from_the_cold_line_shows_in_its_group_for_a_day() {
    let chats = vec![
        chat("live", Some(r"E:\a"), 1),
        cold("old", Some(r"E:\a"), 3),
    ];
    let mut view = View {
        fold_cold: true,
        cold_ms: DAY_MS,
        ..View::default()
    };
    view.saved.warm.insert("old".into(), NOW - 1_000);
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["G a 2", "C live 0", "C old 0"]);

    view.saved.warm.insert("old".into(), NOW - DAY_MS);
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        ["G a 1", "C live 0", "~ 1"],
        "cold again after a day"
    );
}

#[test]
fn a_dragged_chat_stays_warm_for_the_cold_time() {
    let chats = vec![
        chat("live", Some(r"E:\a"), 1),
        cold("old", Some(r"E:\a"), 3),
    ];
    let mut view = View {
        fold_cold: true,
        cold_ms: 2 * DAY_MS,
        ..View::default()
    };
    view.saved.warm.insert("old".into(), NOW - DAY_MS);
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        ["G a 2", "C live 0", "C old 0"],
        "warm after 1 day"
    );

    view.saved.warm.insert("old".into(), NOW - 2 * DAY_MS);
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        ["G a 1", "C live 0", "~ 1"],
        "cold after 2 days"
    );
}

#[test]
fn the_cold_time_decides_which_idle_chats_go_to_the_cold_area() {
    const HOUR: u64 = 60 * MIN;
    let idle_for = |id: &str, hours: u64, cold_ms: u64| {
        let record = ChatRecord {
            id: id.into(),
            folder: Some(r"E:\code\WinCraft".into()),
            last_activity: Some(NOW - hours * HOUR),
            ..ChatRecord::default()
        };
        let idle = Activity {
            doing: Some(Doing::Idle),
            ..Activity::default()
        };
        Chat::new(&record, &idle, None, (NOW, cold_ms))
    };
    let list = |cold_ms: u64| {
        let chats = vec![idle_for("a", 30, cold_ms), idle_for("b", 50, cold_ms)];
        let view = View {
            fold_cold: true,
            cold_ms,
            ..View::default()
        };
        lines(&chats, &Archived::new(), &view, NOW)
    };
    let two_days = list(2 * DAY_MS);
    assert_eq!(shape(&two_days), ["G WinCraft 1", "C a 0", "~ 1"]);
    assert_eq!(
        chat_line(&two_days, "a").chat.mark,
        Mark::Idle(Age::Cooling)
    );
    let cold_days = two_days.iter().find_map(|line| match line {
        Line::Cold(cold) => Some(cold.days),
        _ => None,
    });
    assert_eq!(cold_days, Some((2, 2)), "50 h is 2 whole days");

    let one_day = list(DAY_MS);
    assert_eq!(
        shape(&one_day),
        ["~ 2"],
        "with 24 h the 30 h chat is cold too"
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
        counts(&chats, false, &Default::default()),
        vec![
            (Mark::NeedsApproval, 1),
            (Mark::Working, 2),
            (Mark::DoneNotSeen, 1)
        ]
    );
}

#[test]
fn a_folded_chat_says_when_a_fork_is_the_most_urgent() {
    let mut chats = vec![
        chat("rust", Some(r"E:\code\WinCraft"), 1),
        fork("design", "rust", 20),
    ];
    chats[0].text = Some("Last: Done.".into());
    chats[1].mark = Mark::NeedsApproval;
    chats[1].text = Some("Waits for your OK to run a command".into());
    let view = View {
        saved: folded_chat("rust"),
        ..View::default()
    };
    let lines = lines(&chats, &Archived::new(), &view, NOW);
    let rust = chat_line(&lines, "rust");
    assert_eq!(rust.chat.mark, Mark::NeedsApproval);
    assert_eq!(
        rust.chat.text.as_deref(),
        Some("A fork needs approval: Waits for your OK to run a command")
    );
    // Open, each keeps its own line.
    let lines = crate::list::model::lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(
        chat_line(&lines, "rust").chat.text.as_deref(),
        Some("Last: Done.")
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
