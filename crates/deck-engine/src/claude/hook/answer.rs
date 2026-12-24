//! The one JSON the hook prints after the user answered on the card, in the
//! shape Claude Code reads (code.claude.com/docs/en/hooks, checked
//! 2026-12-15). A question of several parts that goes to the app with some
//! of them answered asks only the others there. Anything else prints
//! nothing, and the chat asks in the app as before.

use crate::agent::hook::Asks;
use crate::hold::Reply;
use crate::json::Json;

/// What Claude reads about the questions that were answered on the card.
const GIVEN: &str = "The user already answered some questions of this AskUserQuestion call on a card outside of the chat, so only the other questions were shown here. Take these answers as the user's own, together with the ones in the tool's result, and do not ask them again. The number in front of each question shown here, such as \"Question 3 of 4: \", was added for the user and is not part of your question. Question and answer:";

/// The hook's output for this reply: a question's answers for a
/// PreToolUse, or allow or deny for a PermissionRequest. None for "Answer
/// in the app" with nothing answered yet, a reply of the wrong kind, or an
/// input that is not a JSON object. `denied` is what Claude reads when the user denied it.
pub fn output(asks: &Asks, reply: &Reply, denied: &str) -> Option<String> {
    let specific = match (asks.approval, reply) {
        (false, Reply::Answers { answers }) if !answers.is_empty() => {
            question(asks.input.as_ref()?, answers)?
        }
        (false, Reply::Pass { given }) if !given.is_empty() => {
            the_rest(asks.input.as_ref()?, given)?
        }
        (true, Reply::Allow) => permission("allow", None),
        (true, Reply::Deny) => permission("deny", Some(denied)),
        _ => return None,
    };
    let root = Json::Object(vec![("hookSpecificOutput".to_string(), specific)]);
    serde_json::to_string(&root).ok()
}

/// PreToolUse allows the AskUserQuestion call with the answers in its
/// input. `updatedInput` replaces the whole input, so every key of it is
/// kept, `questions` unchanged.
fn question(input: &Json, answers: &[(String, String)]) -> Option<Json> {
    let mut updated = input.clone();
    updated.remove("answers");
    let Json::Object(entries) = &mut updated else {
        return None;
    };
    let answers = answers
        .iter()
        .map(|(question, answer)| (question.clone(), Json::text(answer)))
        .collect();
    entries.push(("answers".to_string(), Json::Object(answers)));
    Some(Json::Object(vec![
        ("hookEventName".to_string(), Json::text("PreToolUse")),
        ("permissionDecision".to_string(), Json::text("allow")),
        ("updatedInput".to_string(), updated),
    ]))
}

/// PreToolUse hands the call back to the user with only the questions that
/// have no answer yet, and tells Claude the others' answers. "ask", for in
/// auto mode a changed call with no decision can be denied. None when no
/// question would be left, or none was given. The app counts only what it
/// gets ("1 of 2"), so each question says its own place among all of them.
fn the_rest(input: &Json, given: &[(String, String)]) -> Option<Json> {
    let mut updated = input.clone();
    updated.remove("answers");
    let Some(Json::Array(questions)) = updated.get_mut("questions") else {
        return None;
    };
    let all = questions.len();
    let mut place = 0;
    questions.retain_mut(|question| {
        place += 1;
        let Some(text) = question.get("question").and_then(Json::as_str) else {
            return true;
        };
        if given.iter().any(|(answered, _)| text == answered) {
            return false;
        }
        let numbered = Json::text(&format!("Question {place} of {all}: {text}"));
        if let Some(text) = question.get_mut("question") {
            *text = numbered;
        }
        true
    });
    if questions.is_empty() || questions.len() == all {
        return None;
    }
    let answers = given
        .iter()
        .map(|(question, answer)| (question.clone(), Json::text(answer)))
        .collect();
    let answers = serde_json::to_string(&Json::Object(answers)).ok()?;
    let context = format!("{GIVEN} {answers}");
    Some(Json::Object(vec![
        ("hookEventName".to_string(), Json::text("PreToolUse")),
        ("permissionDecision".to_string(), Json::text("ask")),
        ("updatedInput".to_string(), updated),
        ("additionalContext".to_string(), Json::text(&context)),
    ]))
}

/// PermissionRequest decides once: allow or deny, never a rule that
/// lasts.
fn permission(behavior: &str, message: Option<&str>) -> Json {
    let mut decision = vec![("behavior".to_string(), Json::text(behavior))];
    if let Some(message) = message {
        decision.push(("message".to_string(), Json::text(message)));
    }
    Json::Object(vec![
        ("hookEventName".to_string(), Json::text("PermissionRequest")),
        ("decision".to_string(), Json::Object(decision)),
    ])
}

#[cfg(test)]
mod tests;
