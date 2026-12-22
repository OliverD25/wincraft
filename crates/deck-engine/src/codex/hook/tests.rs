use super::*;

fn hook(name: &str, more: &str) -> Option<Hook> {
    read(&format!(
        r#"{{"session_id":"0a1b","cwd":"/work/demo","hook_event_name":"{name}"{more}}}"#
    ))
}

fn call(tool: &str, id: Option<&str>) -> Call {
    Call {
        tool: tool.to_string(),
        id: id.map(str::to_string),
    }
}

#[test]
fn each_hook_event_gets_its_neutral_word() {
    let bash = r#","tool_name":"Bash","tool_use_id":"c1""#;
    for (name, more, expected) in [
        ("SessionStart", "", What::Started),
        ("SessionEnd", "", What::Ended),
        ("UserPromptSubmit", "", What::Message),
        (
            "PreToolUse",
            bash,
            What::ToolStarts(call("Bash", Some("c1"))),
        ),
        (
            "PermissionRequest",
            r#","tool_name":"Bash""#,
            What::Approval(Some(call("Bash", None))),
        ),
        ("Stop", "", What::TurnEnded(None)),
        (
            "Stop",
            r#","last_assistant_message":"Done.""#,
            What::TurnEnded(Some("Done.".into())),
        ),
    ] {
        let got = hook(name, more).map(|hook| hook.event.what);
        assert_eq!(got, Some(expected), "{name}");
    }
}

#[test]
fn a_permission_request_carries_its_command_and_description() {
    let more = r#","model":"some-model","turn_id":"t1","transcript_path":null,
        "tool_name":"Bash","tool_input":{"command":"echo hi > a.txt","description":"Write a file"}"#;
    let hook = hook("PermissionRequest", more).unwrap();
    assert_eq!(hook.event.session, "0a1b");
    assert_eq!(hook.event.folder.as_deref(), Some("/work/demo"));
    assert_eq!(hook.event.transcript, None);
    assert_eq!(hook.model.as_deref(), Some("some-model"));
    assert_eq!(hook.turn.as_deref(), Some("t1"));
    assert_eq!(hook.command.as_deref(), Some("echo hi > a.txt"));
    assert_eq!(
        hook.wait_text().as_deref(),
        Some("Write a file\necho hi > a.txt")
    );
}

#[test]
fn a_command_in_parts_and_a_long_one() {
    let parts = r#","tool_name":"Bash","tool_input":{"command":["ls","-l"]}"#;
    let listed = hook("PermissionRequest", parts).unwrap();
    assert_eq!(listed.wait_text().as_deref(), Some("ls -l"));

    let long = "x".repeat(900);
    let more = format!(r#","tool_name":"Bash","tool_input":{{"command":"{long}"}}"#);
    let asked = hook("PermissionRequest", &more).unwrap();
    assert_eq!(asked.command.as_deref(), Some(long.as_str()), "kept whole");
    let text = asked.wait_text().unwrap();
    assert_eq!(text.chars().count(), WAIT_CAP);
    assert!(text.ends_with('\u{2026}'));

    let started = hook("PreToolUse", parts).unwrap();
    assert_eq!(started.wait_text(), None, "nothing is asked");
}

#[test]
fn the_end_of_a_session_says_why() {
    let ended = hook("SessionEnd", r#","reason":"other""#).unwrap();
    assert_eq!(ended.reason.as_deref(), Some("other"));
}

#[test]
fn what_tells_nothing_gives_no_event() {
    assert_eq!(hook("PreCompact", ""), None);
    assert_eq!(hook("PreToolUse", ""), None, "no tool");
    assert_eq!(read("not json"), None);
    assert_eq!(read(r#"{"hook_event_name":"Stop"}"#), None, "no session");
}

#[test]
fn the_answer_to_a_permission_request() {
    for (allow, word) in [(true, "allow"), (false, "deny")] {
        let value: Value = serde_json::from_str(&permission_answer(allow, "No.")).unwrap();
        let output = &value["hookSpecificOutput"];
        assert_eq!(output["hookEventName"], "PermissionRequest");
        assert_eq!(output["decision"]["behavior"], word);
        let told = output["decision"].get("message").and_then(Value::as_str);
        assert_eq!(told, (!allow).then_some("No."));
    }
}
