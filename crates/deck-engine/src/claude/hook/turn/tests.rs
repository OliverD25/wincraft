use super::*;

/// A turn that asked, then got Stop hook feedback and a tool result, and
/// ended with a short reply that does not ask.
pub const TURN_WITH_FEEDBACK: &str = concat!(
    r#"{"type":"user","message":{"role":"user","content":"Old prompt"}}"#,
    "\n",
    r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Old reply?"}]}}"#,
    "\n",
    r#"{"type":"user","message":{"role":"user","content":"Fix the build"}}"#,
    "\n",
    r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Done."},{"type":"tool_use","name":"mcp__ccd_turn__wrap_up","input":{"recap":"r","ask":"Push it now?"}}]}}"#,
    "\n",
    r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"Stop hook feedback: save the task"}}"#,
    "\n",
    r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Edit","input":{}}]}}"#,
    "\n",
    r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"ok"}]}}"#,
    "\n",
    r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Saved the task."}]}}"#,
    "\n",
);

#[test]
fn the_last_turn_starts_at_the_users_own_message() {
    let (text, ask) = turn_of(TURN_WITH_FEEDBACK);
    assert_eq!(text, "Saved the task.");
    assert_eq!(ask, "Push it now?");
    // The turn before had no wrap_up: its question is not this turn's.
    let (text, ask) = turn_of(concat!(
        r#"{"type":"user","message":{"content":"Q"}}"#,
        "\n",
        r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"wrap_up","input":{"ask":"Old?"}}]}}"#,
        "\n",
        r#"{"type":"user","origin":{"kind":"human"},"message":{"content":"New"}}"#,
        "\n",
        r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Fine."}]}}"#,
    ));
    assert_eq!((text.as_str(), ask.as_str()), ("Fine.", ""));
}

const BOX: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"b1","name":"mcp__ccd_turn__wrap_up","input":{"ask":"Release it now?"}}]}}"#;
const PROMPT: &str = r#"{"type":"user","message":{"content":"Draw the icon"}}"#;
const CARD: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"q1","name":"AskUserQuestion","input":{}}]}}"#;
const ANSWER: &str = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"q1","content":"Later"}]}}"#;
const CLOSING: &str =
    r#"{"type":"assistant","message":{"content":[{"type":"text","text":"It waits."}]}}"#;

/// Seen on 2026-12-23: the user answered on Fleet's card, and 15 seconds
/// later a second card said the chat asks.
#[test]
fn a_box_from_before_an_answered_question_card_asks_nothing() {
    let turn = [PROMPT, BOX, CARD, ANSWER, CLOSING].join("\n");
    assert_eq!(turn_of(&turn), ("It waits.".into(), String::new()));

    let open = [PROMPT, BOX, CARD, CLOSING].join("\n");
    assert_eq!(turn_of(&open).1, "Release it now?", "nobody answered yet");

    let after = [PROMPT, CARD, ANSWER, BOX, CLOSING].join("\n");
    assert_eq!(turn_of(&after).1, "Release it now?", "a new question");
}

#[test]
fn a_message_typed_while_the_turn_ran_answers_the_box() {
    let typed = |rest: &str| {
        format!(r#"{{"type":"attachment","attachment":{{"type":"queued_command"{rest}}}}}"#)
    };
    let ask = |entry: &str| turn_of(&[PROMPT, BOX, entry, CLOSING].join("\n")).1;
    let human = r#","commandMode":"prompt","origin":{"kind":"human"}"#;
    assert_eq!(ask(&typed(human)), "");
    assert_eq!(ask(&typed(r#","commandMode":"prompt""#)), "");
    for other in [
        r#","commandMode":"prompt","origin":{"kind":"peer"}"#,
        r#","commandMode":"task-notification""#,
    ] {
        assert_eq!(ask(&typed(other)), "Release it now?", "{other}");
    }
}

#[test]
fn which_user_entries_start_a_turn() {
    let prompt = |json: &str| {
        let entry: Value = serde_json::from_str(json).expect("entry");
        let content = entry.get("message").and_then(|m| m.get("content")).cloned();
        is_user_prompt(&entry, content.as_ref())
    };
    assert!(prompt(r#"{"message":{"content":"hello"}}"#));
    assert!(prompt(r#"{"isCompactSummary":true,"isMeta":true}"#));
    assert!(prompt(r#"{"origin":{"kind":"human"},"isMeta":true}"#));
    assert!(!prompt(
        r#"{"origin":{"kind":"task-notification"},"message":{"content":"x"}}"#
    ));
    assert!(!prompt(r#"{"isMeta":true,"message":{"content":"x"}}"#));
    assert!(!prompt(
        r#"{"promptSource":"system","message":{"content":"x"}}"#
    ));
    assert!(!prompt(
        r#"{"message":{"content":[{"type":"tool_result"},{"type":"tool_result"}]}}"#
    ));
    assert!(prompt(
        r#"{"message":{"content":[{"type":"text","text":"hi"}]}}"#
    ));
}

#[test]
fn a_next_step_question_asks_even_when_the_text_does_not() {
    assert!(reply_asks("Done.", "Merge now?"));
    assert!(!reply_asks("Done.", "   "));
    assert!(reply_asks("Done. Which one?", ""));
}

#[test]
fn a_missing_transcript_reads_as_nothing() {
    assert_eq!(
        last_turn(Path::new("no/such/transcript.jsonl")),
        (String::new(), String::new())
    );
}
