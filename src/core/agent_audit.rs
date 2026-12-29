//! The agent door's audit log: one JSON line per change an agent made
//! (never for a read or a dry run), in `agent-audit.jsonl` next to
//! config.json. It never holds a secret: a value whose name sounds like one
//! is written as hidden.

use std::io::Write;
use std::path::Path;

use serde_json::{json, Value};

use crate::core::agent_door::{Change, Request, Verify};

pub const FILE: &str = "agent-audit.jsonl";
const HIDDEN: &str = "<hidden>";
/// Words in a setting's name that mean its value is kept out of the log.
const SECRET_WORDS: [&str; 6] = [
    "password", "secret", "token", "session", "apikey", "api_key",
];

/// The id a reply names the line by: "a_" and the moment in milliseconds.
pub fn id_at(now_ms: u64) -> String {
    format!("a_{now_ms}")
}

pub fn is_secret_name(name: &str) -> bool {
    let name = name.to_lowercase();
    SECRET_WORDS.iter().any(|word| name.contains(word))
}

fn hide_if_secret(name: &str, value: &Value) -> Value {
    if is_secret_name(name) {
        json!(HIDDEN)
    } else {
        value.clone()
    }
}

/// What the agent asked for, with any secret value hidden. ShortcutManager's
/// verdict is left out: it is the caller's reading, not an input.
pub fn inputs(request: &Request) -> Value {
    json!({
        "target": request.target,
        "value": request.value.as_ref().map(|value| hide_if_secret(&request.target, value)),
    })
}

/// What one line says.
pub struct Entry<'a> {
    pub id: &'a str,
    /// Local time with its offset (`clock::local_iso`).
    pub time: &'a str,
    /// "agent:<session>", "agent", or "user" for the notice's Undo.
    pub actor: &'a str,
    /// "cli", or "ui" for the notice's Undo.
    pub door: &'a str,
    pub action: &'a str,
    pub inputs: Value,
    pub changes: &'a [Change],
    pub verify: Option<Verify>,
    /// The session id of the chat that ran the command, when it said so.
    pub session: Option<&'a str>,
}

/// One line of the log, as JSON.
pub fn line(entry: &Entry) -> Value {
    let changes: Vec<Value> = entry
        .changes
        .iter()
        .map(|change| {
            json!({
                "entity": change.entity,
                "id": change.id,
                "field": change.field,
                "from": hide_if_secret(&change.id, &change.from),
                "to": hide_if_secret(&change.id, &change.to),
            })
        })
        .collect();
    let mut line = json!({
        "id": entry.id,
        "time": entry.time,
        "actor": entry.actor,
        "door": entry.door,
        "action": entry.action,
        "inputs": entry.inputs,
        "changes": changes,
        "verify": entry.verify,
    });
    if let Some(session) = entry.session {
        line["session"] = json!(session);
    }
    line
}

/// Appends the line to the log in `data`.
pub fn append(data: &Path, line: &Value) -> Result<(), String> {
    let path = data.join(FILE);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|err| format!("could not open {}: {err}", path.display()))?;
    writeln!(file, "{line}").map_err(|err| format!("could not write {}: {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(target: &str, value: &str) -> Request {
        Request {
            action: "setting.set".into(),
            target: target.into(),
            value: Some(json!(value)),
            dry_run: false,
            actor: "agent:s1".into(),
            verdict: None,
            verdicts: Default::default(),
            chat_name: None,
            session: None,
        }
    }

    #[test]
    fn a_line_has_every_field_of_the_convention() {
        let changes = [Change::new(
            "setting",
            "bitwarden.clear_seconds",
            "value",
            json!(30.0),
            json!(45.0),
        )];
        let verify = Verify {
            passed: true,
            checks: 1,
        };
        let line = line(&Entry {
            id: "a_1",
            time: "2026-12-16T10:00:00+02:00",
            actor: "agent:s1",
            door: "cli",
            action: "setting.set",
            inputs: inputs(&request("bitwarden.clear_seconds", "45")),
            changes: &changes,
            verify: Some(verify),
            session: Some("0f3a5c1e-1b2d-4c3e-8f4a-5b6c7d8e9f00"),
        });
        assert_eq!(line["session"], "0f3a5c1e-1b2d-4c3e-8f4a-5b6c7d8e9f00");
        for key in [
            "id", "time", "actor", "door", "action", "inputs", "changes", "verify",
        ] {
            assert!(!line[key].is_null(), "{key}");
        }
        assert_eq!(line["inputs"]["value"], "45");
        assert_eq!(line["changes"][0]["to"], 45.0);
        assert_eq!(line["verify"]["checks"], 1);
        assert!(!line.to_string().contains('\n'), "one line");
    }

    #[test]
    fn a_secret_never_reaches_the_log() {
        let changes = [Change::new(
            "setting",
            "vault.master_password",
            "value",
            json!("old-secret"),
            json!("new-secret"),
        )];
        let line = line(&Entry {
            id: "a_2",
            time: "t",
            actor: "agent",
            door: "cli",
            action: "setting.set",
            inputs: inputs(&request("vault.master_password", "new-secret")),
            changes: &changes,
            verify: None,
            session: None,
        });
        assert!(line.get("session").is_none(), "no empty field");
        let text = line.to_string();
        assert!(!text.contains("secret\""), "{text}");
        assert!(
            !text.contains("new-secret") && !text.contains("old-secret"),
            "{text}"
        );
        assert!(is_secret_name("x.API_KEY") && is_secret_name("bitwarden.session"));
        assert!(!is_secret_name("bitwarden.clear_seconds"));
    }

    #[test]
    fn lines_are_appended_to_the_file() {
        let dir = std::env::temp_dir().join(format!("wincraft-audit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let _ = std::fs::remove_file(dir.join(FILE));
        append(&dir, &json!({"id": "a_1"})).unwrap();
        append(&dir, &json!({"id": "a_2"})).unwrap();
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        assert_eq!(text, "{\"id\":\"a_1\"}\n{\"id\":\"a_2\"}\n");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(id_at(42), "a_42");
    }
}
