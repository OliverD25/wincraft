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
