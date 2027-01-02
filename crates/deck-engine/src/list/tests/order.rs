//! Which message moves a chat up, and what the order is then.

use super::*;
use crate::agent::{AgentChat, End, Last, Told};
use crate::chats::{Activity, Ask, ChatRecord, Doing, Wait};
use crate::list::order::{note, times, Times};
use crate::snapshot::Shown;

fn known(id: &str, doing: Doing, end: Option<End>) -> AgentChat {
    AgentChat {
        record: ChatRecord {
            id: id.into(),
            last_activity: Some(NOW),
            ..ChatRecord::default()
        },
        told: Told {
            activity: Activity {
                doing: Some(doing),
                ..Activity::default()
            },
            last: end.map(|end| Last {
                end,
                ..Last::default()
            }),
            asked_at: Some(NOW - 60 * MIN),
            turned_at: Some(NOW - 10 * MIN),
            focused_at: Some(NOW),
            ..Told::default()
        },
    }
}

/// How many minutes ago the last message of this one chat came.
fn ago(chat: AgentChat, wait: Option<u64>, before: Option<u64>) -> Option<u64> {
    let mut saved = Saved::default();
    let id = chat.record.id.to_string();
    if let Some(before) = before {
        saved.messages.insert(id.clone(), NOW - before * MIN);
    }
    let shown = wait.map(|since| Shown {
        chat: chat.record.id.clone(),
        window: None,
        wait: Some(Wait {
            ask: Ask::Approval,
            text: None,
            since: NOW - since * MIN,
        }),
    });
    note(&mut saved, &[chat], shown.as_slice(), NOW);
    saved.messages.get(&id).map(|at| (NOW - at) / MIN)
}

#[test]
fn a_message_a_reply_and_a_question_count_and_a_step_of_work_does_not() {
    let works = known("a", Doing::Working, Some(End::ToolDone));
    assert_eq!(
        ago(works.clone(), None, None),
        Some(60),
        "what the user sent"
    );
    assert_eq!(ago(works.clone(), Some(3), None), Some(3), "it asks");
    let done = known("a", Doing::Idle, Some(End::Replied));
    assert_eq!(ago(done, None, None), Some(10), "the reply is finished");
    let jobs = known("a", Doing::Background, Some(End::Replied));
    assert_eq!(ago(jobs, None, None), Some(10), "its jobs still run");
    for end in [End::Interrupted, End::Failed, End::ToolCalled] {
        let stopped = known("a", Doing::Idle, Some(end));
        assert_eq!(ago(stopped, None, None), Some(60), "{end:?} is no reply");
    }
    assert_eq!(ago(works, None, Some(5)), Some(5), "a time never goes back");
}

#[test]
fn until_the_last_turn_is_read_the_time_from_before_holds() {
    let unread = known("a", Doing::Idle, None);
    assert_eq!(
        ago(unread.clone(), None, None),
        Some(10),
        "the best there is"
    );
    assert_eq!(ago(unread.clone(), None, Some(30)), Some(30));
    let mut old = unread;
    old.told.turned_at = Some(NOW - 2 * DAY_MS);
    old.told.asked_at = None;
    let days = 2 * 24 * 60;
    assert_eq!(ago(old, None, Some(days + 5)), Some(days), "never read");
    let nothing = AgentChat {
        told: Told::default(),
        ..known("a", Doing::Idle, None)
    };
    assert_eq!(
        ago(nothing.clone(), None, None),
        None,
        "a guess is not kept"
    );
    assert_eq!(ago(nothing, None, Some(7)), Some(7));
}

#[test]
fn a_time_ahead_of_the_clock_is_now_and_an_old_one_is_dropped() {
    let mut ahead = known("a", Doing::Working, None);
    ahead.told.asked_at = Some(NOW + DAY_MS);
    assert_eq!(ago(ahead, None, None), Some(0));
    let mut saved = Saved::default();
    saved.messages.insert("away".into(), NOW - 29 * DAY_MS);
    saved.messages.insert("gone".into(), NOW - 31 * DAY_MS);
    note(&mut saved, &[], &[], NOW);
    assert_eq!(saved.messages.keys().collect::<Vec<_>>(), ["away"]);
}

/// The saved list with a message so many minutes ago for each chat.
fn said(list: &[(&str, u64)]) -> Saved {
    let times = list
        .iter()
        .map(|(id, ago)| (id.to_string(), NOW - ago * MIN));
    Saved {
        messages: times.collect(),
        ..Saved::default()
    }
}

#[test]
fn the_newest_message_is_on_top_in_all_chats_and_in_a_group_until_its_order_is_written() {
    let folder = Some(r"E:\code\WinCraft");
    let chats: Vec<Chat> = ["g1", "g2", "a1", "a2", "a3"]
        .iter()
        .map(|id| chat(id, folder, 1))
        .collect();
    let messages = said(&[("g1", 9), ("g2", 8), ("a1", 3), ("a2", 1), ("a3", 2)]);
    let mut view = View {
        saved: Saved {
            groups: grouped(&chats[..2]).groups,
            ..messages
        },
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        [
            "G WinCraft 2",
            "C g2 0",
            "C g1 0",
            "G All chats 3",
            "C a2 0",
            "C a3 0",
            "C a1 0"
        ]
    );
    view.saved.own_order = true;
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got)[1..3], ["C g1 0", "C g2 0"]);
}

#[test]
fn favorites_keep_the_users_own_order() {
    let chats = vec![chat("a", None, 1), chat("b", None, 2), chat("c", None, 3)];
    let view = View {
        saved: said(&[("a", 9), ("b", 1), ("c", 5)]),
        favorites: vec!["a".into(), "b".into()],
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got)[1..3], ["C a 0", "C b 0"]);
}

#[test]
fn a_sub_session_moves_its_main_chat_unless_it_is_hidden_or_not_needed() {
    let chats = vec![
        chat("quiet", None, 1),
        chat("main", None, 2),
        fork("sub", "main", 3),
        fork("deep", "sub", 4),
    ];
    let mut saved = said(&[("quiet", 5), ("main", 9), ("sub", 8), ("deep", 1)]);
    let of = |saved: &Saved| (NOW - times(&chats, saved)["main"]) / MIN;
    assert_eq!(of(&saved), 1);
    saved.not_needed.insert("deep".into());
    assert_eq!(of(&saved), 8);
    saved.hidden.insert("sub".into());
    assert_eq!(of(&saved), 9);
}

#[test]
fn a_chat_with_no_time_at_all_is_last() {
    let mut lost = chat("lost", None, u64::MAX);
    lost.since = None;
    let chats = vec![lost, chat("a", None, 1)];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(shape(&got)[1..], ["C a 0", "C lost 0"]);
}

#[test]
fn the_times_given_with_the_view_hold_the_order() {
    let chats = vec![chat("a", None, 1), chat("b", None, 2), chat("new", None, 3)];
    let before = Times::from([("a".to_string(), 2), ("b".to_string(), 1)]);
    let mut view = View {
        saved: said(&[("a", 9), ("b", 1), ("new", 0)]),
        times: Some(std::sync::Arc::new(before)),
        ..View::default()
    };
    let shown = |view: &View| shape(&lines(&chats, &Archived::new(), view, NOW))[1..].to_vec();
    assert_eq!(shown(&view), ["C a 0", "C b 0", "C new 0"], "no row moves");
    view.times = None;
    assert_eq!(shown(&view), ["C new 0", "C b 0", "C a 0"]);
}
