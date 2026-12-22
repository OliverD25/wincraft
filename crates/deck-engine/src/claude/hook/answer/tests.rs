//! The decision JSON, pinned to the shape Claude Code reads today.

use super::*;
use serde_json::Value;

const DENIED: &str = "The user denied this on the card.";

fn output(approval: bool, input: Option<&Json>, reply: &Reply) -> Option<String> {
    let asks = Asks {
        approval,
        tool: String::new(),
        id: None,
        input: input.cloned(),
    };
    super::output(&asks, reply, DENIED)
}

fn input(text: &str) -> Json {
    serde_json::from_str(text).unwrap()
}

const ASK: &str = r#"{"questions":[{"question":"Which colour?","header":"Colour","multiSelect":false,"options":[{"label":"Blue","description":"Calm"},{"label":"Red","description":"Loud"}]},{"question":"Which sizes?","header":"Size","multiSelect":true,"options":[{"label":"S","description":""},{"label":"M","description":""}]}],"metadata":{"source":"x"}}"#;

#[test]
fn a_question_is_allowed_with_its_answers_and_its_questions_unchanged() {
    let reply = Reply::Answers {
        answers: vec![
            ("Which colour?".into(), "Blue".into()),
            ("Which sizes?".into(), "S, M".into()),
        ],
    };
    let text = output(false, Some(&input(ASK)), &reply).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    let specific = &value["hookSpecificOutput"];
    assert_eq!(specific["hookEventName"], "PreToolUse");
    assert_eq!(specific["permissionDecision"], "allow");
    let updated = &specific["updatedInput"];
    let original: Value = serde_json::from_str(ASK).unwrap();
    assert_eq!(updated["questions"], original["questions"]);
    assert_eq!(
        updated["metadata"], original["metadata"],
        "every other key stays"
    );
    assert_eq!(updated["answers"]["Which colour?"], "Blue");
    assert_eq!(updated["answers"]["Which sizes?"], "S, M");
    assert!(text.starts_with(r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse""#));
    assert!(!text.contains('\n'), "one line");
}

#[test]
fn free_text_is_the_answer_itself_and_an_old_answers_key_is_replaced() {
    let with_old = r#"{"questions":[{"question":"Name?","options":[]}],"answers":{"Name?":"old"}}"#;
    let reply = Reply::Answers {
        answers: vec![("Name?".into(), "My own words".into())],
    };
    let text = output(false, Some(&input(with_old)), &reply).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        value["hookSpecificOutput"]["updatedInput"]["answers"],
        serde_json::json!({"Name?": "My own words"})
    );
    assert_eq!(text.matches("\"answers\"").count(), 1);
}

#[test]
fn approvals_allow_or_deny_once_and_never_add_a_rule() {
    let allow = output(true, None, &Reply::Allow).unwrap();
    assert_eq!(
        allow,
        r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#
    );
    let deny = output(true, None, &Reply::Deny).unwrap();
    let value: Value = serde_json::from_str(&deny).unwrap();
    assert_eq!(value["hookSpecificOutput"]["decision"]["behavior"], "deny");
    assert_eq!(value["hookSpecificOutput"]["decision"]["message"], DENIED);
    assert!(!allow.contains("updatedPermissions") && !deny.contains("updatedPermissions"));
}

#[test]
fn pass_wrong_kinds_and_bad_inputs_print_nothing() {
    let answers = Reply::Answers {
        answers: vec![("Q".into(), "A".into())],
    };
    assert_eq!(output(false, Some(&input(ASK)), &Reply::Pass), None);
    assert_eq!(output(true, None, &Reply::Pass), None);
    assert_eq!(
        output(true, None, &answers),
        None,
        "answers for an approval"
    );
    assert_eq!(output(false, Some(&input(ASK)), &Reply::Allow), None);
    assert_eq!(output(false, None, &answers), None, "no input");
    assert_eq!(output(false, Some(&input("[1]")), &answers), None);
    let none = Reply::Answers { answers: vec![] };
    assert_eq!(output(false, Some(&input(ASK)), &none), None);
}
