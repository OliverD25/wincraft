use super::*;

/// A line of a session file at `second` of a made-up minute.
pub(in crate::codex) fn line(second: u32, kind: &str, payload: &str) -> String {
    format!(
        r#"{{"timestamp":"2027-01-15T07:50:{second:02}.000Z","ordinal":1,"type":"{kind}","payload":{payload}}}"#
    )
}

pub(in crate::codex) fn prompt(second: u32, text: &str) -> String {
    let item = format!(
        r#"{{"type":"item_completed","item":{{"type":"UserMessage","content":[{{"type":"text","text":"{text}"}}]}}}}"#
    );
    line(second, "event_msg", &item)
}

fn event(second: u32, payload: &str) -> String {
    line(second, "event_msg", payload)
}

fn item(second: u32, payload: &str) -> String {
    line(second, "response_item", payload)
}

fn read(lines: &[String]) -> Rollout {
    let mut rollout = Rollout::default();
    for line in lines {
        assert_eq!(rollout.line(line), Seen::Known, "{line}");
    }
    rollout
}

fn at(second: u64) -> u64 {
    timestamp_ms("\"timestamp\":\"2027-01-15T07:50:00.000Z\"").unwrap() + second * 1000
}

#[test]
fn the_meta_line_says_what_the_session_is() {
    let meta = r#"{"id":"0a","timestamp":"2027-01-15T07:50:01.000Z","cwd":"/work/demo","originator":"codex-tui","source":"cli","thread_source":"user","git":{"branch":"main"},"forked_from_id":"0b"}"#;
    let rollout = read(&[line(2, "session_meta", meta)]);
    assert_eq!(rollout.cwd.as_deref(), Some("/work/demo"));
    assert_eq!(rollout.branch.as_deref(), Some("main"));
    assert_eq!(rollout.forked_from.as_deref(), Some("0b"));
    assert_eq!(rollout.created, Some(at(1)));
    assert!(!rollout.exec && !rollout.subagent);

    let exec = r#"{"originator":"codex_exec","source":"exec"}"#;
    assert!(read(&[line(1, "session_meta", exec)]).exec);
    for sub in [
        r#"{"source":{"subagent":"review"}}"#,
        r#"{"thread_source":"subagent"}"#,
    ] {
        assert!(read(&[line(1, "session_meta", sub)]).subagent, "{sub}");
    }
}

#[test]
fn a_turn_works_until_it_is_complete() {
    let mut lines = vec![
        event(1, r#"{"type":"task_started","model_context_window":1000}"#),
        prompt(2, "Count the stock"),
        item(
            3,
            r#"{"type":"function_call","name":"exec_command","call_id":"c1"}"#,
        ),
    ];
    let rollout = read(&lines);
    assert_eq!(rollout.working, Some(true));
    assert_eq!(rollout.started, Some(at(1)));
    assert_eq!(rollout.asked_at, Some(at(2)));
    assert_eq!(rollout.end, End::ToolCalled);
    assert_eq!(rollout.pending.unwrap().1.to, "run a command");

    lines.push(item(4, r#"{"type":"function_call_output","call_id":"c1"}"#));
    assert_eq!(read(&lines).end, End::ToolDone);

    lines.push(event(
        5,
        r#"{"type":"token_count","info":{"last_token_usage":{"input_tokens":400},"model_context_window":1000}}"#,
    ));
    lines.push(event(
        6,
        r#"{"type":"task_complete","last_agent_message":"**Twelve** items."}"#,
    ));
    let rollout = read(&lines);
    assert_eq!(rollout.working, Some(false));
    assert_eq!(rollout.end, End::Replied);
    assert_eq!(rollout.text.as_deref(), Some("Twelve items."));
    assert_eq!(rollout.turned_at, Some(at(6)));
    assert_eq!((rollout.tokens, rollout.window), (Some(400), Some(1000)));
    assert_eq!(rollout.newest, Some(at(6)));
    let reply = Reply {
        at: at(6),
        text: "**Twelve** items.".into(),
    };
    assert_eq!(rollout.replies, [reply]);
}

#[test]
fn an_aborted_or_failed_turn_says_so() {
    let start = event(1, r#"{"type":"task_started"}"#);
    let aborted = event(2, r#"{"type":"turn_aborted","reason":"interrupted"}"#);
    let rollout = read(&[start.clone(), aborted]);
    assert_eq!(
        (rollout.working, rollout.end),
        (Some(false), End::Interrupted)
    );

    let error = event(2, r#"{"type":"error","message":"no"}"#);
    let complete = event(3, r#"{"type":"task_complete"}"#);
    let rollout = read(&[start, error, complete]);
    assert_eq!((rollout.working, rollout.end), (Some(false), End::Failed));
}

#[test]
fn the_title_is_the_first_typed_prompt() {
    let injected = item(
        1,
        r##"{"type":"message","role":"user","content":[{"type":"input_text","text":"<environment_context>x"}],"meta":{"content_item_kinds":["environments.environment_context"]}}"##,
    );
    let unmarked = item(
        2,
        r##"{"type":"message","role":"user","content":[{"type":"input_text","text":"# AGENTS.md instructions"}]}"##,
    );
    let developer = item(
        3,
        r#"{"type":"message","role":"developer","content":[{"type":"input_text","text":"Be kind"}]}"#,
    );
    let typed = item(
        4,
        r###"{"type":"message","role":"user","content":[{"type":"input_text","text":"## Fix the build\nand more"}],"meta":{"content_item_kinds":["user.text"]}}"###,
    );
    let rollout = read(&[injected, unmarked, developer, typed, prompt(5, "Second")]);
    assert_eq!(rollout.title.as_deref(), Some("Fix the build and more"));

    let old = event(1, r#"{"type":"user_message","message":"Old form"}"#);
    assert_eq!(read(&[old]).title.as_deref(), Some("Old form"));

    let long = prompt(1, &"word ".repeat(40));
    let title = read(&[long]).title.unwrap();
    assert!(title.chars().count() <= TITLE_CAP && title.ends_with('\u{2026}'));
}

#[test]
fn only_the_last_replies_are_kept() {
    let lines: Vec<String> = (0..30)
        .map(|n| {
            let done = format!(r#"{{"type":"task_complete","last_agent_message":"r{n}"}}"#);
            event(n, &done)
        })
        .collect();
    let rollout = read(&lines);
    assert_eq!(rollout.replies.len(), KEEP_REPLIES);
    assert_eq!(rollout.replies.back().unwrap().text, "r29");
}

#[test]
fn a_new_form_is_counted_and_breaks_nothing() {
    let mut rollout = Rollout::default();
    assert_eq!(
        rollout.line(&line(1, "new_thing", "{}")),
        Seen::Unknown("new_thing".into())
    );
    assert_eq!(
        rollout.line(&event(2, r#"{"type":"new_event"}"#)),
        Seen::Unknown("event_msg/new_event".into())
    );
    assert_eq!(rollout.line("not json"), Seen::Bad);
    assert_eq!(rollout.line("[1]"), Seen::Bad);
    assert_eq!(rollout.line("{}"), Seen::Unknown(String::new()));
    assert_eq!(
        rollout.line(&event(3, r#"{"type":"token_count","info":null}"#)),
        Seen::Known
    );
    assert_eq!(rollout.working, None);
}
