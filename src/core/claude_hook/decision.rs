//! The one JSON the hook prints after the user answered on ClaudeDeck's
//! card, in the shape Claude Code reads (code.claude.com/docs/en/hooks,
//! checked 2026-12-15). Anything else prints nothing, and the chat asks in
//! the app as before.

use deck_engine::json::Json;
use serde_json::Value;

use crate::core::claude_hold::Reply;

/// What Claude reads when the user denied a permission on the card.
pub const DENY_MESSAGE: &str = "The user denied this from WinCraft's Fleet card.";

/// The hook's output for this reply: a question's answers for a
/// PreToolUse, or allow or deny for a PermissionRequest. None for "Answer
/// in the app", a reply of the wrong kind, or an input that is not a JSON
/// object.
pub fn output(approval: bool, tool_input: Option<&Json>, reply: &Reply) -> Option<String> {
    let specific = match (approval, reply) {
        (false, Reply::Answers { answers }) if !answers.is_empty() => {
            question(tool_input?, answers)?
        }
        (true, Reply::Allow) => permission("allow", None),
        (true, Reply::Deny) => permission("deny", Some(DENY_MESSAGE)),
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

/// The input as a plain JSON value, for the request WinCraft reads.
pub fn plain(input: Option<&Json>) -> Value {
    input
        .and_then(|input| serde_json::to_value(input).ok())
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests;
