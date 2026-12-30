//! `wincraft tasks apps <project> <number> <step>`: the files a step names,
//! each with the apps its right-click menu in Fleet offers. It only reads.
//!
//! `wincraft tasks open <project> <number> <step> --with <app>`: opens a
//! file of a step with one of these apps, as a click in that menu does. The
//! app is one of the listed names, never a path, and it is not remembered:
//! that list is the user's. It runs in the terminal's own process, asks the
//! switch "Let agents change WinCraft" and writes the audit line.

use std::path::PathBuf;

use serde_json::{json, Value};

use crate::core::agent_door::{self, Change, Verify, SWITCHED_OFF};
use crate::core::clock;
use crate::core::config::{self, Config};

use super::super::open_with::{apps, store, App, Kind};
use super::cli::{find, read_all, unknown};
use super::cli_steps::{audit, step_of, LIST_HINT};
use super::parse::Task;
use super::read::Project;
use super::steps::{self, Piece, Step};
use super::{files, open};

pub const APPS: &str = "tasks.apps";
pub const OPEN: &str = "tasks.open";

/// What was typed after `wincraft tasks apps|open`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub project: String,
    pub number: u32,
    pub step: String,
    /// One file of the step, by its name there.
    pub file: Option<String>,
    /// `open`: the app.
    pub with: Option<String>,
    pub dry_run: bool,
}

/// The words after `wincraft tasks`. Err is the usage error: what is wrong
/// and what to type.
pub fn words(
    words: &[String],
    (file, with): (Option<String>, Option<String>),
    dry_run: bool,
) -> Result<Ask, (String, String)> {
    let opens = words.first().map(String::as_str) == Some("open");
    let example = if opens {
        "for example: wincraft tasks open wincraft 107 2 --with \"Notepad\""
    } else {
        "for example: wincraft tasks apps wincraft 107 2"
    };
    let missing = |what: &str| (format!("{what} is missing"), example.to_string());
    let word = |at: usize, what: &str| words.get(at).cloned().ok_or_else(|| missing(what));
    let project = word(1, "the project")?;
    let number = word(2, "the task's number")?;
    let number = number
        .parse()
        .map_err(|_| (format!("\"{number}\" is not a task number"), example.into()))?;
    word(3, "the step")?;
    if opens && with.is_none() {
        return Err(missing("--with and the app"));
    }
    Ok(Ask {
        project,
        number,
        step: words[3..].join(" "),
        file,
        with: with.filter(|_| opens),
        dry_run,
    })
}

/// A file that a step names, where it is, and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Named {
    pub name: String,
    pub path: PathBuf,
    pub kind: Kind,
}

pub fn run(ask: &Ask, actor: &str) -> Value {
    let action = if ask.with.is_some() { OPEN } else { APPS };
    let switched_on = Config::load_in(&config::data_dir()).agent_door;
    if ask.with.is_some() && !switched_on {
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
    let of_kind = |kind: &Kind| match kind {
        Kind::File(ending) => apps::names(ending, &store::chosen(&store::path(), ending)),
        Kind::Folder | Kind::Runs => Vec::new(),
    };
    let start = |app: &App, file: &Named| match &file.kind {
        Kind::File(ending) => apps::start(app, ending, &file.path),
        Kind::Folder | Kind::Runs => Err("no app opens it from here".to_string()),
    };
    let mut reply = answer(ask, project, task, &of_kind, &start);
    if ask.with.is_some() && reply["ok"] == json!(true) && !ask.dry_run {
        let inputs = json!({
            "project": ask.project,
            "number": ask.number,
            "step": ask.step,
            "file": ask.file,
            "with": ask.with,
        });
        audit(&mut reply, action, inputs, actor, clock::now_ms());
    }
    reply
}

/// The reply; `apps_of` asks Windows for the apps and `start` opens a file.
pub(super) fn answer(
    ask: &Ask,
    project: &Project,
    task: &Task,
    apps_of: &dyn Fn(&Kind) -> Vec<App>,
    start: &dyn Fn(&App, &Named) -> Result<(), String>,
) -> Value {
    let action = if ask.with.is_some() { OPEN } else { APPS };
    let mut body = steps::read(&task.raw, task.line);
    body.mark_files(&project.files);
    let (step_name, step) = match step_of(&body, &ask.step) {
        Ok(found) => found,
        Err((message, hint)) => return agent_door::failed(action, &message, &hint),
    };
    let all = named(step, project);
    let names: Vec<&str> = all.iter().map(|one| one.name.as_str()).collect();
    let hint = if names.is_empty() {
        "wincraft tasks steps shows the text of each step".to_string()
    } else {
        format!("its files: {}", names.join("; "))
    };
    let wanted = ask.file.as_deref();
    let is_wanted = |one: &&Named| wanted.is_none_or(|name| one.name.eq_ignore_ascii_case(name));
    let chosen: Vec<&Named> = all.iter().filter(is_wanted).collect();
    if let (Some(name), true) = (wanted, chosen.is_empty()) {
        let message = format!("{step_name} names no file \"{name}\" that is there");
        return agent_door::failed(action, &message, &hint);
    }
    let Some(with) = &ask.with else {
        let files: Vec<Value> = chosen.iter().map(|one| file_json(one, apps_of)).collect();
        let data = json!({
            "project": project.name,
            "number": task.number,
            "step": step_name,
            "files": files,
            "missing": missing(step, project),
        });
        return agent_door::ok(action, data);
    };
    let file = match chosen[..] {
        [] => {
            let message = format!("{step_name} names no file that is there");
            return agent_door::failed(action, &message, &hint);
        }
        [only] => only,
        _ => {
            let message = format!("{step_name} names more than one file");
            return agent_door::failed(action, &message, &format!("say which with --file; {hint}"));
        }
    };
    let apps = apps_of(&file.kind);
    let Some(app) = apps.iter().find(|app| app.name.eq_ignore_ascii_case(with)) else {
        let names: Vec<&str> = apps.iter().map(|app| app.name.as_str()).collect();
        let hint = if names.is_empty() {
            "no app is offered for a folder, a program or a script".to_string()
        } else {
            format!("its apps: {}", names.join("; "))
        };
        let message = format!("\"{with}\" is not in the list of apps for {}", file.name);
        return agent_door::failed(action, &message, &hint);
    };
    let path = file.path.display().to_string();
    let changes = [Change::new(
        "file",
        &path,
        "opened with",
        Value::Null,
        json!(app.name),
    )];
    if ask.dry_run {
        return agent_door::changed(action, true, &changes, None);
    }
    if let Err(why) = start(app, file) {
        let message = format!("{} could not open {} ({why})", app.name, file.name);
        return agent_door::failed(action, &message, "wincraft tasks apps shows the list now");
    }
    // Windows took the file; whether the app shows it is the app's affair.
    let verify = Verify {
        passed: true,
        checks: 1,
    };
    agent_door::changed(action, false, &changes, Some(verify))
}

/// The names of the step that are surely files and are not there.
fn missing<'a>(step: &'a Step, project: &Project) -> Vec<&'a str> {
    let mut found: Vec<&str> = Vec::new();
    for piece in step.words.iter().chain(&step.see) {
        let name = match piece {
            Piece::Code(words) | Piece::File(words) => words,
            Piece::Link { url, .. } => url,
            _ => continue,
        };
        if project.gone.contains(name) && !found.contains(&name.as_str()) {
            found.push(name);
        }
    }
    found
}

/// The files and folders of the project that the step names, each once.
fn named(step: &Step, project: &Project) -> Vec<Named> {
    let mut found: Vec<Named> = Vec::new();
    for piece in step.words.iter().chain(&step.see) {
        let (name, place) = match piece {
            Piece::File(words) => (words, files::by_code(&project.file, &project.path, words)),
            Piece::Link { url, .. } => (url, files::by_link(&project.file, &project.path, url)),
            _ => continue,
        };
        let Some((path, _)) = place.filter(|_| !found.iter().any(|one| one.name == *name)) else {
            continue;
        };
        let path = open::whole(&path);
        found.push(Named {
            name: name.clone(),
            kind: Kind::of(&path),
            path,
        });
    }
    found
}

fn file_json(file: &Named, apps_of: &dyn Fn(&Kind) -> Vec<App>) -> Value {
    let apps = apps_of(&file.kind);
    json!({
        "file": file.name,
        "path": file.path.display().to_string(),
        "kind": file.kind.word(),
        "apps": apps.iter().map(|app| app.name.as_str()).collect::<Vec<_>>(),
    })
}

/// `tasks apps` as a few lines for a person in a terminal.
pub fn plain(data: &Value) -> String {
    let words = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let files = data["files"].as_array().into_iter().flatten();
    let mut text = String::new();
    for file in files {
        text.push_str(&format!(
            "{}  ({})\n",
            words(&file["file"]),
            words(&file["kind"])
        ));
        for app in file["apps"].as_array().into_iter().flatten() {
            text.push_str(&format!("  {}\n", words(app)));
        }
    }
    if text.is_empty() {
        text = format!("{} names no file that is there\n", words(&data["step"]));
    }
    text
}

#[cfg(test)]
mod tests;
