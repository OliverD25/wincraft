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
    assert_eq!(output(false, Some(&input(ASK)), &Reply::PASS), None);
    assert_eq!(output(true, None, &Reply::PASS), None);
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

fn pass(pairs: &[(&str, &str)]) -> Reply {
    let given = pairs.iter().map(|(q, a)| (q.to_string(), a.to_string()));
    Reply::Pass {
        given: given.collect(),
    }
}

#[test]
fn a_half_answered_card_leaves_only_the_open_questions_to_the_chat() {
    let given = pass(&[("Which colour?", "Blue, or \"my own\"")]);
    let text = output(false, Some(&input(ASK)), &given).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    let specific = &value["hookSpecificOutput"];
    assert_eq!(specific["hookEventName"], "PreToolUse");
    assert_eq!(specific["permissionDecision"], "ask", "never for the user");
    let original: Value = serde_json::from_str(ASK).unwrap();
    let updated = &specific["updatedInput"];
    let mut open = original["questions"][1].clone();
    open["question"] = "Question 2 of 2: Which sizes?".into();
    assert_eq!(updated["questions"], serde_json::json!([open]));
    assert_eq!(updated["metadata"], original["metadata"]);
    assert!(updated.get("answers").is_none());
    let context = specific["additionalContext"].as_str().unwrap();
    let answers = r#"{"Which colour?":"Blue, or \"my own\""}"#;
    assert!(context.ends_with(answers), "{context}");
    assert!(!text.contains('\n'), "one line");
}

#[test]
fn the_open_questions_say_their_place_among_all_of_them() {
    let ask = r#"{"questions":[{"question":"A?"},{"question":"B?"},{"question":"C?"},{"question":"D?"}]}"#;
    let shown = |given: &[(&str, &str)]| -> Vec<String> {
        let text = output(false, Some(&input(ask)), &pass(given)).unwrap();
        let value: Value = serde_json::from_str(&text).unwrap();
        let specific = &value["hookSpecificOutput"];
        let context = specific["additionalContext"].as_str().unwrap();
        for (question, answer) in given {
            let pair = format!("\"{question}\":\"{answer}\"");
            assert!(context.contains(&pair), "as Claude wrote it: {context}");
        }
        let questions = specific["updatedInput"]["questions"].as_array().unwrap();
        let texts = questions.iter().map(|one| one["question"].as_str());
        texts.map(|text| text.unwrap().to_string()).collect()
    };
    let gap = shown(&[("A?", "1"), ("C?", "3")]);
    assert_eq!(gap, ["Question 2 of 4: B?", "Question 4 of 4: D?"]);
    let last = shown(&[("A?", "1"), ("B?", "2")]);
    assert_eq!(last, ["Question 3 of 4: C?", "Question 4 of 4: D?"]);
}

#[test]
fn a_pass_that_leaves_no_question_or_names_none_lets_the_chat_ask_all() {
    let all = pass(&[("Which colour?", "Blue"), ("Which sizes?", "S")]);
    assert_eq!(output(false, Some(&input(ASK)), &all), None);
    let other = pass(&[("Another call?", "Blue")]);
    assert_eq!(output(false, Some(&input(ASK)), &other), None);
    let one = pass(&[("Which colour?", "Blue")]);
    assert_eq!(output(true, Some(&input(ASK)), &one), None, "an approval");
    assert_eq!(output(false, None, &one), None);
}
