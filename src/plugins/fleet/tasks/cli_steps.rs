//! `wincraft tasks steps <project> <number>`: one task as Fleet's Tasks
//! page shows it: its steps with how each stands, the options of a
//! decision, the step the user is on and the report. It only reads.
//!
//! `wincraft tasks tick <project> <number> <step>`: what a click on a step
//! does. It changes the box in the task file and Fleet's memory, in the
//! terminal's own process, so WinCraft need not be running; a running one
//! reads both again by itself. It asks the switch "Let agents change
//! WinCraft" and writes the audit line, as the agent door does.

use std::path::Path;

use serde_json::{json, Value};

use crate::core::agent_audit::{self, Entry};
use crate::core::agent_door::{self, Change, Verify, SWITCHED_OFF};
use crate::core::app::app;
use crate::core::config::{self, Config};
use crate::core::{clock, renamed};

use super::cli::{find, read_all, unknown};
use super::parse::Task;
use super::progress::{self, Stand, Walk};
use super::read::Project;
use super::steps::{self, Block, Body, Piece, Step};
use super::tick::{self, Ticked};
use super::walks::Say;

pub const STEPS: &str = "tasks.steps";
pub const TICK: &str = "tasks.tick";
pub(super) const LIST_HINT: &str = "wincraft tasks list --project <name> shows its tasks";

/// What was typed after `wincraft tasks steps|tick`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub project: String,
    pub number: u32,
    /// `tick`: the step and what is said about it.
    pub tick: Option<(String, Say)>,
    pub dry_run: bool,
}

/// The words after `wincraft tasks`. Err is the usage error: what is wrong
/// and what to type.
pub fn words(words: &[String], say: Option<Say>, dry_run: bool) -> Result<Ask, (String, String)> {
    let ticks = words.first().map(String::as_str) == Some("tick");
    let example = if ticks {
        "for example: wincraft tasks tick wincraft 107 9"
    } else {
        "for example: wincraft tasks steps wincraft 107"
    };
    let word = |at: usize, what: &str| {
        let word = words.get(at).cloned();
        word.ok_or_else(|| (format!("{what} is missing"), example.to_string()))
    };
    let project = word(1, "the project")?;
    let number = word(2, "the task's number")?;
    let number = number
        .parse()
        .map_err(|_| (format!("\"{number}\" is not a task number"), example.into()))?;
    let tick = if ticks {
        word(3, "the step")?;
        Some((words[3..].join(" "), say.unwrap_or(Say::Done)))
    } else {
        None
    };
    Ok(Ask {
        project,
        number,
        tick,
        dry_run,
    })
}

pub fn run(ask: &Ask, actor: &str) -> Value {
    let action = if ask.tick.is_some() { TICK } else { STEPS };
    let switched_on = Config::load_in(&config::data_dir()).agent_door;
    if ask.tick.is_some() && !switched_on {
        return agent_door::refused(
            action,
            SWITCHED_OFF,
            "the user switched the agent door off; only they can turn it on again",
        );
    }
    let (projects, ..) = read_all();
    let Some(project) = find(&projects, &ask.project) else {
        return unknown(&projects, &ask.project, action);
    };
    let Some(task) = project.tasks.iter().find(|task| task.number == ask.number) else {
        let message = format!("{} has no open task {}", project.name, ask.number);
        return agent_door::failed(action, &message, LIST_HINT);
    };
    let store = renamed::file("tasks");
    match &ask.tick {
        None => {
            let memory = progress::load(&store);
            let walk = memory.walk(&project.path, task.number);
            agent_door::ok(action, answer(project, task, walk))
        }
        Some((step, say)) => {
            let now = clock::now_ms();
            let said = (step.as_str(), say.clone());
            let mut reply = change(&store, project, task, said, ask.dry_run, now);
            if reply["ok"] == json!(true) && !ask.dry_run {
                audit(&mut reply, TICK, inputs(ask, step, say), actor, now);
            }
            reply
        }
    }
}

/// Does what the user's click would do, and reads it back.
pub(super) fn change(
    store: &Path,
    project: &Project,
    task: &Task,
    (wanted, say): (&str, Say),
    dry_run: bool,
    now: u64,
) -> Value {
    let body = steps::read(&task.raw, task.line);
    let (name, step) = match step_of(&body, wanted) {
        Ok(found) => found,
        Err((message, hint)) => return agent_door::failed(TICK, &message, &hint),
    };
    let memory = progress::load(store);
    let was = memory.walk(&project.path, task.number).cloned();
    let mut walk = was.clone().unwrap_or_default();
    let set = walk.say(&body, &step.key, say, now);
    let set = set.filter(|on| step.ticked.is_some_and(|ticked| ticked != *on));
    let from = progress::stand(step, was.as_ref());
    // The box is not changed yet in `body`.
    let mut after = step.clone();
    after.ticked = set.or(step.ticked);
    let to = progress::stand(&after, Some(&walk));
    let mut changes = Vec::new();
    if word(&from) != word(&to) || note(&from) != note(&to) {
        changes.push(Change::new(
            "task step",
            &format!("{} {}", project.name, task.number),
            &name,
            told(&from),
            told(&to),
        ));
    }
    if let Some(on) = set {
        let file = project.file.display().to_string();
        let field = format!("the box of {name}");
        let mark = |on: bool| json!(if on { "[x]" } else { "[ ]" });
        changes.push(Change::new("task file", &file, &field, mark(!on), mark(on)));
    }
    if dry_run || changes.is_empty() {
        return agent_door::changed(TICK, dry_run, &changes, None);
    }
    let written = set.map(|on| tick::set(&project.file, task.number, step, on));
    progress::put(store, &project.path, task.number, walk);
    let is_set = matches!(written, None | Some(Ticked::Written | Ticked::Same));
    if !is_set {
        changes.pop();
    }
    let memory = progress::load(store);
    let kept = progress::stand(&after, memory.walk(&project.path, task.number));
    let verify = Verify {
        passed: is_set && kept == to,
        checks: 1 + u32::from(written.is_some()),
    };
    let mut reply = agent_door::changed(TICK, false, &changes, Some(verify));
    reply["box"] = json!(app().list_words(match written {
        Some(Ticked::Written) => "written",
        Some(Ticked::Same) => "it was so already",
        Some(Ticked::Moved) =>
            "not changed: the step's line is not there any more; Fleet remembers it",
        Some(Ticked::Failed) => "not changed: the file could not be written; Fleet remembers it",
        Some(Ticked::NoBox) | None if step.ticked.is_none() => "none: only Fleet remembers it",
        Some(Ticked::NoBox) | None => "not touched",
    }));
    reply
}

fn inputs(ask: &Ask, step: &str, say: &Say) -> Value {
    let (said, note) = match say {
        Say::Done => ("done", None),
        Say::Open => ("open", None),
        Say::Wrong(note) => ("wrong", Some(note)),
    };
    json!({
        "project": ask.project,
        "number": ask.number,
        "step": step,
        "say": said,
        "note": note,
    })
}

/// Writes the audit line of a change that was made in this process.
pub(super) fn audit(reply: &mut Value, action: &str, inputs: Value, actor: &str, now: u64) {
    let changes: Vec<Change> = serde_json::from_value(reply["changes"].clone()).unwrap_or_default();
    if changes.is_empty() {
        return;
    }
    let id = agent_audit::id_at(now);
    let line = agent_audit::line(&Entry {
        id: &id,
        time: &clock::local_iso(std::time::SystemTime::now()),
        actor,
        door: "cli",
        action,
        inputs,
        changes: &changes,
        verify: serde_json::from_value(reply["verify"].clone()).ok(),
        session: agent_door::own_session().as_deref(),
    });
    match agent_audit::append(&config::data_dir(), &line) {
        Ok(()) => reply["audit_id"] = json!(id),
        Err(reason) => log::warn!("agent door: {reason}"),
    }
}

/// The step an agent means: its number, its name as `tasks steps` gives it
/// ("Part B step 1"), or how its words begin.
pub(super) fn step_of<'a>(
    body: &'a Body,
    wanted: &str,
) -> Result<(String, &'a Step), (String, String)> {
    let named: Vec<(String, &Step)> = progress::in_parts(body)
        .into_iter()
        .map(|(part, step)| (progress::step_name(&part, step), step))
        .collect();
    let simple = |text: &str| -> String {
        let words = text.to_lowercase().replace(['.', ':', ',', '"'], " ");
        let words = words.split_whitespace();
        let words = words.filter(|word| !matches!(*word, "step" | "steps"));
        words.collect::<Vec<_>>().join(" ")
    };
    let wanted_simple = simple(wanted);
    let begins = wanted.trim().to_lowercase();
    let fits = |way: usize, name: &str, step: &Step| match way {
        0 => !step.label.is_empty() && step.label == wanted_simple,
        1 => simple(name) == wanted_simple,
        _ => step.key.to_lowercase().starts_with(&begins),
    };
    let names = |found: &[(String, &Step)]| {
        let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
        names.join("; ")
    };
    for way in 0..3 {
        let found: Vec<(String, &Step)> = named
            .iter()
            .filter(|(name, step)| !wanted_simple.is_empty() && fits(way, name, step))
            .cloned()
            .collect();
        match &found[..] {
            [] => {}
            [only] => return Ok(only.clone()),
            _ => {
                let message = format!("more than one step is \"{wanted}\"");
                return Err((message, format!("say which: {}", names(&found))));
            }
        }
    }
    Err((
        format!("no step \"{wanted}\" in this task"),
        match named.is_empty() {
            true => "the task has no steps; wincraft tasks steps shows it".to_string(),
            false => format!("its steps: {}", names(&named)),
        },
    ))
}

fn word(stand: &Stand) -> &'static str {
    match stand {
        Stand::Open => "open",
        Stand::Yours(_) => "done",
        Stand::Agent => "ticked in the file",
        Stand::Wrong(..) => "looks wrong",
    }
}

fn note(stand: &Stand) -> Option<&str> {
    match stand {
        Stand::Wrong(_, note) if !note.is_empty() => Some(note),
        _ => None,
    }
}

fn told(stand: &Stand) -> Value {
    match note(stand) {
        Some(note) => json!(format!("{}: {note}", word(stand))),
        None => json!(word(stand)),
    }
}

/// The task as JSON.
pub(super) fn answer(project: &Project, task: &Task, walk: Option<&Walk>) -> Value {
    let body = steps::read(&task.raw, task.line);
    let counts = progress::counts(&body, walk);
    let choice = walk.and_then(|walk| walk.choice.as_deref());
    let mut parts = progress::in_parts(&body).into_iter();
    let blocks: Vec<Value> = body
        .blocks
        .iter()
        .map(|block| match block {
            Block::Heading(words) => json!({"type": "heading", "text": words}),
            Block::Text(pieces) => json!({"type": "text", "text": marked(pieces)}),
            Block::Choice(option) => json!({
                "type": "option",
                "name": option.name,
                "recommended": option.recommended,
                "picked": choice == Some(option.name.as_str()),
                "text": marked(&option.words),
            }),
            Block::Step(step) => {
                let part = parts.next().map(|(part, _)| part).unwrap_or_default();
                step_json(&part, step, walk)
            }
        })
        .collect();
    let current = progress::current(&body, walk).map(|step| step.key.as_str());
    let current = blocks
        .iter()
        .find(|block| current.is_some() && block["key"].as_str() == current);
    json!({
        "project": project.name,
        "file": project.file.display().to_string(),
        "checked": project.checked,
        "number": task.number,
        "title": task.title,
        "state": task.state,
        "ready": task.ready,
        "you_do": body.you_do,
        "done": counts.done,
        "wrong": counts.wrong,
        "total": counts.total,
        "current": current.map(|step| &step["name"]),
        "choice": choice,
        "reported": walk.and_then(|walk| walk.reported),
        "report": progress::report(task.number, &body, walk),
        "blocks": blocks,
        "done_when": marked(&body.done_when),
        "why": body.why.iter().map(|pieces| marked(pieces)).collect::<Vec<_>>(),
    })
}

fn step_json(part: &str, step: &Step, walk: Option<&Walk>) -> Value {
    let stand = progress::stand(step, walk);
    let at = match &stand {
        Stand::Yours(at) | Stand::Wrong(at, _) => Some(*at),
        _ => None,
    };
    json!({
        "type": "step",
        "name": progress::step_name(part, step),
        "label": step.label,
        "stand": word(&stand),
        "note": note(&stand),
        "at": at,
        "box": step.ticked,
        "line": step.line,
        "text": marked(&step.words),
        "you_see": marked(&step.see),
        "proof": step.proof,
        "copy": steps::copies(step),
        "key": step.key,
    })
}

/// The pieces as markdown again, so an agent sees codes and addresses.
fn marked(pieces: &[Piece]) -> String {
    let mut text = String::new();
    for piece in pieces {
        match piece {
            Piece::Text(words) => text.push_str(words),
            Piece::Bold(words) => text.push_str(&format!("**{words}**")),
            Piece::Code(words) | Piece::File(words) => text.push_str(&format!("`{words}`")),
            Piece::Fence(words) => text.push_str(&format!("\n```\n{words}\n```\n")),
            Piece::Link { words, url } if words == url => text.push_str(url),
            Piece::Link { words, url } => text.push_str(&format!("[{words}]({url})")),
        }
    }
    text.trim().to_string()
}

/// `tasks steps` as a few lines for a person in a terminal.
pub fn plain(data: &Value) -> String {
    let words = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let mut text = format!(
        "{}. {}\n{} of {} done, {} wrong\n",
        data["number"],
        words(&data["title"]),
        data["done"],
        data["total"],
        data["wrong"]
    );
    for block in data["blocks"].as_array().into_iter().flatten() {
        let line = match block["type"].as_str() {
            Some("heading") => format!("\n{}", words(&block["text"])),
            Some("option") => format!("  - {}: {}", words(&block["name"]), words(&block["text"])),
            Some("step") => {
                let here = if block["name"] == data["current"] {
                    ">"
                } else {
                    " "
                };
                format!(
                    "{here} {}: {}\n      {}",
                    words(&block["name"]),
                    words(&block["stand"]),
                    words(&block["text"])
                )
            }
            _ => words(&block["text"]),
        };
        text.push_str(&line);
        text.push('\n');
    }
    text.push_str(&format!("\nReport: {}\n", words(&data["report"])));
    text
}

#[cfg(test)]
mod tests;
