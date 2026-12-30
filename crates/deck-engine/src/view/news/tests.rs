//! The news: which replies show where, what is unseen, the read marks and
//! their file, which replies of a chat show and the words. The parts of the
//! Inbox are tested in `view::inbox`.

use std::collections::HashSet;

use super::collect::{collect, key_of, project_of, Item, News, Source, PER_CHAT};
use super::lines;
use super::*;
use crate::age::Age;
use crate::agent::Reply;
use crate::list::model::{Chat, Mark, DAY_MS};

const MIN: u64 = 60_000;
const HOUR: u64 = 60 * MIN;
const NOW: u64 = 100 * DAY_MS;

fn chat(id: &str) -> Chat {
    Chat {
        away: None,
        server: None,
        id: id.into(),
        title: format!("Chat {id}"),
        folder: Some(format!(r"E:\code\{id}-project")),
        branch: Some("main".into()),
        model: None,
        parent: None,
        created: 1,
        mark: Mark::Idle(Age::Fresh),
        since: Some(NOW - MIN),
        jobs: 0,
        window: Some(7.into()),
        text: None,
        full: None,
        fork: None,
        terminal: None,
        news: false,
        job_on: None,
        focused_at: None,
        context: None,
    }
}

fn reply(ago: u64, text: &str) -> Reply {
    Reply {
        at: NOW - ago,
        text: text.to_string(),
    }
}

fn source<'a>(chat: &'a Chat, replies: &'a [Reply], focused: Option<u64>) -> Source<'a> {
    Source {
        chat,
        replies,
        focused,
        server: None,
    }
}

fn texts(items: &[Item]) -> Vec<&str> {
    items.iter().map(|item| item.text.as_str()).collect()
}

#[test]
fn every_reply_of_the_last_day_shows_newest_first_and_each_chats_latest_older_one() {
    let a = chat("a");
    let b = chat("b");
    let a_replies = [
        reply(3 * DAY_MS, "a, three days ago"),
        reply(2 * DAY_MS, "a, two days ago"),
        reply(5 * HOUR, "a, five hours ago"),
        reply(MIN, "a, a minute ago"),
    ];
    let b_replies = [
        reply(30 * HOUR, "b, yesterday"),
        reply(2 * HOUR, "b, two hours ago"),
    ];
    let news = collect(
        &[source(&a, &a_replies, None), source(&b, &b_replies, None)],
        &Marks::default(),
        NOW,
    );
    assert_eq!(
        texts(&news.recent),
        ["a, a minute ago", "b, two hours ago", "a, five hours ago"]
    );
    assert_eq!(
        texts(&news.older),
        ["b, yesterday", "a, two days ago"],
        "one per chat, its latest older reply"
    );
    assert!(news.pinned.is_empty());
    assert_eq!(news.recent[0].project.as_deref(), Some("a-project"));
    assert_eq!(news.recent[0].key, key_of("a", NOW - MIN));
}

#[test]
fn a_chat_shows_at_most_twenty_replies_of_the_day() {
    let a = chat("a");
    let replies: Vec<Reply> = (1..=25).map(|n| reply(n * MIN, &format!("{n}"))).collect();
    let mut sorted = replies.clone();
    sorted.reverse();
    let news = collect(&[source(&a, &sorted, None)], &Marks::default(), NOW);
    assert_eq!(news.recent.len(), PER_CHAT);
    assert_eq!(news.recent[0].text, "1", "the newest first");
}

#[test]
fn chats_that_wait_are_pinned_with_their_mark_and_question() {
    let mut asks = chat("q");
    asks.mark = Mark::AsksYou;
    asks.text = Some("Asks you: which list".into());
    asks.full = Some("Which list should the search use first?".into());
    let mut approve = chat("p");
    approve.mark = Mark::NeedsApproval;
    approve.since = Some(NOW - 2 * MIN);
    approve.text = Some("Waits for your OK to run a command.".into());
    asks.since = Some(NOW - 6 * MIN);
    let news = collect(
        &[source(&asks, &[], None), source(&approve, &[], None)],
        &Marks::default(),
        NOW,
    );
    assert_eq!(
        texts(&news.pinned),
        [
            "Waits for your OK to run a command.",
            "Which list should the search use first?"
        ]
    );
    assert_eq!(news.pinned[0].mark, Some(Mark::NeedsApproval));
    assert_eq!(news.replies().count(), 0, "a pinned chat is not a reply");
}

#[test]
fn a_reply_is_unseen_until_the_app_shows_the_chat_or_it_is_read_here() {
    let a = chat("a");
    let replies = [reply(2 * HOUR, "older"), reply(10 * MIN, "newer")];
    let opened_between = Some(NOW - HOUR);
    let news = collect(
        &[source(&a, &replies, opened_between)],
        &Marks::default(),
        NOW,
    );
    let unseen: Vec<(&str, bool)> = news
        .recent
        .iter()
        .map(|item| (item.text.as_str(), item.unseen))
        .collect();
    assert_eq!(unseen, [("newer", true), ("older", false)]);

    let mut marks = Marks::default();
    marks.mark(&key_of("a", NOW - 10 * MIN), NOW - 10 * MIN);
    let news = collect(&[source(&a, &replies, opened_between)], &marks, NOW);
    assert!(news.recent.iter().all(|item| !item.unseen), "read here");

    let news = collect(&[source(&a, &replies, None)], &Marks::default(), NOW);
    assert!(news.recent.iter().all(|item| item.unseen), "never opened");
}

#[test]
fn a_server_reply_counts_only_the_marks_and_a_week_old_reply_is_seen() {
    let a = chat("rdehome2/-home-rde-app");
    let replies = [reply(8 * DAY_MS, "last week"), reply(MIN, "now")];
    let server = Source {
        server: Some("rdehome2"),
        focused: Some(NOW),
        ..source(&a, &replies, None)
    };
    let news = collect(&[server], &Marks::default(), NOW);
    assert!(news.recent[0].unseen, "no app focus time for a server chat");
    assert_eq!(news.recent[0].server.as_deref(), Some("rdehome2"));
    assert!(!news.older[0].unseen, "older than the marks are kept");
}

#[test]
fn the_folder_gives_the_project_name() {
    assert_eq!(
        project_of(Some(r"E:\code\WinCraft\")).as_deref(),
        Some("WinCraft")
    );
    assert_eq!(
        project_of(Some("/home/rde/projects/verdict-ai")).as_deref(),
        Some("verdict-ai")
    );
    assert_eq!(project_of(None), None);
}

fn sample_news() -> News {
    let item = |key: &str, unseen: bool, mark: Option<Mark>| Item {
        key: key.to_string(),
        chat: key.to_string(),
        title: key.to_string(),
        project: None,
        server: None,
        folder: None,
        window: None,
        at: NOW - MIN,
        text: format!("{key} said"),
        unseen,
        mark,
        status: mark.unwrap_or(Mark::Idle(Age::Fresh)),
    };
    News {
        pinned: vec![item("p", true, Some(Mark::AsksYou))],
        recent: vec![item("r1", true, None), item("r2", false, None)],
        older: vec![item("o1", true, None), item("o2", false, None)],
    }
}

/// A reply of `chat`, `ago` minutes ago.
fn said(chat: &str, key: &str, ago: u64, unseen: bool) -> Item {
    Item {
        key: key.to_string(),
        chat: chat.to_string(),
        title: chat.to_string(),
        project: None,
        server: None,
        folder: None,
        window: None,
        at: NOW - ago * MIN,
        text: format!("{key} said"),
        unseen,
        mark: None,
        status: Mark::Idle(Age::Fresh),
    }
}

#[test]
fn a_folded_chat_lists_its_unseen_replies_or_its_newest() {
    let items = [
        said("a", "u1", 1, true),
        said("a", "s1", 2, false),
        said("a", "u2", 3, true),
        said("a", "s2", 4, false),
    ];
    let all: Vec<&Item> = items.iter().collect();
    let keys = |shown: &[&Item]| {
        shown
            .iter()
            .map(|item| item.key.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (shown, rest) = lines::fold(&all, false, |_| false);
    assert_eq!((keys(&shown), rest), ("u1 u2".to_string(), 2));
    let (shown, rest) = lines::fold(&all, false, |key| key == "s2");
    assert_eq!(
        (keys(&shown), rest),
        ("u1 u2 s2".to_string(), 1),
        "the open or picked reply stays"
    );
    let (shown, rest) = lines::fold(&all, true, |_| false);
    assert_eq!((shown.len(), rest), (4, 0), "an unfolded chat lists all");
    let seen = [said("a", "s1", 1, false), said("a", "s2", 2, false)];
    let seen: Vec<&Item> = seen.iter().collect();
    let (shown, rest) = lines::fold(&seen, false, |_| false);
    assert_eq!((keys(&shown), rest), ("s1".to_string(), 1));
    assert_eq!(lines::earlier(1), "1 earlier reply");
    assert_eq!(lines::earlier(3), "3 earlier replies");
}

#[test]
fn a_long_open_reply_is_cut_after_eleven_lines_with_show_all() {
    assert_eq!(lines::cut(5, false), (5, None));
    assert_eq!(lines::cut(11, false), (11, None));
    assert_eq!(
        lines::cut(24, false),
        (11, Some("Show all \u{b7} 24 lines".to_string()))
    );
    assert_eq!(lines::cut(24, true), (24, None));
    assert_eq!(lines::short_text("One.\n\nTwo  three."), "One. Two three.");
}

#[test]
fn a_closed_window_keeps_the_marks_only() {
    let mut ui = Board {
        marks: Some(Marks::default()),
        open: Some("x".into()),
        ..Board::default()
    };
    let kept = ui.carry();
    assert!(kept.marks.is_some() && kept.open.is_none());
}

fn temp_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("deck-news-{}-{name}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir.join("news.json")
}

#[test]
fn the_tab_counts_unseen_replies_and_reading_marks_them_seen() {
    let mut ui = Board::default();
    ui.take(sample_news());
    assert_eq!(ui.count, 2, "the pinned chat is not counted");
    assert_eq!(
        ui.unseen_chats,
        HashSet::from(["r1".to_string(), "o1".to_string()])
    );
    ui.toggle("r1");
    assert_eq!(ui.open.as_deref(), Some("r1"));
    assert_eq!(ui.count, 1, "opening an item reads it");
    ui.toggle("r1");
    assert_eq!(ui.open, None, "a second click closes it");
    ui.mark_all(vec![("d@5".into(), NOW)]);
    assert_eq!(ui.count, 0);
    assert!(ui.unseen_chats.is_empty());
    let saved = ui.to_save().expect("something was read").clone();
    assert!(ui.to_save().is_none(), "the app writes a change once");
    assert!(saved.has("r1") && saved.has("o1") && saved.has("r2"));
    assert!(saved.has("d@5"), "one that no item stands for");
    assert!(!saved.has("p"), "a pinned chat has no mark");
}

#[test]
fn the_marks_file_keeps_a_week_and_a_broken_file_starts_fresh() {
    let file = temp_file("file");
    let mut marks = Marks::default();
    marks.mark("new", NOW - DAY_MS);
    marks.mark("old", NOW - 8 * DAY_MS);
    std::fs::write(&file, marks.text(NOW).expect("text")).expect("write");
    let back = Marks::load(&file, NOW);
    assert!(back.has("new"));
    assert!(!back.has("old"), "marks older than 7 days are dropped");
    std::fs::write(&file, "{ not json").expect("write");
    assert_eq!(Marks::load(&file, NOW), Marks::default());
    let _ = std::fs::remove_file(&file);
    assert_eq!(Marks::load(&file, NOW), Marks::default(), "no file yet");
}

#[test]
fn the_marks_file_keeps_its_form() {
    let kept = format!(r#"{{"version":1,"read":{{"local_a@5":{NOW}}}}}"#);
    let file = temp_file("form");
    std::fs::write(&file, &kept).expect("write");
    let marks = Marks::load(&file, NOW);
    assert!(marks.has("local_a@5"));
    assert_eq!(marks.text(NOW).as_deref(), Some(kept.as_str()));
    let _ = std::fs::remove_file(&file);
}
