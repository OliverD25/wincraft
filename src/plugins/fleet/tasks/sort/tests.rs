use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use super::super::parse::tasks as parse_tasks;
use super::super::read::Project;
use super::super::TasksUi;
use super::*;

/// One task: ready or waiting, with an Added date.
fn task(number: u32, ready: bool, added: &str) -> String {
    let state = if ready { "Ready" } else { "Wait: task 1" };
    format!("### {number}. T{number}\n- **State:** {state}\n- **Kind:** test \u{b7} **Added:** {added}\n\n")
}

fn project(name: &str, tasks: &str, chat_at: u64, changed_days_ago: u64) -> Project {
    Project {
        checked: None,
        name: name.to_string(),
        path: PathBuf::from(format!("C:\\p\\{name}")),
        file: PathBuf::from(format!("C:\\p\\{name}\\docs\\my-tasks.md")),
        modified: SystemTime::now() - Duration::from_secs(changed_days_ago * 86_400),
        tasks: Arc::new(parse_tasks(tasks)),
        chat: (chat_at > 0).then(|| ("id".to_string(), "Chat".to_string())),
        chat_at,
        files: Arc::default(),
        gone: Arc::default(),
    }
}

fn names(projects: Vec<Project>, sort: Sort) -> Vec<String> {
    let mut ui = TasksUi {
        sort,
        ..TasksUi::default()
    };
    ui.set_projects(projects);
    ui.views(SystemTime::now())
        .into_iter()
        .map(|view| view.project.name)
        .collect()
}

fn mixed() -> Vec<Project> {
    vec![
        project("alpha", &task(1, true, "2026-12-01"), 100, 1),
        project(
            "beta",
            &(task(1, true, "2026-10-01") + &task(2, true, "2026-12-01")),
            300,
            5,
        ),
        project("gamma", &task(1, false, "2026-09-01"), 200, 2),
        project("delta", &task(1, true, "2026-11-01"), 0, 3),
    ]
}

#[test]
fn latest_chat_puts_the_newest_chat_first_and_no_chat_last() {
    assert_eq!(
        names(mixed(), Sort::LatestChat),
        ["beta", "gamma", "alpha", "delta"]
    );
}

#[test]
fn most_ready_counts_ready_then_waiting() {
    let mut projects = mixed();
    projects.push(project(
        "zeta",
        &(task(1, true, "2026-12-01") + &task(2, false, "2026-12-01")),
        0,
        9,
    ));
    assert_eq!(
        names(projects, Sort::MostReady),
        ["beta", "zeta", "alpha", "delta", "gamma"]
    );
}

#[test]
fn recently_changed_puts_the_newest_list_first() {
    assert_eq!(
        names(mixed(), Sort::RecentlyChanged),
        ["alpha", "gamma", "delta", "beta"]
    );
}

#[test]
fn oldest_task_uses_the_smallest_added_date_and_puts_undated_last() {
    let mut projects = mixed();
    projects.push(project("nodate", "### 1. T\n- **State:** Ready\n", 0, 1));
    projects.push(project("bad", &task(1, true, "someday"), 0, 1));
    assert_eq!(
        names(projects, Sort::OldestTask),
        ["gamma", "beta", "delta", "alpha", "bad", "nodate"]
    );
}

#[test]
fn name_is_alphabetical_ignoring_case() {
    let mut projects = mixed();
    projects.push(project("Beta2", &task(1, true, "2026-12-01"), 0, 1));
    assert_eq!(
        names(projects, Sort::Name),
        ["alpha", "beta", "Beta2", "delta", "gamma"]
    );
}

#[test]
fn equal_projects_end_by_name_under_every_order() {
    for sort in Sort::ALL {
        let same = |name| project(name, &task(1, true, "2026-12-01"), 0, 0);
        let mut one = same("b");
        let mut two = same("a");
        let at = SystemTime::now();
        one.modified = at;
        two.modified = at;
        assert_eq!(names(vec![one, two], sort), ["a", "b"], "{sort:?}");
    }
}

#[test]
fn the_old_and_hidden_group_stays_at_the_bottom_under_every_order() {
    for sort in Sort::ALL {
        let mut old = project("aaa-old", &task(1, true, "2000-01-01"), 0, 40);
        old.chat = None;
        let projects = vec![
            old,
            project("zzz", &task(1, true, "2026-12-01"), 1, 1),
            project("mmm", &task(1, true, "2026-12-02"), 2, 2),
        ];
        let listed = names(projects, sort);
        assert_eq!(
            listed.last().map(String::as_str),
            Some("aaa-old"),
            "{sort:?}"
        );
    }
}

#[test]
fn hidden_tasks_count_for_neither_most_ready_nor_oldest() {
    let many = project(
        "many",
        &(task(1, true, "2026-12-01")
            + &task(2, true, "2026-12-01")
            + &task(3, true, "2026-01-01")),
        0,
        1,
    );
    let one = project(
        "one",
        &(task(1, true, "2026-06-01") + &task(2, true, "2026-12-01")),
        0,
        1,
    );
    let mut ui = TasksUi::default();
    ui.set_projects(vec![many.clone(), one]);
    ui.sort = Sort::MostReady;
    assert_eq!(ui.views(SystemTime::now())[0].project.name, "many");
    ui.sort = Sort::OldestTask;
    assert_eq!(ui.views(SystemTime::now())[0].project.name, "many");
    ui.hidden.hide_task(&many.path, &many.tasks[2]);
    ui.hidden.hide_task(&many.path, &many.tasks[1]);
    ui.sort = Sort::MostReady;
    assert_eq!(
        ui.views(SystemTime::now())[0].project.name,
        "one",
        "`many` has 1 visible ready task left, `one` has 2"
    );
    ui.sort = Sort::OldestTask;
    assert_eq!(
        ui.views(SystemTime::now())[0].project.name,
        "one",
        "the hidden January task no longer makes `many` the oldest"
    );
}

#[test]
fn the_labels_words_and_setting_round_trip() {
    for sort in Sort::ALL {
        assert_eq!(Sort::from_label(sort.label()), Some(sort));
        assert_eq!(Sort::from_word(sort.word()), Some(sort));
        assert!(!sort.explain().is_empty());
    }
    assert_eq!(Sort::default(), Sort::LatestChat);
    assert_eq!(Sort::read(&serde_json::json!({})), Sort::LatestChat);
    assert_eq!(
        Sort::read(&serde_json::json!({ KEY: "Name A-Z" })),
        Sort::Name
    );
    assert_eq!(Sort::from_word("nonsense"), None);
}

#[test]
fn added_days_parse_with_a_note_after_them() {
    assert_eq!(added_day("2026-11-08"), Some((2026, 11, 8)));
    assert_eq!(added_day("2026-11-08 (PC)"), Some((2026, 11, 8)));
    assert_eq!(added_day("2026-13-08"), None);
    assert_eq!(added_day("today"), None);
}
