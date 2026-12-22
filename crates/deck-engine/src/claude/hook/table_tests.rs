//! The decision table (`crate::hook`) on Claude Code's own events.

use std::path::{Path, PathBuf};

use super::super::{Claude, Places};
use super::turn::tests::TURN_WITH_FEEDBACK;
use super::*;
use crate::chats::Ask;
use crate::hook::{plan, state_path, App, Hook, Plan, Saved};
use crate::host::fake::Fake;

fn what(json: &str) -> What {
    let mut fields: serde_json::Value = serde_json::from_str(json).expect("test input");
    fields["session_id"] = "s-1".into();
    call(&fields.to_string()).expect("an event").event.what
}

fn saved(by: &str, tool: Option<&str>, id: Option<&str>, kind: &str) -> Saved {
    Saved {
        by: by.into(),
        tool_name: tool.map(str::to_string),
        tool_id: id.map(str::to_string),
        kind: kind.into(),
    }
}

/// The mark of a question at a turn's end, as every version wrote it.
fn at_stop() -> Saved {
    saved("Stop (reply asks)", None, None, "question")
}

fn never() -> bool {
    panic!("the transcript is read only at Stop")
}

fn waits(ask: Ask) -> Plan {
    Plan {
        answer: false,
        wait: Some(ask),
    }
}

const ANSWERED: Plan = Plan {
    answer: true,
    wait: None,
};

/// What the running app was told.
#[derive(Debug, PartialEq, Eq)]
pub enum Told {
    Waits(String, Ask),
    Answered(String),
    Hold(String),
}

/// How long the app holds the request with this id.
pub type Holding<'a> = Box<dyn FnMut(&str) -> u64 + 'a>;

/// A running app that writes down what it was told and holds as long as
/// `holds` says.
#[derive(Default)]
pub struct Made<'a> {
    pub told: Vec<Told>,
    pub holds: Option<Holding<'a>>,
}

impl App for Made<'_> {
    fn waits(&mut self, session: &str, ask: Ask) {
        self.told.push(Told::Waits(session.into(), ask));
    }

    fn answered(&mut self, session: &str) {
        self.told.push(Told::Answered(session.into()));
    }

    fn hold(&mut self, id: &str) -> u64 {
        self.told.push(Told::Hold(id.into()));
        self.holds.as_mut().map_or(0, |holds| holds(id))
    }

    fn denied(&self) -> &str {
        "The user denied this on the card."
    }
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("deck-engine-hook-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Runs the hook on these inputs, one after the other.
pub fn run(folder: &Path, inputs: &[&str], app: &mut Made) -> Vec<Option<String>> {
    let host = std::sync::Arc::new(Fake::default());
    let claude = Claude::new(Places::default(), host.clone());
    let hook = Hook {
        agent: &claude,
        host: &*host,
        folder,
    };
    inputs.iter().map(|input| hook.run(input, app)).collect()
}

#[test]
fn only_questions_and_permission_prompts_wait() {
    for (json, ask) in [
        (
            r#"{"hook_event_name":"PreToolUse","tool_name":"AskUserQuestion"}"#,
            Some(Ask::Question),
        ),
        (
            r#"{"hook_event_name":"PreToolUse","tool_name":"Bash"}"#,
            None,
        ),
        (
            r#"{"hook_event_name":"PermissionRequest","tool_name":"Bash"}"#,
            Some(Ask::Approval),
        ),
        (
            r#"{"hook_event_name":"Notification","notification_type":"permission_prompt"}"#,
            Some(Ask::Approval),
        ),
        (r#"{"hook_event_name":"SessionStart"}"#, None),
    ] {
        assert_eq!(plan(&what(json), None, never).wait, ask, "{json}");
    }
    for other in [
        r#"{"session_id":"s","hook_event_name":"Notification","notification_type":"idle_prompt"}"#,
        r#"{"session_id":"s","hook_event_name":"Notification","message":"Claude is waiting for your input"}"#,
        r#"{"session_id":"s"}"#,
    ] {
        assert_eq!(call(other), None, "{other}");
    }
}

#[test]
fn the_decision_table() {
    let ask = what(r#"{"hook_event_name":"PreToolUse","tool_name":"AskUserQuestion"}"#);
    assert_eq!(plan(&ask, None, never), waits(Ask::Question));
    let prompt = what(r#"{"hook_event_name":"UserPromptSubmit"}"#);
    let mark = saved("PreToolUse", Some("AskUserQuestion"), None, "question");
    // A message clears the chat's mark even when this hook kept no record
    // of it: an older hook may have set it.
    assert_eq!(plan(&prompt, None, never), ANSWERED);
    assert_eq!(plan(&prompt, Some(&mark), never), ANSWERED);
    let stop = what(r#"{"hook_event_name":"Stop"}"#);
    assert_eq!(
        plan(&stop, Some(&mark), || true),
        Plan {
            answer: true,
            wait: Some(Ask::Question)
        }
    );
    assert_eq!(plan(&stop, None, || false), Plan::default());
}

#[test]
fn a_tool_clears_only_its_own_mark() {
    let clears = |json: &str, mark: &Saved| plan(&what(json), Some(mark), never).answer;
    let by_id = saved(
        "PermissionRequest",
        Some("Bash"),
        Some("toolu_1"),
        "approval",
    );
    let same = r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","tool_use_id":"toolu_1"}"#;
    let other_call =
        r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","tool_use_id":"toolu_2"}"#;
    let other_tool = r#"{"hook_event_name":"PostToolUse","tool_name":"Read"}"#;
    assert!(clears(same, &by_id));
    assert!(!clears(other_call, &by_id));
    // No id on the call: the tool's name decides.
    let no_id = r#"{"hook_event_name":"PostToolUse","tool_name":"Bash"}"#;
    assert!(clears(no_id, &by_id));
    assert!(!clears(other_tool, &by_id));
    // A mark with no tool is cleared by any tool, also by a call that names
    // none.
    let no_tool = saved("PermissionRequest", None, None, "approval");
    assert!(clears(other_tool, &no_tool));
    assert!(clears(r#"{"hook_event_name":"PostToolUse"}"#, &no_tool));
}

#[test]
fn a_tool_never_clears_a_mark_set_at_a_turns_end() {
    let post = what(r#"{"hook_event_name":"PostToolUse","tool_name":"Bash"}"#);
    assert!(!plan(&post, Some(&at_stop()), never).answer);
    let message = what(r#"{"hook_event_name":"UserPromptSubmit"}"#);
    assert!(plan(&message, Some(&at_stop()), never).answer);
    let stop = what(r#"{"hook_event_name":"Stop"}"#);
    assert!(plan(&stop, Some(&at_stop()), || false).answer);
}

#[test]
fn a_question_card_stays_a_question_through_its_permission_events() {
    let card = saved(
        "PreToolUse",
        Some("AskUserQuestion"),
        Some("toolu_q"),
        "question",
    );
    let request = what(
        r#"{"hook_event_name":"PermissionRequest","tool_name":"AskUserQuestion","tool_use_id":"toolu_q"}"#,
    );
    assert_eq!(plan(&request, Some(&card), never), waits(Ask::Question));
    assert_eq!(plan(&request, None, never), waits(Ask::Question));
    let note =
        what(r#"{"hook_event_name":"Notification","notification_type":"permission_prompt"}"#);
    assert_eq!(plan(&note, Some(&card), never), waits(Ask::Question));
    // Any other tool's permission prompt is still an approval.
    let bash = what(r#"{"hook_event_name":"PermissionRequest","tool_name":"Bash"}"#);
    assert_eq!(plan(&bash, Some(&card), never), waits(Ask::Approval));
    let approval = saved("PermissionRequest", Some("Bash"), None, "approval");
    assert_eq!(plan(&note, Some(&approval), never), waits(Ask::Approval));
    assert_eq!(plan(&note, Some(&at_stop()), never), waits(Ask::Approval));
    assert_eq!(plan(&note, None, never), waits(Ask::Approval));
}

/// The mark's file is read by a hook of another version while the app
/// updates, so its bytes are pinned: the event's own name, the tool, its id
/// and the kind.
#[test]
fn the_marks_file_keeps_its_bytes() {
    let dir = scratch("bytes");
    let file = state_path(&dir, "abc");
    let read = || std::fs::read_to_string(&file).expect("a mark");
    let mut app = Made::default();
    for (input, text) in [
        (
            r#"{"hook_event_name":"PermissionRequest","session_id":"abc","tool_name":"Bash","tool_use_id":"toolu_9"}"#,
            r#"{"by":"PermissionRequest","tool_name":"Bash","tool_id":"toolu_9","kind":"approval"}"#,
        ),
        (
            r#"{"hook_event_name":"Notification","session_id":"abc","notification_type":"permission_prompt"}"#,
            r#"{"by":"Notification","tool_name":"Bash","tool_id":"toolu_9","kind":"approval"}"#,
        ),
        (
            r#"{"hook_event_name":"PreToolUse","session_id":"abc","tool_name":"AskUserQuestion"}"#,
            r#"{"by":"PreToolUse","tool_name":"AskUserQuestion","tool_id":null,"kind":"question"}"#,
        ),
        (
            r#"{"hook_event_name":"Stop","session_id":"abc","last_assistant_message":"Which one?"}"#,
            r#"{"by":"Stop (reply asks)","tool_name":null,"tool_id":null,"kind":"question"}"#,
        ),
        (
            r#"{"hook_event_name":"Notification","session_id":"abc","notification_type":"permission_prompt"}"#,
            r#"{"by":"Notification","tool_name":null,"tool_id":null,"kind":"approval"}"#,
        ),
    ] {
        run(&dir, &[input], &mut app);
        assert_eq!(read(), text);
        let back: Saved = serde_json::from_str(text).unwrap();
        assert_eq!(serde_json::to_string(&back).unwrap(), text);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_question_card_marks_and_its_answer_clears() {
    let dir = scratch("card");
    let mut app = Made::default();
    let done = r#"{"hook_event_name":"PostToolUse","session_id":"abc","tool_name":"AskUserQuestion","tool_use_id":"t1"}"#;
    run(
        &dir,
        &[
            r#"{"hook_event_name":"PreToolUse","session_id":" abc ","tool_name":"AskUserQuestion","tool_use_id":"t1"}"#,
            r#"{"hook_event_name":"PostToolUse","session_id":"abc","tool_name":"Read","tool_use_id":"t0"}"#,
            done,
            // Nothing is marked any more, so a second answer sends nothing.
            done,
        ],
        &mut app,
    );
    assert_eq!(
        app.told,
        [
            Told::Waits("abc".into(), Ask::Question),
            Told::Answered("abc".into()),
        ]
    );
    assert!(!state_path(&dir, "abc").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_call_without_a_session_does_nothing() {
    let dir = scratch("nosession");
    let mut app = Made::default();
    run(
        &dir,
        &[r#"{"hook_event_name":"PermissionRequest"}"#],
        &mut app,
    );
    assert!(app.told.is_empty());
    assert!(!dir.exists());
}

#[test]
fn a_turn_that_ends_with_a_question_marks_the_chat() {
    let dir = scratch("stop");
    std::fs::create_dir_all(&dir).unwrap();
    let transcript = dir.join("t.jsonl");
    std::fs::write(&transcript, TURN_WITH_FEEDBACK).unwrap();
    let stop = serde_json::json!({
        "hook_event_name": "Stop",
        "session_id": "s1",
        "transcript_path": transcript,
        "last_assistant_message": "Saved the task.",
    });
    let mut app = Made::default();
    run(&dir, &[&stop.to_string()], &mut app);
    assert_eq!(app.told, [Told::Waits("s1".into(), Ask::Question)]);
    let _ = std::fs::remove_dir_all(&dir);
}
