//! The input of a Claude Code hook as an `Event`. The question card and the
//! permission prompt each bring more than one event: the desktop app also
//! asks permission to show a card, and that is still the question.

use serde::Deserialize;

use super::turns::QUESTION_TOOL;
use crate::agent::event::{Call, Event, What};
use crate::files::strip_bom;

/// The fields read; every other field is skipped.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Input {
    hook_event_name: Option<String>,
    session_id: Option<String>,
    transcript_path: Option<String>,
    cwd: Option<String>,
    tool_name: Option<String>,
    tool_use_id: Option<String>,
    notification_type: Option<String>,
    last_assistant_message: Option<String>,
}

fn filled(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
}

/// None for text that is no hook input, a call with no session, and an
/// event that says nothing about where the chat stands (an idle reminder).
pub fn event(input: &str) -> Option<Event> {
    let input: Input = serde_json::from_str(strip_bom(input)).ok()?;
    let session = filled(input.session_id)?.trim().to_string();
    let call = filled(input.tool_name).map(|tool| Call {
        tool,
        id: filled(input.tool_use_id),
    });
    let card = call.as_ref().is_some_and(|call| call.tool == QUESTION_TOOL);
    let what = match input.hook_event_name.as_deref()? {
        "SessionStart" => What::Started,
        "SessionEnd" => What::Ended,
        "UserPromptSubmit" => What::Message,
        "PreToolUse" | "PermissionRequest" if card => What::Question(call?),
        "PreToolUse" => What::ToolStarts(call?),
        "PostToolUse" => What::ToolDone(call?),
        "PermissionRequest" => What::Approval(call),
        "Notification" if input.notification_type.as_deref() == Some("permission_prompt") => {
            What::Approval(call)
        }
        "Stop" => What::TurnEnded(filled(input.last_assistant_message)),
        _ => return None,
    };
    Some(Event {
        session,
        folder: filled(input.cwd),
        transcript: filled(input.transcript_path),
        what,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn what(fields: &str) -> Option<What> {
        let text = format!(r#"{{"session_id":"s1","cwd":"C:\\work",{fields}}}"#);
        event(&text).map(|event| event.what)
    }

    fn call(tool: &str, id: Option<&str>) -> Call {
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
                What::ToolStarts(call("Bash", Some("t1"))),
            ),
            (
                "PostToolUse",
                bash,
                What::ToolDone(call("Bash", Some("t1"))),
            ),
            (
                "PermissionRequest",
                r#""tool_name":"Bash""#,
                What::Approval(Some(call("Bash", None))),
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
                Some(What::Question(call("AskUserQuestion", None))),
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
        assert_eq!(event("not json"), None);
        assert_eq!(event(r#"{"hook_event_name":"Stop"}"#), None, "no session");
    }

    #[test]
    fn an_event_names_its_session_folder_and_file() {
        let text = "\u{feff}{\"session_id\":\" s1 \",\"cwd\":\"C:\\\\work\",\"transcript_path\":\"C:\\\\t.jsonl\",\"hook_event_name\":\"Stop\"}";
        let event = event(text).unwrap();
        assert_eq!(event.session, "s1");
        assert_eq!(event.folder.as_deref(), Some(r"C:\work"));
        assert_eq!(event.transcript.as_deref(), Some(r"C:\t.jsonl"));
    }
}
