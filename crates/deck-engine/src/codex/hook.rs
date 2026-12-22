//! The input of a Codex hook, and the answer to its permission request.

use serde::Deserialize;
use serde_json::{json, Value};

use crate::agent::event::{Call, Event, What};
use crate::agent::hook::{Asks, HookCall};
use crate::agent::words::cap;
use crate::card::approval::Wants;
use crate::files::strip_bom;

/// The text of a wait is cut to this many characters.
const WAIT_CAP: usize = 600;
/// Its "command" is the text of a patch, not a shell command.
const PATCH_TOOL: &str = "apply_patch";

/// The fields read; every other field is skipped.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Input {
    hook_event_name: Option<String>,
    session_id: Option<String>,
    transcript_path: Option<String>,
    cwd: Option<String>,
    model: Option<String>,
    turn_id: Option<String>,
    tool_name: Option<String>,
    tool_use_id: Option<String>,
    tool_input: Value,
    reason: Option<String>,
    last_assistant_message: Option<String>,
}

/// All a hook call says. `event` is the part every tool shares; the rest
/// has no place in `Event` yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hook {
    pub event: Event,
    /// Codex's own name for the event.
    pub name: String,
    /// The input of the tool call.
    pub input: Value,
    pub model: Option<String>,
    pub turn: Option<String>,
    /// The command of the tool call, whole.
    pub command: Option<String>,
    /// Why the agent says it needs the command.
    pub description: Option<String>,
    /// Why the session ended.
    pub reason: Option<String>,
}

impl Hook {
    /// What the user is asked to allow: the description, then the command.
    /// None for a call that waits for nothing.
    pub fn wait_text(&self) -> Option<String> {
        if !matches!(self.event.what, What::Approval(_)) {
            return None;
        }
        let parts: Vec<&str> = [&self.description, &self.command]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        (!parts.is_empty()).then(|| cap(&parts.join("\n"), WAIT_CAP))
    }
}

fn filled(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
}

/// A command is a string, or its parts in a list.
fn command_of(input: &Value) -> Option<String> {
    let command = input.get("command")?;
    let text = match command.as_array() {
        Some(parts) => parts
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" "),
        None => command.as_str()?.to_string(),
    };
    filled(Some(text))
}

/// None for text that is no hook input, a call with no session, and an
/// event the deck has no use for.
pub fn read(input: &str) -> Option<Hook> {
    let input: Input = serde_json::from_str(strip_bom(input)).ok()?;
    let session = filled(input.session_id)?.trim().to_string();
    let call = filled(input.tool_name).map(|tool| Call {
        tool,
        id: filled(input.tool_use_id),
    });
    let name = input.hook_event_name?;
    let what = match name.as_str() {
        "SessionStart" => What::Started,
        "SessionEnd" => What::Ended,
        "UserPromptSubmit" => What::Message,
        "PreToolUse" => What::ToolStarts(call?),
        "PostToolUse" => What::ToolDone(call?),
        "PermissionRequest" => What::Approval(call),
        "Stop" => What::TurnEnded(filled(input.last_assistant_message)),
        // The user stopped the turn: whatever it asked is over.
        "Interrupt" => What::TurnEnded(None),
        _ => return None,
    };
    let description = input
        .tool_input
        .get("description")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(Hook {
        event: Event {
            session,
            folder: filled(input.cwd),
            transcript: filled(input.transcript_path),
            what,
        },
        model: filled(input.model),
        turn: filled(input.turn_id),
        command: command_of(&input.tool_input),
        description: filled(description),
        reason: filled(input.reason),
        name,
        input: input.tool_input,
    })
}

/// The hook call as the engine takes it: a permission request can be
/// answered.
pub fn call(input: &str) -> Option<HookCall> {
    let hook = read(input)?;
    let asks = match &hook.event.what {
        What::Approval(Some(call)) => Some(Asks {
            approval: true,
            tool: call.tool.clone(),
            id: call.id.clone(),
            input: serde_json::from_value(hook.input).ok(),
        }),
        _ => None,
    };
    Some(HookCall {
        event: hook.event,
        name: hook.name,
        asks,
        model: hook.model,
    })
}

/// What the user allows with this call.
pub fn wants(tool: &str, input: &Value) -> Wants {
    Wants {
        text: command_of(input).unwrap_or_else(|| match input {
            Value::Null => tool.to_string(),
            input => cap(&input.to_string(), WAIT_CAP),
        }),
        shell: tool != PATCH_TOOL && input.get("command").is_some(),
    }
}

/// What the hook of a `PermissionRequest` writes to its output to answer
/// it. `denied` is what the agent reads when the user denied it.
pub fn permission_answer(allow: bool, denied: &str) -> String {
    let decision = match allow {
        true => json!({ "behavior": "allow" }),
        false => json!({ "behavior": "deny", "message": denied }),
    };
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PermissionRequest",
            "decision": decision,
        }
    })
    .to_string()
}

#[cfg(test)]
mod tests;
