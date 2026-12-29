//! The input of a Claude Code hook as an `Event`. The question card and the
//! permission prompt each bring more than one event: the desktop app also
//! asks permission to show a card, and that is still the question.

use std::path::Path;

use serde::Deserialize;

use super::turns::QUESTION_TOOL;
use crate::agent::event::{Call, Event, What};
use crate::agent::hook::{Asks, HookCall};
use crate::files::strip_bom;
use crate::json::Json;

mod answer;
pub(super) mod turn;

pub use answer::output;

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
    tool_input: Option<Json>,
    model: Option<Json>,
}

fn filled(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
}

/// None for text that is no hook input, a call with no session, and an
/// event that says nothing about where the chat stands (an idle reminder).
pub fn call(input: &str) -> Option<HookCall> {
    let input: Input = serde_json::from_str(strip_bom(input)).ok()?;
    let session = filled(input.session_id)?.trim().to_string();
    let name = input.hook_event_name?;
    let id = filled(input.tool_use_id);
    let call = filled(input.tool_name).map(|tool| Call {
        tool,
        id: id.clone(),
    });
    let card = call.as_ref().is_some_and(|call| call.tool == QUESTION_TOOL);
    let asks = asks(&name, call.as_ref(), card, input.tool_input);
    let what = match name.as_str() {
        "SessionStart" => What::Started,
        "SessionEnd" => What::Ended,
        "UserPromptSubmit" => What::Message,
        "PreToolUse" | "PermissionRequest" if card => What::Question(call?),
        "PreToolUse" => What::ToolStarts(call?),
        "PostToolUse" => What::ToolDone(call.unwrap_or(Call {
            tool: String::new(),
            id,
        })),
        "PermissionRequest" => What::Approval(call),
        "Notification" if input.notification_type.as_deref() == Some("permission_prompt") => {
            match call {
                Some(call) if card => What::Question(call),
                call => What::Approval(call),
            }
        }
        "Stop" => What::TurnEnded(filled(input.last_assistant_message)),
        _ => return None,
    };
    Some(HookCall {
        event: Event {
            session,
            folder: filled(input.cwd),
            transcript: filled(input.transcript_path),
            what,
        },
        name,
        asks,
        model: filled(
            input
                .model
                .as_ref()
                .and_then(Json::as_str)
                .map(str::to_string),
        ),
    })
}

/// What this call can answer: a question card with a question in it, when
/// Claude is about to show it, or a permission request. The desktop app
/// also asks permission to show a question card; that one is the question,
/// not a permission to answer.
fn asks(name: &str, call: Option<&Call>, card: bool, input: Option<Json>) -> Option<Asks> {
    let approval = match name {
        "PreToolUse" if card => {
            let questions = input.as_ref().and_then(|input| input.get("questions"));
            let some = matches!(questions, Some(Json::Array(list)) if !list.is_empty());
            some.then_some(false)?
        }
        "PermissionRequest" if !card => true,
        _ => return None,
    };
    let call = call?;
    Some(Asks {
        approval,
        tool: call.tool.clone(),
        id: call.id.clone(),
        input,
    })
}

/// Whether the turn that just ended asks the user something. The app's
/// next-step box is only in the transcript, so that is read too.
pub fn turn_asks(event: &Event) -> bool {
    let What::TurnEnded(said) = &event.what else {
        return false;
    };
    let (text, ask) = event
        .transcript
        .as_deref()
        .map(|path| turn::last_turn(Path::new(path)))
        .unwrap_or_default();
    turn::reply_asks(said.as_deref().unwrap_or(&text), &ask)
}

#[cfg(test)]
mod hold_tests;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod way_out_tests;

#[cfg(test)]
mod tests;
