use super::*;

fn what(fields: &str) -> Option<What> {
    let text = format!(r#"{{"session_id":"s1","cwd":"C:\\work",{fields}}}"#);
    call(&text).map(|call| call.event.what)
}

fn tool_call(tool: &str, id: Option<&str>) -> Call {
    Call {
        tool: tool.to_string(),
        id: id.map(str::to_string),
    }
}

#[test]
fn each_hook_event_gets_its_neutral_word() {
    let bash = r#""tool_name":"Bash","tool_use_id":"t1""#;
    for (name, more, expected) in [
        ("SessionStart", "", What::Started),
        ("SessionEnd", "", What::Ended),
        ("UserPromptSubmit", "", What::Message),
        (
            "PreToolUse",
            bash,
            What::ToolStarts(tool_call("Bash", Some("t1"))),
        ),
        (
            "PostToolUse",
            bash,
            What::ToolDone(tool_call("Bash", Some("t1"))),
        ),
        (
            "PermissionRequest",
            r#""tool_name":"Bash""#,
            What::Approval(Some(tool_call("Bash", None))),
        ),
        (
            "Notification",
            r#""notification_type":"permission_prompt""#,
            What::Approval(None),
        ),
        ("Stop", "", What::TurnEnded(None)),
        (
            "Stop",
            r#""last_assistant_message":"Done.""#,
            What::TurnEnded(Some("Done.".into())),
        ),
    ] {
        let more = if more.is_empty() {
            String::new()
        } else {
            format!(",{more}")
        };
        let got = what(&format!(r#""hook_event_name":"{name}"{more}"#));
        assert_eq!(got, Some(expected), "{name}");
    }
}

#[test]
fn a_question_card_stays_a_question_when_the_app_asks_to_show_it() {
    for name in ["PreToolUse", "PermissionRequest"] {
        assert_eq!(
            what(&format!(
                r#""hook_event_name":"{name}","tool_name":"AskUserQuestion""#
            )),
            Some(What::Question(tool_call("AskUserQuestion", None))),
            "{name}"
        );
    }
}

#[test]
fn what_tells_nothing_gives_no_event() {
    assert_eq!(
        what(r#""hook_event_name":"Notification","notification_type":"idle_prompt""#),
        None
    );
    assert_eq!(what(r#""hook_event_name":"PreCompact""#), None);
    assert_eq!(call("not json"), None);
    assert_eq!(call(r#"{"hook_event_name":"Stop"}"#), None, "no session");
}

#[test]
fn an_event_names_its_session_folder_and_file() {
    let text = "\u{feff}{\"session_id\":\" s1 \",\"cwd\":\"C:\\\\work\",\"transcript_path\":\"C:\\\\t.jsonl\",\"hook_event_name\":\"Stop\"}";
    let event = call(text).unwrap().event;
    assert_eq!(event.session, "s1");
    assert_eq!(event.folder.as_deref(), Some(r"C:\work"));
    assert_eq!(event.transcript.as_deref(), Some(r"C:\t.jsonl"));
}
