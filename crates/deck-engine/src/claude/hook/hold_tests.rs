//! What the hook holds of Claude Code's events, and what it prints, on
//! scratch folders with a made-up app.

use std::path::Path;
use std::time::{Duration, Instant};

use super::super::{Claude, Places};
use super::call;
use super::table_tests::{run, scratch, Holding, Made};
use crate::chats::Ask;
use crate::hold::{self, answer, answer_with, dir_in, Reply, Sent};
use crate::hook::{App, Hook};
use crate::host::fake::Fake;

const QUESTION: &str = r#"{"hook_event_name":"PreToolUse","session_id":"s-1","tool_name":"AskUserQuestion","tool_use_id":"toolu_1","tool_input":{"questions":[{"question":"Go?","options":[{"label":"Yes"},{"label":"No"}]}]}}"#;
const BASH: &str = r#"{"hook_event_name":"PermissionRequest","session_id":"s-1","tool_name":"Bash","tool_input":{"command":"git status"}}"#;

/// Some(true) for a permission request, Some(false) for a question.
fn kind(json: &str) -> Option<bool> {
    call(json)?.asks.map(|asks| asks.approval)
}

fn holds<'a>(hold: impl FnMut(&str) -> u64 + 'a) -> Made<'a> {
    Made {
        holds: Some(Box::new(hold)),
        ..Made::default()
    }
}

fn held(dir: &Path, input: &str, hold: impl FnMut(&str) -> u64) -> Option<String> {
    run(dir, &[input], &mut holds(hold)).remove(0)
}

#[test]
fn only_a_question_card_and_a_permission_request_are_held() {
    assert_eq!(kind(QUESTION), Some(false));
    assert_eq!(kind(BASH), Some(true));
    let no_questions = r#"{"session_id":"s","hook_event_name":"PreToolUse","tool_name":"AskUserQuestion","tool_input":{"questions":[]}}"#;
    assert_eq!(kind(no_questions), None);
    let card_permission = QUESTION.replace("PreToolUse", "PermissionRequest");
    assert_eq!(
        kind(&card_permission),
        None,
        "the app's own ask for the card"
    );
    for other in [
        r#"{"session_id":"s","hook_event_name":"PreToolUse","tool_name":"Bash"}"#,
        r#"{"session_id":"s","hook_event_name":"Notification","notification_type":"permission_prompt"}"#,
        r#"{"session_id":"s","hook_event_name":"Stop"}"#,
        r#"{"session_id":"s","hook_event_name":"PermissionRequest"}"#,
    ] {
        assert_eq!(kind(other), None, "{other}");
    }
}

#[test]
fn no_hold_means_no_wait_no_output_and_no_file_left() {
    let dir = scratch("none");
    let start = Instant::now();
    assert_eq!(held(&dir, QUESTION, |_| 0), None);
    // Far above a slow disk, far below any wait for an answer.
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(!hold::waiting(&dir_in(&dir), "toolu_1"));
    // Nothing to hold: the app is not even asked.
    let stop = r#"{"hook_event_name":"Stop","session_id":"s"}"#;
    let mut asked = false;
    assert_eq!(
        held(&dir, stop, |_| {
            asked = true;
            5
        }),
        None
    );
    assert!(!asked);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_answer_on_the_card_comes_back_as_the_decision() {
    let dir = scratch("answer");
    let folder = dir_in(&dir);
    let out = held(&dir, QUESTION, |id| {
        let request = hold::read_request(&folder, id).unwrap();
        assert_eq!(request.session, "s-1");
        assert!(!request.approval);
        assert_eq!(request.tool_name, "AskUserQuestion");
        assert_eq!(request.tool_input["questions"][0]["question"], "Go?");
        let reply = Reply::Answers {
            answers: vec![("Go?".into(), "Yes".into())],
        };
        assert_eq!(answer(&folder, id, &reply), Sent::Taken);
        30
    })
    .unwrap();
    assert!(out.contains(r#""answers":{"Go?":"Yes"}"#), "{out}");
    assert!(!hold::waiting(&folder, "toolu_1"));

    let out = held(&dir, BASH, |id| {
        answer(&folder, id, &Reply::Deny);
        30
    })
    .unwrap();
    assert!(out.contains(r#""behavior":"deny""#), "{out}");
    assert!(out.contains("The user denied this on the card."), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn answer_in_the_app_and_a_timeout_print_nothing() {
    let dir = scratch("pass");
    let folder = dir_in(&dir);
    let out = held(&dir, QUESTION, |id| {
        answer(&folder, id, &Reply::PASS);
        30
    });
    assert_eq!(out, None);
    let start = Instant::now();
    assert_eq!(held(&dir, BASH, |_| 1), None);
    assert!(
        start.elapsed() >= Duration::from_secs(1),
        "it held the whole second"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// An app that holds and is gone at once; `again` is what another app says.
struct Crashed<'a> {
    again: Holding<'a>,
    gone: bool,
}

impl App for Crashed<'_> {
    fn waits(&mut self, _session: &str, _ask: Ask) {}
    fn answered(&mut self, _session: &str) {}
    fn hold(&mut self, _id: &str) -> u64 {
        60
    }
    fn holds(&mut self) -> bool {
        !self.gone
    }
    fn hold_again(&mut self, id: &str) -> u64 {
        self.gone = false;
        (self.again)(id)
    }
    fn denied(&self) -> &str {
        "Denied."
    }
}

fn after_a_crash(dir: &Path, again: impl FnMut(&str) -> u64) -> Option<String> {
    let host = std::sync::Arc::new(Fake::default());
    let claude = Claude::new(Places::default(), host.clone());
    let hook = Hook {
        agent: &claude,
        host: &*host,
        folder: dir,
    };
    let mut app = Crashed {
        again: Box::new(again),
        gone: true,
    };
    hook.run(BASH, &mut app)
}

#[test]
fn a_question_whose_app_crashed_goes_to_the_other_app_or_to_the_agent() {
    let dir = scratch("crash");
    let folder = dir_in(&dir);
    let start = Instant::now();
    let mut asked = String::new();
    let out = after_a_crash(&dir, |id| {
        asked = id.to_string();
        assert!(hold::waiting(&folder, id), "the request is still there");
        assert_eq!(answer(&folder, id, &Reply::Allow), Sent::Taken);
        120
    });
    assert!(out.unwrap().contains(r#""behavior":"allow""#));
    assert!(!hold::waiting(&folder, &asked));

    // No other app takes it: the agent asks at once, and no file is left.
    assert_eq!(
        after_a_crash(&dir, |id| {
            asked = id.to_string();
            0
        }),
        None
    );
    assert!(!hold::waiting(&folder, &asked));
    assert!(start.elapsed() < Duration::from_secs(20));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_half_answered_question_goes_to_the_chat_and_still_waits() {
    let dir = scratch("half");
    let folder = dir_in(&dir);
    let two = QUESTION.replace(
        r#"[{"question":"Go?""#,
        r#"[{"question":"Where?","options":[]},{"question":"Go?""#,
    );
    let mut made = holds(|id| {
        let given = vec![("Where?".into(), "Here".into())];
        assert_eq!(answer(&folder, id, &Reply::Pass { given }), Sent::Taken);
        30
    });
    let out = run(&dir, &[&two], &mut made).remove(0).unwrap();
    assert!(out.contains(r#""permissionDecision":"ask""#), "{out}");
    assert!(
        out.contains(r#""questions":[{"question":"Question 2 of 2: Go?""#),
        "{out}"
    );
    assert!(out.contains(r#"{\"Where?\":\"Here\"}"#), "{out}");
    assert!(
        crate::hook::state_path(&dir, "s-1").exists(),
        "the chat still asks, so its mark stays"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_apps_own_text_is_printed_and_a_broken_one_is_not() {
    let dir = scratch("print");
    let folder = dir_in(&dir);
    let said = |reply: Reply, print: &str| {
        let mut made = holds(|id| {
            assert!(hold::read_request(&folder, id).unwrap().prints);
            let sent = answer_with(&folder, id, &reply, Some(print));
            assert_eq!(sent, Sent::Taken);
            30
        });
        run(&dir, &[BASH], &mut made).remove(0)
    };
    let newer = r#"{"hookSpecificOutput":{"of":"a newer app"}}"#;
    assert_eq!(said(Reply::Deny, newer).as_deref(), Some(newer));
    assert_eq!(said(Reply::Allow, ""), None, "the app wants no text");
    let own = said(Reply::Allow, "{ cut").unwrap();
    assert!(own.contains(r#""behavior":"allow""#), "{own}");
    let _ = std::fs::remove_dir_all(&dir);
}
