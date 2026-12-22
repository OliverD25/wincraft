//! The hook's half of a hold (`claude_hold`): a question card
//! (AskUserQuestion) or a permission request waits on ClaudeDeck's card
//! while the running WinCraft agrees, and the user's answer goes back to
//! Claude Code. In every other case nothing is written and nothing waits.

use std::path::Path;
use std::time::Duration;

use super::{decision, Input, ASK_TOOL};
use crate::core::claude_hold::{self, Request};

/// What a hook call may hold: Some(true) for a permission request,
/// Some(false) for a question with at least one question in it.
pub fn kind(input: &Input) -> Option<bool> {
    match input.event() {
        "PreToolUse" if input.tool() == ASK_TOOL && has_questions(input) => Some(false),
        // The desktop app asks permission to show a question card; that
        // one is the question, not a permission to answer.
        "PermissionRequest" if !input.tool().is_empty() && input.tool() != ASK_TOOL => Some(true),
        _ => None,
    }
}

fn has_questions(input: &Input) -> bool {
    let questions = input.tool_input.as_ref().and_then(|i| i.get("questions"));
    matches!(questions, Some(deck_engine::json::Json::Array(list)) if !list.is_empty())
}

/// The request's id: the tool call's own id, or, for a permission request
/// that has none, the chat, this process and the time.
pub fn hold_id(input: &Input, pid: u32, now: u64) -> String {
    let tool = claude_hold::safe_id(input.tool_id());
    if !tool.is_empty() {
        return tool;
    }
    let session = claude_hold::safe_id(input.session_id.as_deref().unwrap_or_default());
    format!("{session}-{pid}-{now}")
}

/// One hold. `ask` asks the running WinCraft and returns the hold in
/// seconds. Returns the JSON to print, if the user answered on the card.
pub fn run(
    input: &Input,
    dir: &Path,
    ask: impl FnOnce(&str) -> u64,
    every: Duration,
) -> Option<String> {
    let approval = kind(input)?;
    let session = input.session_id.as_deref().unwrap_or_default().trim();
    if session.is_empty() {
        return None;
    }
    let pid = std::process::id();
    let now = crate::core::clock::now_ms();
    let id = hold_id(input, pid, now);
    let request = Request {
        id: id.clone(),
        session: session.to_string(),
        approval,
        tool_name: input.tool().to_string(),
        tool_input: decision::plain(input.tool_input.as_ref()),
        cwd: input.cwd.clone().unwrap_or_default(),
        pid,
        at: now,
    };
    claude_hold::write_request(dir, &request).ok()?;
    let secs = ask(&id);
    if secs == 0 {
        claude_hold::finish(dir, &id);
        return None;
    }
    let reply = claude_hold::wait(dir, &id, Duration::from_secs(secs), every)?;
    decision::output(approval, input.tool_input.as_ref(), &reply)
}

#[cfg(test)]
mod tests;
