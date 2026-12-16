//! `wincraft tasks list [--project <name>]`: the Tasks tab's projects and
//! tasks as JSON. It runs in the terminal's own process and only reads
//! files, so WinCraft need not be running. Unlike the tab, it lists the
//! projects with no open task too, with 0 and 0.

use serde_json::{json, Value};

use crate::core::agent_door;
use crate::core::claude_sessions;
use crate::core::config::{self, PluginConfig};

use super::read::{self, Project};
use super::FOLDERS_KEY;

pub const ACTION: &str = "tasks.list";

/// Reads the chats and the task lists now and answers.
pub fn list(project: Option<&str>) -> Value {
    claude_sessions::read_now();
    let sessions = claude_sessions::sessions_where(|_| true);
    let settings = PluginConfig::load_in(&config::data_dir(), super::super::ID).settings;
    let roots = read::parse_folders(
        settings
            .get(FOLDERS_KEY)
            .and_then(Value::as_str)
            .unwrap_or_default(),
    );
    let projects = read::read(&sessions, &roots, &mut read::Cache::default());
    answer(&projects, project)
}

/// The reply for these projects, only the one named when `project` is
/// set (its folder name, any case).
pub fn answer(projects: &[Project], project: Option<&str>) -> Value {
    let chosen: Vec<&Project> = projects
        .iter()
        .filter(|p| project.is_none_or(|name| p.name.eq_ignore_ascii_case(name.trim())))
        .collect();
    if let (Some(name), true) = (project, chosen.is_empty()) {
        let names: Vec<&str> = projects.iter().map(|p| p.name.as_str()).collect();
        return agent_door::failed(
            ACTION,
            &format!("no project named \"{name}\" has a docs/my-tasks.md"),
            &format!("known projects: {}", names.join(", ")),
        );
    }
    let ready: usize = chosen.iter().map(|p| p.ready()).sum();
    let waiting: usize = chosen.iter().map(|p| p.waiting()).sum();
    agent_door::ok(
        ACTION,
        json!({
            "ready": ready,
            "waiting": waiting,
            "projects": chosen.iter().map(|p| project_json(p)).collect::<Vec<_>>(),
        }),
    )
}

fn project_json(project: &Project) -> Value {
    json!({
        "name": project.name,
        "path": project.path.display().to_string(),
        "file": project.file.display().to_string(),
        "ready": project.ready(),
        "waiting": project.waiting(),
        "tasks": project.tasks.iter().map(|task| json!({
            "number": task.number,
            "title": task.title,
            "kind": task.kind,
            "state": task.state,
            "added": task.added,
            "ready": task.ready,
            "line": task.line,
        })).collect::<Vec<_>>(),
    })
}

/// The reply as a few lines for a person in a terminal.
pub fn plain(data: &Value) -> String {
    let mut text = format!("{} ready, {} waiting\n", data["ready"], data["waiting"]);
    for project in data["projects"].as_array().into_iter().flatten() {
        text.push_str(&format!(
            "{}  {} ready \u{b7} {} waiting  {}\n",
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
            text.push_str(&format!(
                "  {mark} {}. {}\n",
                task["number"],
                task["title"].as_str().unwrap_or_default()
            ));
        }
    }
    text
}
