//! Made-up transcript lines for the tests, in the shapes seen in real ones.

use serde_json::{json, Value};

use crate::time::{iso_with_offset, Slot};

pub const MIN: u64 = 60_000;
pub const HOUR: u64 = 60 * MIN;
pub const DAY: u64 = 24 * HOUR;
/// Midnight at the start of day 20,000, in UTC.
pub const MIDNIGHT: u64 = 20_000 * DAY;

pub fn utc(at_ms: u64) -> Slot {
    ((at_ms / DAY) as i32, ((at_ms / HOUR) % 24) as u8)
}

fn stamp(at: u64) -> String {
    iso_with_offset((at / 1000) as i64, 0)
}

/// A record as Claude Code writes it: the type of a user record stands
/// before the message, the type of a reply after it.
fn record(at: u64, before: &str, message: &Value, after: &str) -> String {
    format!(
        "{{\"parentUuid\":\"p\",\"isSidechain\":false,{before}\"message\":{message},{after}\"uuid\":\"u\",\"timestamp\":\"{}\"}}\n",
        stamp(at)
    )
}

pub fn user(at: u64, content: Value, more: &str) -> String {
    let message = json!({"role": "user", "content": content});
    record(at, "\"type\":\"user\",", &message, more)
}

pub fn typed(at: u64, text: &str) -> String {
    user(at, json!(text), "\"origin\":{\"kind\":\"human\"},")
}

/// A note of the app that starts a turn.
pub fn note(at: u64) -> String {
    user(
        at,
        json!("<task-notification> done"),
        "\"origin\":{\"kind\":\"task-notification\"},",
    )
}

pub fn stopped(at: u64) -> String {
    let text = "[Request interrupted by user]";
    user(at, json!([{"type": "text", "text": text}]), "")
}

pub fn result(at: u64, id: &str) -> String {
    let block = json!({"tool_use_id": id, "type": "tool_result", "content": "ok"});
    user(at, json!([block]), "")
}

fn reply(at: u64, id: &str, block: &str, stop: &str) -> String {
    // The real order of the keys, which serde_json would sort.
    let message = format!(
        "{{\"model\":\"claude-opus-5-6\",\"id\":\"msg_{id}\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{block}],\"stop_reason\":\"{stop}\",\"usage\":{{\"input_tokens\":100,\"output_tokens\":10}}}}"
    );
    format!(
        "{{\"parentUuid\":\"p\",\"isSidechain\":false,\"message\":{message},\"type\":\"assistant\",\"uuid\":\"u\",\"timestamp\":\"{}\"}}\n",
        stamp(at)
    )
}

/// The text that ends a turn.
pub fn said(at: u64) -> String {
    let block = "{\"type\":\"text\",\"text\":\"Done.\"}";
    reply(at, &format!("t{at}"), block, "end_turn")
}

/// A tool call; its id is made from its time.
pub fn called(at: u64, tool: &str, input: Value) -> String {
    let block = format!(
        "{{\"type\":\"tool_use\",\"id\":\"{}\",\"name\":\"{tool}\",\"input\":{input}}}",
        call_id(at)
    );
    reply(at, &format!("c{at}"), &block, "tool_use")
}

pub fn call_id(at: u64) -> String {
    format!("toolu_{at}")
}

pub fn plan(at: u64, input: Value) -> String {
    called(at, "mcp__ccd_turn__update_plan", input)
}

/// A new list: "x" is a done step, "n" the one now, "-" a next one.
pub fn list(at: u64, states: &str) -> String {
    let items: Vec<Value> = states
        .chars()
        .enumerate()
        .map(|(at, state)| {
            let status = match state {
                'x' => "completed",
                'n' => "in_progress",
                _ => "pending",
            };
            json!({"content": format!("Step {}", at + 1), "status": status})
        })
        .collect();
    plan(at, json!({"items": items, "scope": "first_task"}))
}

/// The states of a plan's steps, in the letters of `list`.
pub fn states(steps: Option<Vec<crate::agent::session::Step>>) -> String {
    use crate::agent::session::StepState;
    steps
        .unwrap_or_default()
        .iter()
        .map(|step| match step.state {
            StepState::Done => 'x',
            StepState::Now => 'n',
            StepState::Next => '-',
        })
        .collect()
}
