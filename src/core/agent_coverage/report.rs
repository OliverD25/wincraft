//! `wincraft coverage [--missing]`: the table as this app's words. It only
//! reads what is in the exe, so no running WinCraft is needed.

use serde_json::{json, Value};

use super::{rows_of, Door, Row, MCP};
use crate::core::agent_door;
use crate::core::app::{app, App};

pub fn run(missing: bool) -> Value {
    agent_door::ok("coverage", data(app(), missing))
}

pub(super) fn data(app: &App, missing: bool) -> Value {
    let rows: Vec<(&str, &Row)> = rows_of(app).collect();
    let count = |wanted: &str| {
        rows.iter()
            .filter(|(_, row)| word(row.door) == wanted)
            .count()
    };
    json!({
        "counts": {
            "actions": rows.len(),
            "command": count("command"),
            "closed": count("closed"),
            "missing": count("missing"),
        },
        "mcp": MCP,
        "note": app.words("An action of kind \"every\" stands for all commands or all settings of the app."),
        "actions": rows
            .iter()
            .filter(|(_, row)| !missing || row.door == Door::Gap)
            .map(|(area, row)| line(app, area, row))
            .collect::<Vec<_>>(),
    })
}

/// How the row stands, in one word.
pub(super) fn word(door: Door) -> &'static str {
    match door {
        Door::Verb(_) | Door::Registry(_) => "command",
        Door::Closed(_) => "closed",
        Door::Gap => "missing",
    }
}

fn line(app: &App, area: &str, row: &Row) -> Value {
    let mut line = json!({
        "name": row.name,
        "area": area,
        "what": app.list_words(row.what),
        "where": app.list_words(row.place),
        "state": word(row.door),
    });
    match row.door {
        Door::Verb(verb) => line["command"] = json!(command(app, verb)),
        Door::Registry(verb) => {
            line["command"] = json!(command(app, verb));
            line["kind"] = json!("every");
        }
        Door::Closed(why) => line["why"] = json!(why),
        Door::Gap => {}
    }
    line
}

fn command(app: &App, verb: &str) -> String {
    format!("{} {}", app.id, verb.replace('.', " "))
}

/// The same for a person: the counts, then one line for each action.
pub fn text(data: &Value) -> Option<String> {
    let counts = data["counts"].as_object()?;
    let actions = data["actions"].as_array()?;
    let of = |key: &str| counts.get(key).and_then(Value::as_u64).unwrap_or_default();
    let mut text = format!(
        "{} actions: {} with a command, {} closed on purpose, {} missing. MCP: {}.\n{}\n",
        of("actions"),
        of("command"),
        of("closed"),
        of("missing"),
        data["mcp"].as_str().unwrap_or_default(),
        data["note"].as_str().unwrap_or_default(),
    );
    let mut area = "";
    for action in actions {
        let word = |key: &str| action[key].as_str().unwrap_or_default();
        if area != word("area") {
            area = word("area");
            text.push_str(&format!("{area}\n"));
        }
        let door = match word("state") {
            "command" => word("command").to_string(),
            "closed" => format!("closed: {}", word("why")),
            _ => format!("missing; now at: {}", word("where")),
        };
        text.push_str(&format!("  {}  {}  [{door}]\n", word("name"), word("what")));
    }
    Some(text)
}
