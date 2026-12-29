//! The agent door: how `wincraft <noun> <verb>` talks to the running
//! WinCraft. The command line sends one `WM_COPYDATA` (`AGENT_CODE`) with a
//! JSON request to the host window; the host takes it, runs it on its own
//! thread through the same code the Settings window uses, and sends the JSON
//! reply back in a `WM_COPYDATA` (`REPLY_CODE`) to the caller's hidden
//! window. No thread and no network port (Principle 5).
//!
//! This file holds the shapes both sides share; `client` is the command
//! line's side, and `core::host::agent` the running WinCraft's.

pub mod client;

use crate::core::app::app;
use crate::core::renamed;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The `dwData` of a request. Kept apart from the Claude hook's codes.
pub const AGENT_CODE: usize = 0x5743_0A60;
/// The `dwData` of the reply the host sends back.
pub const REPLY_CODE: usize = 0x5743_0A61;
/// What the host answers a request's `WM_COPYDATA` with: it took the request
/// and will send the reply. An older WinCraft answers 0.
pub const TAKEN: isize = 0x0A60;
/// A request or reply larger than this is refused: no real one comes near.
pub const MAX_BYTES: usize = 1024 * 1024;

/// What the refusal of a risky action says until the owner queue exists.
pub const HIGH_RISK: &str = "refused: high risk, waits for the owner queue (stage A4)";
/// What every request gets while the user has switched the door off.
pub const SWITCHED_OFF: &str = "refused: switched off by the user";

/// One thing an agent asks the running WinCraft to read or do.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Request {
    /// "cmd.list", "cmd.run", "setting.get", "setting.set", "setting.list",
    /// "hotkey.get", "hotkey.set", "plugin.list", "plugin.on", "plugin.off".
    pub action: String,
    /// A public name: "bitwarden.search", "wincraft.theme", a plugin id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub target: String,
    /// The new value of a setting, or the keys of a hotkey, as typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    #[serde(default)]
    pub dry_run: bool,
    /// Who asks: "agent:<session>" or "agent".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub actor: String,
    /// ShortcutManager's verdict on the keys of a `hotkey.set`, worked out
    /// in the caller's process, because reading who holds a key takes a
    /// while and must not hold up the host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
    /// The same for each default that a `hotkey.reset` or `setting.reset`
    /// gives back, by the keys.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub verdicts: BTreeMap<String, Verdict>,
    /// The name of the chat that is the target of a `pins.put`, as the
    /// caller's process read it: with Fleet running, WinCraft reads no chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_name: Option<String>,
    /// The Claude Code session that runs the command. An app from before
    /// this field reads past it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    /// "free", "app", "windows" or "wincraft", as ShortcutManager says it.
    pub status: String,
    /// Who holds the keys, when that is known.
    #[serde(default)]
    pub owner: String,
    /// ShortcutManager's whole line, for the hint.
    #[serde(default)]
    pub text: String,
}

/// What travels in the request's `WM_COPYDATA`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    /// The caller's hidden window, as a number: the reply goes there.
    pub reply_to: isize,
    pub request: Request,
}

pub fn encode(envelope: &Envelope) -> Vec<u8> {
    serde_json::to_vec(envelope).unwrap_or_default()
}

pub fn decode(bytes: &[u8]) -> Result<Envelope, String> {
    if bytes.len() > MAX_BYTES {
        return Err(format!("the request is {} bytes; too long", bytes.len()));
    }
    let mut envelope: Envelope = serde_json::from_slice(bytes)
        .map_err(|err| format!("the request is not valid JSON: {err}"))?;
    // A script may use the old name of the Fleet tool.
    let target = renamed::id(&envelope.request.target).into_owned();
    envelope.request.target = target;
    Ok(envelope)
}

/// One value a change sets, as the agent conventions write it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// "setting", "hotkey", "plugin", "command" or "app".
    pub entity: String,
    /// The public name: "bitwarden.clear_seconds", "bitwarden".
    pub id: String,
    pub field: String,
    pub from: Value,
    pub to: Value,
}

impl Change {
    pub fn new(entity: &str, id: &str, field: &str, from: Value, to: Value) -> Self {
        Self {
            entity: entity.to_string(),
            id: id.to_string(),
            field: field.to_string(),
            from,
            to,
        }
    }
}

/// What reading the changed values back found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verify {
    pub passed: bool,
    pub checks: u32,
}

/// The reply of a change: `changes` say what was (or, in a dry run, would
/// be) set; `verify` is None for a dry run, which reads nothing back.
pub fn changed(action: &str, dry_run: bool, changes: &[Change], verify: Option<Verify>) -> Value {
    let mut reply = ok(action, Value::Null);
    reply["dry_run"] = json!(dry_run);
    reply["changes"] = json!(changes);
    reply["verify"] = json!(verify);
    reply
}

/// The exit codes of the agent conventions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Done = 0,
    Failed = 1,
    Refused = 2,
}

/// A reply that worked: the standard shape, with `data` for a read.
pub fn ok(action: &str, data: Value) -> Value {
    json!({
        "ok": true,
        "action": action,
        "dry_run": false,
        "changes": [],
        "verify": null,
        "audit_id": null,
        "exception_id": null,
        "data": data,
    })
}

/// A reply for something that went wrong. Every error has a hint.
pub fn failed(action: &str, message: &str, hint: &str) -> Value {
    error(action, "failed", message, hint)
}

/// A reply for something a rule does not allow.
pub fn refused(action: &str, message: &str, hint: &str) -> Value {
    error(action, "refused", message, hint)
}

fn error(action: &str, code: &str, message: &str, hint: &str) -> Value {
    // Every hint is written with `wincraft` as the command to type.
    let hint = app().words(hint);
    json!({
        "ok": false,
        "action": action,
        "error": {"code": code, "message": message, "hint": hint},
        "exception_id": null,
    })
}

/// The process exit code a reply stands for.
pub fn exit_of(reply: &Value) -> Exit {
    if reply["ok"].as_bool() == Some(true) {
        return Exit::Done;
    }
    match reply["error"]["code"].as_str() {
        Some("refused") => Exit::Refused,
        _ => Exit::Failed,
    }
}

/// Who asks, for the audit line: the Claude Code session when one runs the
/// command, else just an agent.
pub fn actor_from(session: Option<String>) -> String {
    match session.filter(|id| !id.trim().is_empty()) {
        Some(id) => format!("agent:{}", id.trim()),
        None => "agent".to_string(),
    }
}

/// The session of Claude Code that runs this command, if one does.
pub fn own_session() -> Option<String> {
    session_id(&std::env::var("CLAUDE_CODE_SESSION_ID").ok()?)
}

/// A session id in the one form it has, a UUID; None for any other text,
/// which goes neither into the log nor on the screen.
pub fn session_id(text: &str) -> Option<String> {
    let text = text.trim();
    let right = text.len() == 36
        && text.char_indices().all(|(at, c)| match at {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        });
    right.then(|| text.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_goes_there_and_back_unchanged() {
        let envelope = Envelope {
            reply_to: 0x1234,
            request: Request {
                action: "setting.set".into(),
                target: "bitwarden.clear_seconds".into(),
                value: Some(json!("45")),
                dry_run: true,
                actor: "agent".into(),
                verdict: None,
                verdicts: Default::default(),
                chat_name: Some("Fix the tests".into()),
                session: None,
            },
        };
        let bytes = encode(&envelope);
        assert_eq!(decode(&bytes).unwrap(), envelope);
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("\"reply_to\":4660"), "{text}");
        assert!(!text.contains("verdict"), "empty fields stay out: {text}");
    }

    #[test]
    fn a_session_id_is_a_uuid_or_nothing() {
        let id = "0f3a5c1e-1b2d-4c3e-8f4a-5b6c7d8e9f00";
        assert_eq!(session_id(id).as_deref(), Some(id));
        assert_eq!(
            session_id(&format!(" {} ", id.to_uppercase())).as_deref(),
            Some(id)
        );
        for bad in [
            "",
            "abc",
            "0f3a5c1e1b2d4c3e8f4a5b6c7d8e9f00",
            "0f3a5c1e-1b2d-4c3e-8f4a-5b6c7d8e9f0z",
            "0f3a5c1e-1b2d-4c3e-8f4a-5b6c7d8e9f00\nUndo",
            "\u{447}\u{430}\u{442}5c1e-1b2d-4c3e-8f4a-5b6c7d8e9f",
        ] {
            assert_eq!(session_id(bad), None, "{bad}");
        }
    }

    /// The command line and the running app can be of two versions.
    #[test]
    fn a_request_without_a_session_and_one_with_a_new_field_both_work() {
        let old = decode(br#"{"reply_to":7,"request":{"action":"plugin.off"}}"#).unwrap();
        assert_eq!(old.request.session, None);
        let newer = br#"{"reply_to":7,"request":{"action":"plugin.off","of_tomorrow":1}}"#;
        assert_eq!(decode(newer).unwrap().request.action, "plugin.off");
    }

    #[test]
    fn a_short_request_fills_the_rest_with_defaults() {
        let envelope = decode(br#"{"reply_to":7,"request":{"action":"plugin.list"}}"#).unwrap();
        assert_eq!(envelope.request.action, "plugin.list");
        assert!(envelope.request.target.is_empty());
        assert!(!envelope.request.dry_run);
    }

    #[test]
    fn bad_or_huge_bytes_are_refused_with_a_reason() {
        assert!(decode(b"not json").unwrap_err().contains("not valid JSON"));
        assert!(decode(&vec![b' '; MAX_BYTES + 1])
            .unwrap_err()
            .contains("too long"));
    }

    #[test]
    fn each_reply_maps_to_its_exit_code() {
        assert_eq!(exit_of(&ok("plugin.list", json!([]))), Exit::Done);
        assert_eq!(exit_of(&failed("x", "m", "h")), Exit::Failed);
        assert_eq!(exit_of(&refused("x", HIGH_RISK, "h")), Exit::Refused);
        assert_eq!(exit_of(&json!({})), Exit::Failed);
        let error = failed("x", "m", "h");
        assert_eq!(error["error"]["hint"], "h");
    }

    #[test]
    fn the_actor_names_the_session_when_there_is_one() {
        assert_eq!(actor_from(Some("abc".into())), "agent:abc");
        assert_eq!(actor_from(Some("  ".into())), "agent");
        assert_eq!(actor_from(None), "agent");
    }
}
