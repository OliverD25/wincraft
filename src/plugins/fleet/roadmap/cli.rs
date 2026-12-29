//! `wincraft roadmap show <project> [<stage>]`: the page Roadmap as JSON.
//! It runs in the terminal's own process and only reads the project's
//! files, so the app need not be running and any project can be asked for,
//! not only the one the window shows.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use deck_engine::time::now_ms;
use serde_json::{json, Value};

use crate::core::agent_door;
use crate::core::app::app;
use crate::core::claude_sessions;

use super::super::tasks::cli as tasks_cli;
use super::read::{self, home_of, Loaded};
use super::user_task;
use super::view::{self, Card, Kind, Lane, Unread, UserTask, View};

pub const ACTION: &str = "roadmap.show";

pub fn show(name: &str, stage: Option<&str>) -> Value {
    let name = name.trim().trim_matches('"');
    let (projects, hidden, _) = tasks_cli::read_all();
    let project = tasks_cli::find(&projects, name);
    let Some(home) = project.map(|p| p.path.clone()).or_else(|| home(name)) else {
        return agent_door::failed(
            ACTION,
            &format!("no project is called \"{name}\""),
            "use the name of its folder or the folder's whole path; \
             wincraft tasks list shows the projects",
        );
    };
    let found = read::read(&home, &mut read::Cache::default(), SystemTime::now());
    let Some(loaded) = found.loaded else {
        return agent_door::failed(
            ACTION,
            &format!("{name} has no docs/roadmap.md that can be read"),
            "the page Roadmap shows only a project with that file",
        );
    };
    let users: Option<Vec<UserTask>> = project.map(|project| {
        let tasks = project.tasks.iter();
        let shown = tasks.filter(|task| !hidden.is_task_hidden(&project.path, task));
        shown.map(user_task).collect()
    });
    answer(
        &home,
        &loaded,
        &view::build(&loaded, &users, now_ms()),
        stage,
    )
}

/// The main folder of a project with no task list: a folder that was typed,
/// or one that a chat works in.
fn home(name: &str) -> Option<PathBuf> {
    let typed = Path::new(name);
    if typed.is_absolute() {
        return typed.is_dir().then(|| home_of(typed));
    }
    let sessions = claude_sessions::sessions_where(|_| true);
    let folders = sessions.iter().filter_map(|s| s.lineage.folder());
    folders
        .map(|folder| home_of(Path::new(folder)))
        .find(|home| {
            let own = home.file_name().and_then(|own| own.to_str());
            own.is_some_and(|own| own.eq_ignore_ascii_case(name))
        })
}

pub(super) fn answer(home: &Path, loaded: &Loaded, view: &View, stage: Option<&str>) -> Value {
    let cards = || view.rows.iter().flat_map(|row| &row.cards);
    let is = |card: &Card, id: &str| card.id.eq_ignore_ascii_case(id);
    if let Some(id) = stage.filter(|id| !cards().any(|card| is(card, id))) {
        let ids: Vec<&str> = cards().map(|card| card.id.as_str()).collect();
        return agent_door::failed(
            ACTION,
            &format!("the roadmap has no stage \"{id}\""),
            &format!("its stages: {}", ids.join(", ")),
        );
    }
    let card = |card: &Card| {
        let all = card.points.len() + card.more;
        let mut row = json!({
            "id": card.id,
            "name": card.name,
            "state": match card.kind {
                Kind::Done => "done",
                Kind::Now => "current",
                Kind::Next => "next",
                Kind::Later => "later",
            },
            "words": card.foot,
            "points_met": card.met,
            "points": all,
        });
        // The points of every stage would be most of a long reply.
        let wanted = stage.map_or(card.kind == Kind::Now, |id| is(card, id));
        if wanted {
            row["goal"] = json!(card.goal);
            row["delivered"] = json!(card.delivered);
            let points = card.points.iter();
            row["done_when"] = points
                .map(|point| {
                    json!({
                        "text": point.words,
                        "met": point.met,
                        "waits_for_task": point.waits,
                    })
                })
                .collect();
            row["more_points"] = json!(card.more);
        }
        row
    };
    let tracks = view.rows.iter().map(|row| {
        json!({
            "name": row.name,
            "words": row.note,
            "stages": row.cards.iter().map(card).collect::<Vec<_>>(),
        })
    });
    let unread = view.no_goal.iter().chain(&view.no_stages);
    let unread = unread
        .chain(&view.no_work)
        .map(|u: &Unread| app().list_words(&u.words));
    agent_door::ok(
        ACTION,
        json!({
            "project": home.file_name().map(|name| name.to_string_lossy()),
            "path": home.display().to_string(),
            "file": view.file.display().to_string(),
            "updated": view.head,
            "goal": view.goal.as_ref().map(|goal| json!({
                "id": loaded.goal.get().map(|goal| &goal.id),
                "name": goal.name,
                "text": goal.words,
                "tasks_done": goal.done.map(|(done, _)| done),
                "tasks": goal.done.map(|(_, all)| all),
                "waits_for_user_tasks": goal.waits,
            })),
            "no_goal": view.idle,
            "tracks": tracks.collect::<Vec<_>>(),
            "work_now": view.lanes.iter().map(lane).collect::<Vec<_>>(),
            "not_read": unread.collect::<Vec<_>>(),
        }),
    )
}

fn lane(lane: &Lane) -> Value {
    let items = lane.items.iter();
    let items = items
        .map(|item| json!({"id": item.code, "name": item.words, "words": item.note}))
        .collect::<Vec<_>>();
    json!({
        "name": lane.name,
        "count": lane.count,
        "more": lane.count - items.len(),
        "tasks": items,
    })
}
