use serde_json::json;

use super::*;
use crate::claude::session_book::made::{self, MIDNIGHT};

const AT: u64 = MIDNIGHT;

fn what(line: &str) -> What<'_> {
    let record = read(line).expect("a record");
    assert_eq!(record.at, AT);
    record.what
}

fn typed(text: &str, more: &str) -> Option<bool> {
    let line = made::user(AT, json!(text), more);
    match what(&line) {
        What::Typed { starts } => Some(starts),
        What::Note => None,
        other => panic!("{other:?}"),
    }
}

#[test]
fn only_the_users_own_words_are_a_message() {
    let human = "\"origin\":{\"kind\":\"human\"},";
    let peer = "\"origin\":{\"kind\":\"peer\"},";
    let old = "";
    for (text, more, own) in [
        ("Fix it", human, Some(true)),
        (
            "<system-reminder>x</system-reminder> Fix it",
            human,
            Some(true),
        ),
        (
            "<command-message>review</command-message>",
            human,
            Some(true),
        ),
        ("<command-name>/compact</command-name>", human, Some(false)),
        ("Fix it", old, Some(true)),
        ("<command-message>review</command-message>", old, Some(true)),
        ("<command-name>/compact</command-name>", old, None),
        ("<local-command-stdout>ok</local-command-stdout>", old, None),
        ("<task-notification>done", old, None),
        ("Fix it", peer, None),
        ("Fix it", "\"isMeta\":true,", None),
        ("", old, None),
    ] {
        assert_eq!(typed(text, more), own, "{text} {more}");
    }
    let picture = made::user(AT, json!([{"type": "image"}]), "");
    assert_eq!(what(&picture), What::Typed { starts: true });
}

#[test]
fn a_message_sent_while_the_agent_works_is_told_from_the_apps_notes() {
    let sent = |more: serde_json::Value| {
        let mut sent =
            json!({"type": "queued_command", "prompt": "Also this", "commandMode": "prompt"});
        for (key, value) in more.as_object().unwrap() {
            sent[key] = value.clone();
        }
        // The type stands first in real lines.
        let sent = sent
            .to_string()
            .replace("\"type\":\"queued_command\"", "\"x\":0");
        format!(
            "{{\"parentUuid\":\"p\",\"isSidechain\":false,\"attachment\":{{\"type\":\"queued_command\",{},\"type\":\"attachment\",\"timestamp\":\"{}\"}}",
            &sent[1..],
            crate::time::iso_with_offset((AT / 1000) as i64, 0)
        )
    };
    for (more, own) in [
        (json!({"origin": {"kind": "human"}}), true),
        (json!({}), true),
        (json!({"origin": {"kind": "peer"}, "isMeta": true}), false),
        (json!({"commandMode": "task-notification"}), false),
        (json!({"prompt": "<ci-monitor-event>"}), false),
        (
            json!({"prompt": [{"type": "text", "text": "And this"}]}),
            true,
        ),
    ] {
        let line = sent(more);
        let expected = if own { What::Queued } else { What::Other };
        assert_eq!(what(&line), expected, "{line}");
    }
}

#[test]
fn results_stops_and_compactions_are_told_apart() {
    assert_eq!(
        what(&made::result(AT, "toolu_7")),
        What::Results(vec!["toolu_7"])
    );
    assert_eq!(what(&made::stopped(AT)), What::Stopped);
    let summary = made::user(AT, json!("So far"), "\"isCompactSummary\":true,");
    assert_eq!(what(&summary), What::Compacted);
}

#[test]
fn a_reply_ends_the_turn_unless_it_calls_a_tool() {
    let ends = Reply {
        ends: true,
        ..Reply::default()
    };
    assert_eq!(what(&made::said(AT)), What::Reply(ends));
}

#[test]
fn a_question_is_a_call_that_asks_the_user() {
    for (tool, asks) in [
        ("AskUserQuestion", true),
        ("ExitPlanMode", true),
        ("Bash", false),
    ] {
        // A time in the tool's input is not the record's time.
        let line = made::called(AT, tool, json!({"timestamp": "2020-01-01T00:00:00Z"}));
        let What::Reply(reply) = what(&line) else {
            panic!("no reply");
        };
        assert!(!reply.ends);
        assert_eq!(
            (reply.calls.len(), reply.calls[0].asks),
            (1, asks),
            "{tool}"
        );
        assert_eq!(reply.calls[0].id, made::call_id(AT));
    }
}

#[test]
fn a_failed_request_ends_the_turn() {
    let line = made::said(AT).replace("\"uuid\":", "\"isApiErrorMessage\":true,\"uuid\":");
    assert!(matches!(
        what(&line),
        What::Reply(Reply {
            ends: true,
            failed: true,
            ..
        })
    ));
}

#[test]
fn other_lines_are_no_records() {
    let side = made::typed(AT, "x").replace("\"isSidechain\":false", "\"isSidechain\":true");
    for line in ["", "{\"type\":\"mode\"}", "{\"parentUuid\":", side.as_str()] {
        assert_eq!(read(line), None, "{line}");
    }
}
