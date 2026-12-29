//! `wincraft tasks list [--project <name>]`: the Tasks tab's projects and
//! tasks as JSON. It runs in the terminal's own process and only reads
//! files, so WinCraft need not be running. Unlike the tab, it lists the
//! projects with no open task too, with 0 and 0, and the old and hidden
//! ones and tasks with a flag each.
//!
//! `wincraft tasks hide|show <project> [<number>]`: hides or shows a
//! project or one of its tasks. It works out the new text of the three
//! hide settings and sends each through the agent door as `setting set`,
//! so the running WinCraft saves it and its notice with Undo appears.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use serde_json::{json, Value};

use crate::core::agent_door::{self, client, Request};
use crate::core::claude_sessions;
use crate::core::config::{self, PluginConfig};

use super::hide::{self, Group, Hidden};
use super::order::Order;
use super::read::{self, Project};
use super::sort::{self, Sort};
use super::View;
use super::FOLDERS_KEY;

pub const ACTION: &str = "tasks.list";

/// Which `wincraft tasks` word was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    List,
    Hide,
    Show,
}

impl Verb {
    fn action(self) -> &'static str {
        match self {
            Verb::List => ACTION,
            Verb::Hide => "tasks.hide",
            Verb::Show => "tasks.show",
        }
    }
}

/// The chats and task lists read now, and what the user hid.
pub(in crate::plugins::fleet) fn read_all() -> (Vec<Project>, Hidden, (Sort, Order)) {
    claude_sessions::read_now();
    let sessions = claude_sessions::sessions_where(|_| true);
    let settings = PluginConfig::load_in(&config::data_dir(), super::super::ID).settings;
    let text = |key: &str| {
        settings
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    let roots = read::parse_folders(text(FOLDERS_KEY));
    let hidden = Hidden::parse(
        text(hide::PROJECTS_KEY),
        text(hide::SHOWN_KEY),
        text(hide::TASKS_KEY),
    );
    let projects = read::read(&sessions, &roots, &mut read::Cache::default());
    let orders = (Sort::read(&settings), Order::read(&settings));
    (projects, hidden, orders)
}

/// Reads the chats and the task lists now and answers.
pub fn list(project: Option<&str>, (sort, order): (Option<Sort>, Option<Order>)) -> Value {
    let (projects, hidden, saved) = read_all();
    let orders = (sort.unwrap_or(saved.0), order.unwrap_or(saved.1));
    answer(&projects, &hidden, project, orders)
}

/// The project named by its folder name (any case) or its folder path.
pub(in crate::plugins::fleet) fn find<'a>(
    projects: &'a [Project],
    name: &str,
) -> Option<&'a Project> {
    let name = name.trim().trim_matches('"');
    projects
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name))
        .or_else(|| {
            let wanted = read::key(Path::new(name));
            projects.iter().find(|p| read::key(&p.path) == wanted)
        })
}

pub(super) fn unknown(projects: &[Project], name: &str, action: &str) -> Value {
    let names: Vec<&str> = projects.iter().map(|p| p.name.as_str()).collect();
    agent_door::failed(
        action,
        &format!(
            "no project named \"{name}\" has a docs/my-tasks.md; known projects: {}",
            names.join(", ")
        ),
        "wincraft tasks list shows every project with its tasks",
    )
}

/// `wincraft tasks hide|show <project> [<number>]`.
pub fn change(verb: Verb, project: &str, number: Option<u32>, dry_run: bool, actor: &str) -> Value {
    let (projects, hidden, _) = read_all();
    let (name, now) = match prepare(verb, &projects, &hidden, project, number) {
        Ok(done) => done,
        Err(reply) => return reply,
    };
    let lists = [
        (
            hide::PROJECTS_KEY,
            hidden.projects_text(),
            now.projects_text(),
        ),
        (hide::SHOWN_KEY, hidden.shown_text(), now.shown_text()),
        (hide::TASKS_KEY, hidden.tasks_text(), now.tasks_text()),
    ];
    let mut merged: Option<Value> = None;
    for (key, was, is) in lists {
        if was == is {
            continue;
        }
        let request = Request {
            action: "setting.set".to_string(),
            target: format!("{}.{key}", super::super::ID),
            value: Some(json!(is)),
            dry_run,
            actor: actor.to_string(),
            verdict: None,
            verdicts: Default::default(),
            chat_name: None,
            session: agent_door::own_session(),
        };
        let reply = client::send(&request).unwrap_or_else(|error| {
            agent_door::failed(&request.action, &error.message(), error.hint())
        });
        if reply["ok"] != json!(true) {
            return reply;
        }
        match merged.as_mut() {
            None => merged = Some(reply),
            Some(first) => {
                let more = reply["changes"].as_array().cloned().unwrap_or_default();
                if let Some(list) = first["changes"].as_array_mut() {
                    list.extend(more);
                }
            }
        }
    }
    let mut reply =
        merged.unwrap_or_else(|| agent_door::changed(verb.action(), dry_run, &[], None));
    reply["action"] = json!(verb.action());
    reply["target"] = json!(name);
    reply
}

/// What `hide` or `show` would do: the project it names and the hidden
/// lists afterwards.
pub(super) fn prepare(
    verb: Verb,
    projects: &[Project],
    hidden: &Hidden,
    name: &str,
    number: Option<u32>,
) -> Result<(String, Hidden), Value> {
    let action = verb.action();
    let Some(project) = find(projects, name) else {
        return Err(unknown(projects, name, action));
    };
    let mut now = hidden.clone();
    match number {
        Some(number) => {
            let Some(task) = project.tasks.iter().find(|t| t.number == number) else {
                return Err(agent_door::failed(
                    action,
                    &format!("{} has no open task {number}", project.name),
                    "wincraft tasks list --project <name> shows its tasks",
                ));
            };
            if verb == Verb::Hide {
                now.hide_task(&project.path, task);
            } else {
                now.show_task(&project.path, task);
            }
        }
        None if verb == Verb::Hide => now.hide_project(&project.path),
        None => {
            let old = hide::is_old(project.chat.is_some(), project.modified, SystemTime::now());
            now.show_project(&project.path, old);
        }
    }
    Ok((project.name.clone(), now))
}

/// The reply for these projects, only the one named when `project` is
/// set (its folder name, any case). The projects come in the order
/// `sort` gives, with the old and hidden ones at the end, as on the tab;
/// the tasks of each come in `order`.
pub fn answer(
    projects: &[Project],
    hidden: &Hidden,
    project: Option<&str>,
    (sort, order): (Sort, Order),
) -> Value {
    let now = SystemTime::now();
    let mut views: Vec<View> = projects
        .iter()
        .filter(|p| project.is_none_or(|name| p.name.eq_ignore_ascii_case(name.trim())))
        .map(|p| View {
            project: Project {
                tasks: Arc::new(
                    p.tasks
                        .iter()
                        .filter(|t| !hidden.is_task_hidden(&p.path, t))
                        .cloned()
                        .collect(),
                ),
                ..p.clone()
            },
            hidden_tasks: Vec::new(),
            group: hidden.group(p, now),
            old: hide::is_old(p.chat.is_some(), p.modified, now),
        })
        .collect();
    sort::order(&mut views, sort);
    views.sort_by_key(|view| view.group != Group::Normal);
    let by_path: HashMap<&Path, &Project> =
        projects.iter().map(|p| (p.path.as_path(), p)).collect();
    let chosen: Vec<&Project> = views
        .iter()
        .filter_map(|view| by_path.get(view.project.path.as_path()).copied())
        .collect();
    if let (Some(name), true) = (project, chosen.is_empty()) {
        return unknown(projects, name, ACTION);
    }
    let ready: usize = chosen.iter().map(|p| p.ready()).sum();
    let waiting: usize = chosen.iter().map(|p| p.waiting()).sum();
    agent_door::ok(
        ACTION,
        json!({
            "ready": ready,
            "waiting": waiting,
            "sort": sort.word(),
            "order": order.word(),
            "projects": chosen.iter().map(|p| project_json(p, hidden, order, now)).collect::<Vec<_>>(),
        }),
    )
}

fn project_json(project: &Project, hidden: &Hidden, order: Order, now: SystemTime) -> Value {
    let mut tasks: Vec<&super::parse::Task> = project.tasks.iter().collect();
    order.apply(&mut tasks, |task| task);
    json!({
        "old": hide::is_old(project.chat.is_some(), project.modified, now),
        "hidden": hidden.group(project, now) == Group::Bottom { hidden: true },
        "hidden_tasks": hidden.hidden_count(project),
        "name": project.name,
        "chat_at": project.chat_at,
        "path": project.path.display().to_string(),
        "file": project.file.display().to_string(),
        "ready": project.ready(),
        "waiting": project.waiting(),
        "tasks": tasks.iter().map(|task| json!({
            "number": task.number,
            "title": task.title,
            "kind": task.kind,
            "state": task.state,
            "added": task.added,
            "ready": task.ready,
            "line": task.line,
            "hidden": hidden.is_task_hidden(&project.path, task),
        })).collect::<Vec<_>>(),
    })
}

/// The reply as a few lines for a person in a terminal.
pub fn plain(data: &Value) -> String {
    let mut text = format!("{} ready, {} waiting\n", data["ready"], data["waiting"]);
    for project in data["projects"].as_array().into_iter().flatten() {
        let flags: String = [("old", "old"), ("hidden", "hidden")]
            .iter()
            .filter(|(key, _)| project[*key] == json!(true))
            .map(|(_, word)| format!(" [{word}]"))
            .collect();
        text.push_str(&format!(
            "{}{flags}  {} ready \u{b7} {} waiting  {}\n",
            project["name"].as_str().unwrap_or_default(),
            project["ready"],
            project["waiting"],
            project["file"].as_str().unwrap_or_default()
        ));
        for task in project["tasks"].as_array().into_iter().flatten() {
            let mark = if task["ready"] == json!(true) {
                "ready  "
            } else {
                "waiting"
            };
            let hidden = if task["hidden"] == json!(true) {
                " [hidden]"
            } else {
                ""
            };
            text.push_str(&format!(
                "  {mark} {}. {}{hidden}\n",
                task["number"],
                task["title"].as_str().unwrap_or_default()
            ));
        }
    }
    text
}
