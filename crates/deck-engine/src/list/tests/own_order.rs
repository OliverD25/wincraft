//! The order of the chats in the user's own groups: what moves none of
//! them, the one-time move from "the newest on top", and a family whose
//! key changes.

use super::*;
use crate::agent::{AgentChat, Last, Told};
use crate::chats::{ChatId, ChatRecord};
use crate::list::one_list;
use crate::list::own_order::{apply, has_chats, is_read, wanted};

fn group(id: &str, chats: &[&str]) -> Group {
    Group {
        id: id.into(),
        name: id.into(),
        keep: true,
        chats: chats.iter().map(|id| id.to_string()).collect(),
        ..Group::default()
    }
}

/// The user's groups, and how many minutes ago each chat's message came.
fn saved(groups: Vec<Group>, said: &[(&str, u64)]) -> Saved {
    let said = said.iter();
    Saved {
        one_list: true,
        own_order: true,
        groups,
        messages: said
            .map(|(id, ago)| (id.to_string(), NOW - ago * MIN))
            .collect(),
        ..Saved::default()
    }
}

fn plain(ids: &[&str]) -> Vec<Chat> {
    let ids = ids.iter().zip(1..);
    ids.map(|(id, made)| chat(id, None, made)).collect()
}

/// The chats of the list, top to bottom.
fn shown(chats: &[Chat], saved: &Saved, only_open: bool) -> String {
    let got = lines(
        chats,
        &Archived::new(),
        &view_of(only_open, saved.clone()),
        NOW,
    );
    let ids = got.iter().filter_map(|line| match line {
        Line::Chat(row) => Some(row.chat.id.to_string()),
        _ => None,
    });
    ids.collect::<Vec<_>>().join(" ")
}

fn order(saved: &Saved) -> Vec<String> {
    saved.groups.iter().map(|own| own.chats.join(" ")).collect()
}

#[test]
fn nothing_but_the_user_moves_a_chat_in_a_group() {
    let mut chats = plain(&["a", "b", "c", "x", "y"]);
    let mut list = saved(
        vec![group("g1", &["b", "a", "c"])],
        &[("a", 9), ("x", 5), ("y", 7)],
    );
    assert_eq!(shown(&chats, &list, false), "b a c x y");
    // A new message, or a reply.
    list.messages.insert("c".into(), NOW);
    list.messages.insert("y".into(), NOW);
    assert_eq!(shown(&chats, &list, false), "b a c y x");
    // A question, a window, days of quiet.
    chats[0].mark = Mark::AsksYou;
    chats[2].window = Some(7.into());
    chats[1].mark = Mark::Idle(Age::Cold);
    assert_eq!(shown(&chats, &list, false), "b a c y x");
    // A new sub-session with a message of its own.
    chats.push(fork("sub", "a", 9));
    chats.push(fork("sx", "x", 9));
    list.messages.insert("sub".into(), NOW + 1);
    list.messages.insert("sx".into(), NOW + 1);
    assert_eq!(shown(&chats, &list, false), "b a sub c x sx y");
}

#[test]
fn a_chat_that_does_not_show_comes_back_at_its_place() {
    let mut chats = plain(&["a", "b", "c"]);
    for at in [0, 2] {
        chats[at].window = Some(7.into());
    }
    let mut list = saved(vec![group("g1", &["a", "b", "c"])], &[]);
    assert_eq!(shown(&chats, &list, true), "a c");
    chats[1].window = Some(8.into());
    assert_eq!(shown(&chats, &list, true), "a b c");
    list.hidden.insert("a".into());
    assert_eq!(shown(&chats, &list, true), "b c");
    list.hidden.clear();
    assert_eq!(shown(&chats, &list, true), "a b c");
    // Gone from its app for a while, and for 30 days.
    let less = plain(&["a", "c"]);
    let gone = arrange(&list, &less, NOW);
    assert_eq!(shown(&chats, &gone, false), "a b c");
    let gone = arrange(&gone, &less, NOW + KEEP_GONE_MS);
    assert_eq!(order(&gone), ["a c"]);
}

#[test]
fn the_order_on_the_screen_is_written_once_into_every_group() {
    let mut chats = plain(&["a", "b", "c", "hid", "fav", "old1", "old2", "x"]);
    chats.push(fork("sub", "a", 9));
    let mut folded = group("g2", &["old1", "fav", "old2"]);
    folded.folded = true;
    let said = [
        ("a", 50),
        ("sub", 1),
        ("b", 3),
        ("c", 2),
        ("hid", 4),
        ("away", 5),
        ("fav", 6),
        ("old1", 90),
        ("old2", 80),
    ];
    let mut list = saved(
        vec![
            group("g1", &["hid", "never", "b", "away", "a", "c"]),
            folded,
        ],
        &said,
    );
    list.own_order = false;
    list.hidden.insert("hid".into());
    assert!(wanted(&list) && has_chats(&list));
    let before = shown(&chats, &list, false);
    assert_eq!(before, "a sub c b x", "the newest on top until then");
    apply(&mut list, &chats);
    assert_eq!(order(&list), ["a c b hid away never", "fav old2 old1"]);
    assert_eq!(shown(&chats, &list, false), before, "nothing moves");
    assert!(!wanted(&list), "once");
}

#[test]
fn chats_of_the_same_time_stay_as_the_list_had_them() {
    let chats = plain(&["a", "b", "c"]);
    let mut list = saved(vec![group("g1", &["c", "a", "b"])], &[]);
    list.own_order = false;
    let before = shown(&chats, &list, false);
    apply(&mut list, &chats);
    assert_eq!(shown(&chats, &list, false), before);
}

#[test]
fn the_move_waits_for_the_list_of_the_users_own_groups() {
    let chats = plain(&["a", "b"]);
    let mut list = saved(vec![group("g1", &["a", "b"])], &[("a", 9), ("b", 1)]);
    (list.one_list, list.own_order, list.favorites_ready) = (false, false, true);
    let auto = Group {
        folder: Some(r"e:\code\auto".into()),
        ..group("g2", &["b"])
    };
    list.groups.push(Group {
        name: "Auto".into(),
        keep: false,
        ..auto
    });
    assert!(!wanted(&list) && one_list::wanted(&list));
    one_list::apply(&mut list);
    assert!(wanted(&list));
    apply(&mut list, &chats);
    assert_eq!(order(&list), ["b a"]);
}

#[test]
fn the_mark_is_in_the_file_and_an_old_file_has_none() {
    let text = text(&saved(vec![group("g1", &["a"])], &[])).expect("text");
    let read = |text: &str| serde_json::from_str::<Saved>(text).expect("read");
    assert!(read(&text).own_order);
    let old = text.replace("  \"own_order\": true,\n", "");
    assert_ne!(old, text);
    assert!(wanted(&read(&old)));
    assert!(!has_chats(&Saved::default()));
}

#[test]
fn the_times_are_read_when_no_chat_of_today_waits_for_its_last_turn() {
    let known = |turned: u64, last: Option<Last>| AgentChat {
        record: ChatRecord {
            id: "a".into(),
            ..ChatRecord::default()
        },
        told: Told {
            turned_at: Some(NOW - turned),
            last,
            ..Told::default()
        },
    };
    let none = Saved::default();
    assert!(!is_read(&[], &none, NOW), "no chats yet");
    assert!(!is_read(&[known(MIN, None)], &none, NOW));
    assert!(is_read(&[known(MIN, Some(Last::default()))], &none, NOW));
    assert!(
        is_read(&[known(2 * DAY_MS, None)], &none, NOW),
        "never read"
    );
    let told = saved(Vec::new(), &[("a", 1)]);
    assert!(
        is_read(&[known(MIN, None)], &told, NOW),
        "its time is known"
    );
    // The chat of another agent can tell only its last change until its file was read.
    let mut other = known(MIN, None);
    other.record.id = ChatId::new("other", "c");
    other.record.last_activity = other.told.turned_at.take();
    let first = known(MIN, Some(Last::default()));
    let both = |other: &AgentChat| [first.clone(), other.clone()];
    assert!(!is_read(&both(&other), &none, NOW));
    let grouped = saved(vec![group("g1", &["a", other.record.id.key()])], &[]);
    assert!(
        !is_read(std::slice::from_ref(&first), &grouped, NOW),
        "no chat of that agent is listed yet"
    );
    other.told.last = Some(Last::default());
    assert!(is_read(&both(&other), &grouped, NOW));
}

#[test]
fn a_missing_main_chat_that_comes_back_has_the_place_of_its_stand_in() {
    let sub = fork("sub", "main", 9);
    let mut less = plain(&["a", "b"]);
    less.push(sub.clone());
    let list = saved(vec![group("g1", &["a", "main", "b"])], &[]);
    let list = arrange(&list, &less, NOW);
    assert_eq!(shown(&less, &list, false), "a main sub b");
    let mut all = plain(&["a", "b", "main"]);
    all.push(sub);
    let list = arrange(&list, &all, NOW);
    assert_eq!(shown(&all, &list, false), "a main sub b");
}

#[test]
fn a_stand_in_takes_the_place_of_the_chat_it_stands_for() {
    let list = saved(
        vec![group("g1", &["a", "s", "b"]), group("g2", &["h"])],
        &[],
    );
    let mut chats = plain(&["a", "b", "h"]);
    chats.push(fork("s", "main", 9));
    // Its main chat is missing: the stand-in, then the chat itself.
    let stand_in = arrange(&list, &chats, NOW);
    assert_eq!(order(&stand_in), ["a main b", "h"]);
    assert_eq!(shown(&chats, &stand_in, false), "a main s b h");
    chats.push(chat("main", None, 1));
    assert_eq!(shown(&chats, &stand_in, false), "a main s b h");
}

#[test]
fn a_main_chat_that_was_in_the_list_before_is_not_pulled_into_a_group() {
    let list = saved(
        vec![group("g1", &["a", "s", "b"]), group("g2", &["h"])],
        &[("main", 9)],
    );
    let mut chats = plain(&["a", "b", "h", "main"]);
    assert_eq!(shown(&chats, &list, false), "a b h main");
    // The sub-session is listed only now.
    chats.push(fork("s", "main", 9));
    for parent in ["main", "h"] {
        chats[4].parent = Some(parent.into());
        assert_eq!(order(&arrange(&list, &chats, NOW)), order(&list));
    }
    chats[4].parent = Some("main".into());
    assert_eq!(shown(&chats, &list, false), "a b h main s");
    // Gone for a while: its stand-in does not move either.
    chats.remove(3);
    assert_eq!(order(&arrange(&list, &chats, NOW)), order(&list));
    assert_eq!(shown(&chats, &list, false), "a b h main s");
}

#[test]
fn the_move_drops_an_old_entry_of_a_sub_session() {
    let mut chats = plain(&["a", "main"]);
    chats.push(fork("s", "main", 9));
    let mut list = saved(vec![group("g1", &["s", "a"])], &[]);
    list.own_order = false;
    let before = shown(&chats, &list, false);
    apply(&mut list, &chats);
    assert_eq!(order(&list), ["a"]);
    assert_eq!(
        shown(&chats, &list, false),
        before,
        "main stays in All chats"
    );
}
