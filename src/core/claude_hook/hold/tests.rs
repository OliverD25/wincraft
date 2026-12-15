//! The hook's hold: when it holds, and what it prints, on scratch
//! folders with a made-up WinCraft.

use super::*;
use crate::core::claude_hold::Reply;
use std::path::PathBuf;

fn input(json: &str) -> Input {
    serde_json::from_str(json).expect("test input")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wincraft-hookhold-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

const QUESTION: &str = r#"{"hook_event_name":"PreToolUse","session_id":"s-1","tool_name":"AskUserQuestion","tool_use_id":"toolu_1","tool_input":{"questions":[{"question":"Go?","options":[{"label":"Yes"},{"label":"No"}]}]}}"#;
const BASH: &str = r#"{"hook_event_name":"PermissionRequest","session_id":"s-1","tool_name":"Bash","tool_input":{"command":"git status"}}"#;

#[test]
fn only_a_question_card_and_a_permission_request_are_held() {
    assert_eq!(kind(&input(QUESTION)), Some(false));
    assert_eq!(kind(&input(BASH)), Some(true));
    let no_questions = r#"{"hook_event_name":"PreToolUse","tool_name":"AskUserQuestion","tool_input":{"questions":[]}}"#;
    assert_eq!(kind(&input(no_questions)), None);
    let card_permission =
        r#"{"hook_event_name":"PermissionRequest","tool_name":"AskUserQuestion"}"#;
    assert_eq!(
        kind(&input(card_permission)),
        None,
        "the app's own ask for the card"
    );
    for other in [
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash"}"#,
        r#"{"hook_event_name":"Notification","notification_type":"permission_prompt"}"#,
        r#"{"hook_event_name":"Stop"}"#,
        r#"{"hook_event_name":"PermissionRequest"}"#,
    ] {
        assert_eq!(kind(&input(other)), None, "{other}");
    }
}

#[test]
fn the_id_is_the_tool_call_or_the_chat_process_and_time() {
    assert_eq!(hold_id(&input(QUESTION), 9, 100), "toolu_1");
    assert_eq!(hold_id(&input(BASH), 9, 100), "s-1-9-100");
}

#[test]
fn no_hold_means_no_wait_no_output_and_no_file_left() {
    let dir = scratch("none");
    let start = std::time::Instant::now();
    let out = run(&input(QUESTION), &dir, |_| 0, Duration::from_millis(10));
    assert_eq!(out, None);
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(!claude_hold::waiting(&dir, "toolu_1"));
    // Nothing to hold: WinCraft is not even asked.
    let mut asked = false;
    let out = run(
        &input(r#"{"hook_event_name":"Stop","session_id":"s"}"#),
        &dir,
        |_| {
            asked = true;
            5
        },
        Duration::from_millis(10),
    );
    assert_eq!(out, None);
    assert!(!asked);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_answer_on_the_card_comes_back_as_the_decision() {
    let dir = scratch("answer");
    let answering = dir.clone();
    let out = run(
        &input(QUESTION),
        &dir,
        move |id| {
            let request = claude_hold::read_request(&answering, id).unwrap();
            assert_eq!(request.session, "s-1");
            assert!(!request.approval);
            assert_eq!(request.tool_input["questions"][0]["question"], "Go?");
            let reply = Reply::Answers {
                answers: vec![("Go?".into(), "Yes".into())],
            };
            assert_eq!(
                claude_hold::answer(&answering, id, &reply),
                claude_hold::Sent::Taken
            );
            30
        },
        Duration::from_millis(10),
    )
    .unwrap();
    assert!(out.contains(r#""answers":{"Go?":"Yes"}"#), "{out}");
    assert!(!claude_hold::waiting(&dir, "toolu_1"));

    let dir2 = dir.clone();
    let out = run(
        &input(BASH),
        &dir,
        move |id| {
            claude_hold::answer(&dir2, id, &Reply::Deny);
            30
        },
        Duration::from_millis(10),
    )
    .unwrap();
    assert!(out.contains(r#""behavior":"deny""#), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn answer_in_the_app_and_a_timeout_print_nothing() {
    let dir = scratch("pass");
    let dir2 = dir.clone();
    let out = run(
        &input(QUESTION),
        &dir,
        move |id| {
            claude_hold::answer(&dir2, id, &Reply::Pass);
            30
        },
        Duration::from_millis(10),
    );
    assert_eq!(out, None);
    let start = std::time::Instant::now();
    let out = run(&input(BASH), &dir, |_| 1, Duration::from_millis(50));
    assert_eq!(out, None);
    assert!(
        start.elapsed() >= Duration::from_secs(1),
        "it held the whole second"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
