//! Held questions on a scratch folder: answers, first answer wins, the
//! countdown, and how a hold ends.

use std::sync::Arc;

use serde_json::{json, Value};

use super::*;
use crate::agent::AgentChat;
use crate::card::form::{Opt, Question};
use crate::chats::BARE_AGENT;
use crate::host::fake::Fake;

/// A tool whose question input is a list of texts, each with Yes and No.
struct Plain;

impl Agent for Plain {
    fn name(&self) -> &'static str {
        "plain"
    }
    fn shown_name(&self) -> &'static str {
        "Plain"
    }
    fn read_soon(self: Arc<Self>) {}
    fn read_now(&self) {}
    fn chats(&self, _now: u64) -> Vec<AgentChat> {
        Vec::new()
    }
    fn find(&self, _wanted: &dyn Fn(&str) -> bool, _now: u64) -> Vec<AgentChat> {
        Vec::new()
    }
    fn chat_of(&self, _session: &str) -> Option<String> {
        None
    }
    fn questions(&self, input: &Value) -> Vec<Question> {
        let option = |label: &str| Opt {
            label: label.into(),
            ..Opt::default()
        };
        input
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|text| Question {
                text: text.into(),
                options: vec![option("Yes"), option("No")],
                ..Question::default()
            })
            .collect()
    }
}

fn hold(request: &Request, chat: (String, Option<String>), now: u64, hold_s: u64) -> Option<Held> {
    let asked = Asked::of(&Plain, request, true)?;
    Some(Held::new(request, asked, chat, now, hold_s))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("deck-engine-held-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn question_request(id: &str) -> Request {
    Request {
        id: id.to_string(),
        asks: String::new(),
        session: "cli-1".to_string(),
        approval: false,
        tool_name: "Ask".to_string(),
        tool_input: json!(["Go?"]),
        cwd: String::new(),
        pid: 1,
        at: 0,
    }
}

fn board_with(dir: &std::path::Path, request: &Request) -> Board {
    hold::write_request(&Fake::default(), dir, request).unwrap();
    let mut board = Board::new(dir.to_path_buf());
    let held = hold(
        request,
        ("Fix the build".into(), Some("app-1".into())),
        1000,
        120,
    )
    .unwrap();
    board.add(held);
    board
}

#[test]
fn a_held_question_names_its_chat_and_counts_down() {
    let held = hold(
        &question_request("t"),
        ("Fix the build".into(), None),
        1000,
        120,
    )
    .unwrap();
    assert_eq!(held.headline(), "Fix the build asks you");
    assert_eq!(held.ends, 121_000);
    assert!(held.shows("cli-1"));
    assert_eq!(
        countdown("the app", held.ends, 1000),
        "Goes to the app in 2:00"
    );
    assert_eq!(
        countdown("the terminal", held.ends, 21_500),
        "Goes to the terminal in 1:40"
    );
    assert_eq!(
        countdown("the app", held.ends, 200_000),
        "Goes to the app in 0:00"
    );
    let mut approval = question_request("a");
    approval.approval = true;
    approval.tool_name = "Bash".into();
    approval.tool_input = json!("ls");
    let held = hold(&approval, (String::new(), Some("app".into())), 0, 60).unwrap();
    assert_eq!(held.headline(), "A chat needs your approval");
    assert_eq!(held.headline_parts(), ("A chat", " needs your approval"));
    assert!(held.shows("app"));
    let mut empty = question_request("e");
    empty.tool_input = json!([]);
    assert!(hold(&empty, (String::new(), None), 0, 60).is_none());
}

#[test]
fn the_first_answer_wins_and_the_card_and_tab_agree() {
    let dir = scratch("first");
    let mut board = board_with(&dir, &question_request("t1"));
    let done = board.get_mut("t1").unwrap().press(Press::Option(0));
    assert_eq!(board.finish("t1", done, 2000), Some(End::Sent));
    assert_eq!(
        hold::take_reply(&dir, "t1"),
        Some(Reply::Answers {
            answers: vec![("Go?".into(), "Yes".into())]
        })
    );
    let again = board.get_mut("t1").unwrap().press(Press::Option(1));
    assert_eq!(
        board.finish("t1", again, 2100),
        None,
        "an ended hold takes no second answer"
    );
    assert!(board.newest().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn answer_in_the_app_passes_and_a_late_answer_says_so() {
    let dir = scratch("pass");
    let mut board = board_with(&dir, &question_request("t2"));
    let done = board.get_mut("t2").unwrap().press(Press::InApp);
    assert_eq!(board.finish("t2", done, 2000), Some(End::InApp));
    assert_eq!(hold::take_reply(&dir, "t2"), Some(Reply::Pass));

    let mut board = board_with(&dir, &question_request("t3"));
    hold::finish(&dir, "t3");
    let done = board.get_mut("t3").unwrap().press(Press::Option(1));
    assert_eq!(board.finish("t3", done, 2000), Some(End::TooLate));
    assert_eq!(
        End::TooLate.words("the app").as_deref(),
        Some("Too late: the question went to the app")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_hold_ends_by_time_by_the_app_or_with_the_hook() {
    let dir = scratch("tick");
    let mut board = board_with(&dir, &question_request("t4"));
    board.tick(60_000, |_| true, |_, _| false);
    assert!(board.newest().is_some(), "still waiting");
    board.tick(121_000, |_| true, |_, _| false);
    assert_eq!(board.get("t4").unwrap().end, Some((End::TimedOut, 121_000)));
    board.tick(121_000 + ENDED_SHOW_MS, |_| true, |_, _| false);
    assert!(board.get("t4").is_none(), "gone after the card said so");

    let mut board = board_with(&dir, &question_request("t5"));
    board.tick(
        5000,
        |_| true,
        |session, since| session == "cli-1" && since <= 1000,
    );
    assert_eq!(
        board.get("t5").unwrap().end,
        Some((End::AnsweredInApp, 5000))
    );
    assert_eq!(
        End::AnsweredInApp.words("the terminal").as_deref(),
        Some("Answered in the terminal")
    );

    let mut board = board_with(&dir, &question_request("t6"));
    board.tick(5000, |_| false, |_, _| false);
    assert_eq!(
        board.get("t6").unwrap().end.map(|e| e.0),
        Some(End::AnsweredInApp),
        "the hook ended"
    );

    let mut board = board_with(&dir, &question_request("t7"));
    hold::finish(&dir, "t7");
    board.tick(5000, |_| true, |_, _| false);
    assert_eq!(
        board.get("t7").unwrap().end.map(|e| e.0),
        Some(End::AnsweredInApp),
        "the request is gone"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_agents_window_lets_go_only_the_questions_of_the_chat_it_shows() {
    let mut board = Board::new(scratch("release"));
    let held = hold(
        &question_request("toolu_a"),
        ("Chat A".into(), Some("app-a".into())),
        1000,
        120,
    )
    .unwrap();
    board.add(held);
    // 2026-12-16: chat A asked while chat B was in front in the agent's app.
    assert!(board
        .released(&Release::Chat("app-b".into()), BARE_AGENT)
        .is_empty());
    assert_eq!(
        board.released(&Release::Chat("app-a".into()), BARE_AGENT),
        ["toolu_a"]
    );
    assert_eq!(
        board.released(&Release::Chat("cli-1".into()), BARE_AGENT),
        ["toolu_a"],
        "a chat named by its session id"
    );
    assert_eq!(board.released(&Release::All, BARE_AGENT), ["toolu_a"]);
    assert!(board.released(&Release::Nothing, BARE_AGENT).is_empty());
    assert!(board.released(&Release::All, "other").is_empty());
}
