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
        prints: false,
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
        hold::take_reply(&dir, "t1").map(|taken| taken.reply),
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
    assert_eq!(
        hold::take_reply(&dir, "t2").map(|taken| taken.reply),
        Some(Reply::PASS)
    );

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

/// Four questions, the first two answered, the third on the card.
fn half_done(dir: &std::path::Path, id: &str) -> Board {
    let mut request = question_request(id);
    request.tool_input = json!(["One?", "Two?", "Three?", "Four?"]);
    let mut board = board_with(dir, &request);
    let held = board.get_mut(id).unwrap();
    held.press(Press::Option(0));
    held.press(Press::Option(1));
    assert_eq!(held.step(), 2);
    board
}

fn given(pairs: &[(&str, &str)]) -> Option<Reply> {
    let given = pairs.iter().map(|(q, a)| (q.to_string(), a.to_string()));
    Some(Reply::Pass {
        given: given.collect(),
    })
}

const TWO: [(&str, &str); 2] = [("One?", "Yes"), ("Two?", "No")];

#[test]
fn answers_given_before_the_chat_takes_over_are_kept() {
    let dir = scratch("given");
    // The link on the card, and what the close button, the chat in front and
    // the switch in the settings hand in.
    let mut board = half_done(&dir, "g1");
    let done = board.get_mut("g1").unwrap().press(Press::InApp);
    assert_eq!(board.finish("g1", done, 2000), Some(End::InApp));
    assert_eq!(
        hold::take_reply(&dir, "g1").map(|taken| taken.reply),
        given(&TWO)
    );
    let mut board = half_done(&dir, "g2");
    let end = board.finish("g2", Done::Reply(Reply::PASS), 2000);
    assert_eq!(end, Some(End::InApp));
    assert_eq!(
        hold::take_reply(&dir, "g2").map(|taken| taken.reply),
        given(&TWO)
    );

    // The question that shows is always asked in the chat: after Back, and
    // with a pick that was not sent yet.
    let mut board = half_done(&dir, "g3");
    let held = board.get_mut("g3").unwrap();
    held.press(Press::Back);
    held.press(Press::Back);
    board.finish("g3", Done::Reply(Reply::PASS), 2000);
    assert_eq!(
        hold::take_reply(&dir, "g3").map(|taken| taken.reply),
        given(&TWO[1..])
    );
    let mut board = half_done(&dir, "g4");
    let held = board.get_mut("g4").unwrap();
    held.press(Press::Option(0));
    held.press(Press::Option(0));
    board.finish("g4", Done::Reply(Reply::PASS), 2000);
    let three = [TWO[0], TWO[1], ("Three?", "Yes")];
    assert_eq!(
        hold::take_reply(&dir, "g4").map(|taken| taken.reply),
        given(&three)
    );

    // Own words among the given answers.
    let mut board = half_done(&dir, "g5");
    let held = board.get_mut("g5").unwrap();
    held.press(Press::Other);
    "Blue, please".chars().for_each(|c| {
        held.key(Key::Char(c));
    });
    held.key(Key::Enter);
    board.finish("g5", Done::Reply(Reply::PASS), 2000);
    let three = [TWO[0], TWO[1], ("Three?", "Blue, please")];
    assert_eq!(
        hold::take_reply(&dir, "g5").map(|taken| taken.reply),
        given(&three)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_log_line_counts_the_answers_and_holds_none_of_them() {
    let dir = scratch("tally");
    let mut board = half_done(&dir, "l1");
    let held = board.get_mut("l1").unwrap();
    held.key(Key::Tab);
    held.key(Key::Space);
    let pass = held.pass();
    assert_eq!(
        held.tally(Some(&pass)),
        "; 3 of 4 answered, question 3 showed, 2 went along"
    );
    assert_eq!(
        held.tally(None),
        "; 3 of 4 answered, question 3 showed, 0 went along"
    );
    let approval = Request {
        approval: true,
        ..question_request("l2")
    };
    let approval = hold(&approval, ("Chat".into(), None), 1000, 120).unwrap();
    assert_eq!(approval.tally(Some(&Reply::Allow)), "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn answers_given_go_to_the_hook_before_its_time_runs_out() {
    let dir = scratch("given-time");
    let mut board = half_done(&dir, "t7");
    let ends = board.get("t7").unwrap().ends;
    board.tick(ends - BEFORE_END_MS - 1, |_| true, |_, _| false);
    assert!(board.newest().is_some());
    board.tick(ends - BEFORE_END_MS, |_| true, |_, _| false);
    assert_eq!(board.get("t7").unwrap().end.unwrap().0, End::TimedOut);
    assert_eq!(
        hold::take_reply(&dir, "t7").map(|taken| taken.reply),
        given(&TWO)
    );

    // With nothing answered the user has the whole time.
    let mut board = board_with(&dir, &question_request("t8"));
    board.tick(ends - 1, |_| true, |_, _| false);
    assert!(board.newest().is_some());
    assert_eq!(hold::take_reply(&dir, "t8").map(|taken| taken.reply), None);
    // Answered in the app meanwhile: nothing is written any more.
    let mut board = half_done(&dir, "t9");
    board.tick(ends - 1, |_| true, |_, _| true);
    assert_eq!(board.get("t9").unwrap().end.unwrap().0, End::AnsweredInApp);
    assert_eq!(hold::take_reply(&dir, "t9").map(|taken| taken.reply), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The hook is the exe of the app that connected first, so a newer app
/// writes the text for it. One too old to print it loses the answers of a
/// half answered card, and the user is told.
#[test]
fn an_old_hook_of_another_app_loses_the_given_answers_and_a_new_one_prints_them() {
    fn print(agent: &str, asks: &Asks, reply: &Reply) -> Option<String> {
        let Reply::Pass { given } = reply else {
            return None;
        };
        let input = serde_json::to_string(asks.input.as_ref()?).ok()?;
        Some(format!("{agent} {input} {}", given.len()))
    }
    let (own, other) = (scratch("own"), scratch("other"));
    let half = |dir: &Path, id: &str, prints: bool| {
        let mut request = question_request(id);
        request.tool_input = json!(["One?", "Two?", "Three?"]);
        request.prints = prints;
        let held = board_with(dir, &request).held.pop().unwrap();
        let mut board = Board::over(vec![own.clone(), other.clone()]).printing(print);
        board.add(held);
        let held = board.get_mut(id).unwrap();
        held.press(Press::Option(0));
        held.press(Press::Option(1));
        board
    };
    let pass = || Done::Reply(Reply::PASS);
    for (dir, id, prints, lost) in [
        (&other, "o1", false, 2),
        (&other, "o2", true, 0),
        (&own, "o3", false, 0),
    ] {
        let mut board = half(dir, id, prints);
        board.finish(id, pass(), 2000);
        assert_eq!(board.get(id).unwrap().lost, lost, "{id}");
        let taken = hold::take_reply(dir, id).unwrap();
        assert_eq!(Some(taken.reply), given(&TWO));
        let text = format!(r#"{BARE_AGENT} ["One?","Two?","Three?"] 2"#);
        assert_eq!(taken.print, Some(text));
    }
    // The time ran out, and an answer that came too late.
    let mut board = half(&other, "o4", false);
    let ends = board.get("o4").unwrap().ends;
    board.tick(ends - 1, |_| true, |_, _| false);
    assert_eq!(board.get("o4").unwrap().lost, 2);
    let mut board = half(&other, "o5", false);
    std::fs::remove_file(hold::ask_path(&other, "o5")).unwrap();
    board.finish("o5", pass(), 2000);
    assert_eq!(board.get("o5").unwrap().lost, 0);
    for dir in [own, other] {
        let _ = std::fs::remove_dir_all(dir);
    }
}
