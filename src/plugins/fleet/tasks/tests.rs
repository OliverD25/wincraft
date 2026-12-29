use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use crate::core::claude_sessions::{Lineage, Session};

use super::parse::tasks as parse_tasks;
use super::read::{self, Cache, Project};
use super::*;

const LIST: &str = "## Open\n\n### 1. Ready one\n- **State:** Ready\n- **Kind:** click\n\n\
                    ### 2. Waiting one\n- **State:** Wait: task 1\n\n### 3. Answer\n\
                    - **State:** Waits for your answer.\n";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wincraft-tasks-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn set_time(path: &Path, seconds_ago: u64) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(seconds_ago))
        .unwrap();
}

/// A repository with a main folder and two worktrees: one under
/// `.claude\worktrees`, one `wt-*` next to it.
fn repo(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = folder(name);
    let main = root.join(name).join(name);
    fs::create_dir_all(main.join(".git").join("worktrees")).unwrap();
    let inside = main.join(".claude").join("worktrees").join("a");
    let beside = root.join(name).join("wt-b");
    for (wt, tag) in [(&inside, "a"), (&beside, "b")] {
        fs::create_dir_all(wt).unwrap();
        let admin = main.join(".git").join("worktrees").join(tag);
        fs::create_dir_all(&admin).unwrap();
        fs::write(
            admin.join("gitdir"),
            format!("{}\n", wt.join(".git").display()),
        )
        .unwrap();
        fs::write(wt.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
    }
    (main, inside, beside)
}

fn session(id: &str, cwd: &Path, activity: u64, archived: bool) -> Session {
    Session {
        id: id.to_string(),
        title: format!("chat {id}"),
        last_activity: Some(activity),
        archived,
        lineage: Lineage {
            cwd: Some(cwd.display().to_string()),
            ..Lineage::default()
        },
        ..Session::default()
    }
}

#[test]
fn a_worktree_folder_maps_to_its_main_folder() {
    let (main, inside, beside) = repo("map");
    assert_eq!(read::repo_root(&inside), Some(main.clone()));
    assert_eq!(read::repo_root(&beside), Some(main.clone()));
    assert_eq!(
        read::repo_root(&main.join("src").join("deep")),
        Some(main.clone())
    );
    let gone = main.join(".claude").join("worktrees").join("deleted");
    assert_eq!(read::repo_root(&gone), Some(main.clone()));
    assert_eq!(read::worktrees(&main).len(), 2);
}

#[test]
fn the_highest_next_number_wins_over_a_newer_file() {
    let (main, inside, _) = repo("nextnum");
    let file = |folder: &Path| folder.join("docs").join("my-tasks.md");
    write(
        &file(&main),
        "# Tasks\n\nNext number: 88\n\n### 87. Main copy\n",
    );
    write(
        &file(&inside),
        "# Tasks\n\nNext number: 85\n\n### 84. Old copy\n",
    );
    set_time(&file(&main), 300);
    set_time(&file(&inside), 10);
    let sessions = [session("s1", &main, 5, false)];
    let projects = read::read(&sessions, &[], &mut Cache::default());
    assert_eq!(projects[0].file, file(&main));
    assert_eq!(projects[0].tasks[0].title, "Main copy");
}

#[test]
fn on_a_tie_a_helpers_worktree_does_not_take_the_list() {
    let (main, inside, beside) = repo("helper");
    let file = |folder: &Path| folder.join("docs").join("my-tasks.md");
    for (folder, age) in [(&main, 300), (&inside, 200), (&beside, 10)] {
        write(&file(folder), "Next number: 9\n### 8. A task\n");
        set_time(&file(folder), age);
    }
    // The chat works in one worktree; the other, newer one has none.
    let chat = session("s1", &inside.join("src"), 5, false);
    let projects = read::read(&[chat], &[], &mut Cache::default());
    assert_eq!(projects[0].file, file(&inside));
    // An archived chat does not count, and with no chat it is the main one.
    let archived = session("s1", &beside, 5, true);
    let projects = read::read(&[archived], &[], &mut Cache::default());
    assert_eq!(projects[0].file, file(&main));
}

#[test]
fn equal_next_numbers_take_the_newer_file() {
    let (main, inside, _) = repo("tie");
    let file = |folder: &Path| folder.join("docs").join("my-tasks.md");
    write(&file(&main), "Next number: 9\n### 8. Main copy\n");
    write(&file(&inside), "Next number: 9\n### 8. Worktree copy\n");
    set_time(&file(&main), 300);
    set_time(&file(&inside), 10);
    let sessions = [
        session("s1", &main, 5, false),
        session("s2", &inside, 4, false),
    ];
    let projects = read::read(&sessions, &[], &mut Cache::default());
    assert_eq!(projects[0].file, file(&inside));
}

#[test]
fn next_number_is_read_from_the_head() {
    use super::parse::next_number;
    assert_eq!(next_number("# Tasks\r\n\r\nNext number: 12\r\n"), 12);
    assert_eq!(next_number("**Next number:** 7"), 7);
    assert_eq!(next_number("# Tasks\n### 3. No header"), 0);
    let late = format!("{}Next number: 5\n", "x\n".repeat(30));
    assert_eq!(next_number(&late), 0, "only the head counts");
}

#[test]
fn with_no_next_number_the_newest_copy_wins() {
    let (main, inside, beside) = repo("newest");
    let file = |folder: &Path| folder.join("docs").join("my-tasks.md");
    write(&file(&main), "### 1. Main copy\n");
    write(&file(&inside), "### 1. Inside copy\n");
    write(&file(&beside), "### 1. Beside copy\n");
    set_time(&file(&main), 300);
    set_time(&file(&inside), 100);
    set_time(&file(&beside), 200);
    let sessions = [
        session("s1", &main, 5, false),
        session("s2", &inside, 4, false),
        session("s3", &beside, 3, false),
    ];
    let projects = read::read(&sessions, &[], &mut Cache::default());
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].file, file(&inside));
    assert_eq!(projects[0].tasks[0].title, "Inside copy");
    assert_eq!(projects[0].name, "newest");
}

#[test]
fn chats_and_extra_roots_give_the_projects() {
    let (main, inside, _) = repo("chats");
    write(&main.join("docs").join("my-tasks.md"), LIST);
    let other = folder("roots");
    let plain = other.join("plain").join("plain");
    write(&plain.join("docs").join("my-tasks.md"), "### 4. Only one\n");
    let too_deep = other.join("a").join("b").join("c");
    write(
        &too_deep.join("docs").join("my-tasks.md"),
        "### 5. Too deep\n",
    );
    let sessions = [
        session("old", &main, 10, false),
        session("new", &inside, 20, false),
        session("archived", &main, 30, true),
    ];
    let roots = vec![other.display().to_string()];
    let mut cache = Cache::default();
    let projects = read::read(&sessions, &roots, &mut cache);
    let names: Vec<&str> = projects.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, vec!["chats", "plain"]);
    let chats = &projects[0];
    assert_eq!(
        chats.chat,
        Some(("new".to_string(), "chat new".to_string()))
    );
    assert_eq!((chats.ready(), chats.waiting()), (2, 1));
    assert_eq!(projects[1].chat, None);
    let again = read::read(&sessions, &roots, &mut cache);
    assert!(
        Arc::ptr_eq(&again[0].tasks, &projects[0].tasks),
        "not parsed again"
    );
}

#[test]
fn the_folders_setting_splits_at_semicolons() {
    assert_eq!(
        read::parse_folders(" E:\\code ; ;\"D:\\work\";e:\\CODE"),
        vec!["E:\\code".to_string(), "D:\\work".to_string()]
    );
    assert!(read::parse_folders("").is_empty());
}

fn project(name: &str, text: &str, chat: bool) -> Project {
    Project {
        checked: None,
        name: name.to_string(),
        path: PathBuf::from(format!("C:\\p\\{name}")),
        file: PathBuf::from(format!("C:\\p\\{name}\\docs\\my-tasks.md")),
        modified: SystemTime::now(),
        tasks: Arc::new(parse_tasks(text)),
        chat: chat.then(|| ("id".to_string(), "Chat".to_string())),
        chat_at: 0,
        files: Arc::default(),
        gone: Arc::default(),
    }
}

#[test]
fn projects_with_nothing_open_are_not_listed_and_the_count_is_ready_tasks() {
    let mut ui = TasksUi::default();
    assert_eq!(ui.ready(), 0);
    ui.set_projects(vec![
        project("a", LIST, true),
        project("empty", "## Open\n", false),
        project("b", "### 7. One\n", false),
    ]);
    let names: Vec<&str> = ui.listed().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, vec!["a", "b"]);
    assert_eq!(ui.ready(), 3);
    assert_eq!(counts_text(ui.listed()[0], 0), "2 ready \u{b7} 1 waiting");
}

fn views_of(projects: Vec<Project>) -> (TasksUi, Vec<View>) {
    let mut ui = TasksUi::default();
    ui.set_projects(projects);
    let views = ui.views(SystemTime::now());
    (ui, views)
}

#[test]
fn lines_and_picks_follow_the_folds() {
    let a = project("a", LIST, true);
    let b = project("b", "### 7. One\n", false);
    let (_, views) = views_of(vec![a.clone(), b.clone()]);
    let none = BTreeSet::new();
    let folded = lines(&views, &none, &none, false);
    assert_eq!(folded, vec![Line::Project(0), Line::Project(1)]);
    let unfolded: BTreeSet<PathBuf> = [a.path.clone(), b.path.clone()].into();
    let shown = lines(&views, &unfolded, &none, false);
    assert_eq!(shown.len(), 1 + 1 + 3 + 1 + 1 + 1);
    let picked = picks(&views, &shown);
    assert_eq!(picked.last(), Some(&Pick::Task(b.path.clone(), 7)));
}

fn old_project(name: &str, days: u64, chat: bool) -> Project {
    let mut old = project(name, "### 1. One\n- **State:** Ready\n", chat);
    old.modified = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60 + 60);
    old
}

#[test]
fn the_old_rule_needs_no_chat_and_14_days() {
    let now = SystemTime::now();
    let ago = |days: u64| now - Duration::from_secs(days * 24 * 60 * 60);
    assert!(hide::is_old(false, ago(14), now));
    assert!(hide::is_old(false, ago(40), now));
    assert!(!hide::is_old(false, ago(13), now), "13 days is not old");
    assert!(!hide::is_old(true, ago(40), now), "a live chat is not old");
    assert!(
        !hide::is_old(false, now + Duration::from_secs(60), now),
        "a time ahead"
    );
}

#[test]
fn old_and_hidden_projects_go_to_the_bottom_group_and_do_not_count() {
    let (mut ui, views) = views_of(vec![
        project("a", LIST, true),
        old_project("old", 20, false),
        old_project("fresh", 13, false),
        old_project("chatted", 90, true),
    ]);
    let groups: Vec<(&str, Group)> = views
        .iter()
        .map(|v| (v.project.name.as_str(), v.group))
        .collect();
    assert_eq!(
        groups,
        vec![
            ("a", Group::Normal),
            ("chatted", Group::Normal),
            ("fresh", Group::Normal),
            ("old", Group::Bottom { hidden: false }),
        ]
    );
    assert_eq!(
        ui.ready(),
        2 + 1 + 1,
        "the old project's task is not counted"
    );
    let none = BTreeSet::new();
    let closed = lines(&views, &none, &none, false);
    assert_eq!(closed.last(), Some(&Line::Group(1)));
    assert_eq!(closed.len(), 3 + 1, "three projects and the group title");
    let open = lines(&views, &none, &none, true);
    assert_eq!(open.len(), 3 + 1 + 1);
    ui.hidden.hide_project(&PathBuf::from("C:\\p\\a"));
    let views = ui.views(SystemTime::now());
    let a = views.iter().find(|v| v.project.name == "a").unwrap();
    assert_eq!(a.group, Group::Bottom { hidden: true });
    assert_eq!(ui.ready(), 1 + 1);
    ui.hidden.show_project(&PathBuf::from("C:\\p\\a"), false);
    assert_eq!(ui.ready(), 2 + 1 + 1);
    let old = PathBuf::from("C:\\p\\old");
    ui.hidden.show_project(&old, true);
    assert_eq!(
        ui.ready(),
        2 + 1 + 1 + 1,
        "an old project brought back stays"
    );
    ui.hidden.hide_project(&old);
    ui.hidden.show_project(&old, true);
    assert_eq!(ui.ready(), 2 + 1 + 1 + 1);
}

#[test]
fn a_hidden_task_does_not_count_and_a_new_title_brings_it_back() {
    let a = project("a", LIST, true);
    let (mut ui, views) = views_of(vec![a.clone()]);
    assert_eq!(ui.ready(), 2);
    let first = views[0].project.tasks[0].clone();
    ui.hidden.hide_task(&a.path, &first);
    let views = ui.views(SystemTime::now());
    assert_eq!(ui.ready(), 1);
    assert_eq!(views[0].hidden_tasks.len(), 1);
    assert_eq!(
        counts_text(&views[0].project, 1),
        "1 ready \u{b7} 1 waiting \u{b7} 1 hidden"
    );
    let none = BTreeSet::new();
    let unfolded: BTreeSet<PathBuf> = [a.path.clone()].into();
    let listed: BTreeSet<PathBuf> = [a.path.clone()].into();
    let shown = lines(&views, &unfolded, &listed, false);
    assert_eq!(shown.last(), Some(&Line::HiddenTask(0, 0)));
    let picked = picks(&views, &shown);
    assert!(picked.contains(&Pick::HiddenToggle(a.path.clone())));
    assert_eq!(picked.last(), Some(&Pick::ShowTask(a.path.clone(), 1)));
    assert!(!lines(&views, &unfolded, &none, false).contains(&Line::HiddenTask(0, 0)));
    let renamed = project("a", &LIST.replace("Ready one", "Ready one, reworded"), true);
    ui.set_projects(vec![renamed]);
    assert_eq!(ui.ready(), 2, "the title changed: the task is back");
    ui.hidden.show_task(&a.path, &first);
    assert!(ui.hidden.tasks_text().is_empty());
}

#[test]
fn the_setting_texts_round_trip() {
    let mut hidden = hide::Hidden::default();
    let a = project("a", LIST, true);
    hidden.hide_project(&PathBuf::from("C:\\p\\Beta"));
    hidden.hide_project(&a.path);
    hidden.show_project(&PathBuf::from("C:\\p\\old"), true);
    hidden.hide_task(&a.path, &a.tasks[1]);
    let again = hide::Hidden::parse(
        &hidden.projects_text(),
        &hidden.shown_text(),
        &hidden.tasks_text(),
    );
    assert_eq!(again, hidden);
    assert_eq!(hidden.projects_text(), "c:\\p\\a|c:\\p\\beta");
    assert_eq!(
        hidden.tasks_text(),
        format!("c:\\p\\a#2#{}", hide::title_hash("Waiting one"))
    );
    let sloppy = hide::Hidden::parse(
        " \"C:\\P\\A\" | |c:\\p\\a ",
        "",
        "junk|c:\\p\\a#x#1|c:\\p\\a#2",
    );
    assert_eq!(sloppy.projects_text(), "c:\\p\\a");
    assert!(sloppy.tasks_text().is_empty(), "bad entries are left out");
    hidden.hide_project(&PathBuf::from("C:\\p\\old"));
    assert!(
        hidden.shown_text().is_empty(),
        "hiding unpins an old project"
    );
}

#[test]
fn the_agent_answer_flags_old_and_hidden() {
    let projects = vec![project("a", LIST, true), old_project("old", 20, false)];
    let mut hidden = hide::Hidden::default();
    hidden.hide_task(&projects[0].path, &projects[0].tasks[0]);
    let reply = cli::answer(&projects, &hidden, None, Default::default());
    let list = reply["data"]["projects"].as_array().unwrap();
    assert_eq!(
        (list[0]["old"].clone(), list[0]["hidden"].clone()),
        (false.into(), false.into())
    );
    assert_eq!(list[0]["hidden_tasks"], 1);
    assert_eq!(list[0]["tasks"][0]["hidden"], true);
    assert_eq!(list[0]["tasks"][1]["hidden"], false);
    assert_eq!(list[0]["ready"], 2, "it still lists everything");
    assert_eq!(list[1]["old"], true);
    hidden.hide_project(&projects[1].path);
    let reply = cli::answer(&projects, &hidden, Some("old"), Default::default());
    assert_eq!(reply["data"]["projects"][0]["hidden"], true);
}

#[test]
fn hide_and_show_work_out_the_new_lists() {
    let projects = vec![project("a", LIST, true), old_project("old", 20, false)];
    let none = hide::Hidden::default();
    let (name, hidden) = cli::prepare(cli::Verb::Hide, &projects, &none, "A", None).unwrap();
    assert_eq!(name, "a");
    assert_eq!(hidden.projects_text(), "c:\\p\\a");
    let by_path = cli::prepare(cli::Verb::Hide, &projects, &none, "C:\\P\\a", Some(2))
        .unwrap()
        .1;
    assert_eq!(
        by_path.tasks_text(),
        format!("c:\\p\\a#2#{}", hide::title_hash("Waiting one"))
    );
    let shown = cli::prepare(cli::Verb::Show, &projects, &none, "old", None)
        .unwrap()
        .1;
    assert_eq!(
        shown.shown_text(),
        "c:\\p\\old",
        "an old project is pinned shown"
    );
    let missing = cli::prepare(cli::Verb::Hide, &projects, &none, "a", Some(9)).unwrap_err();
    assert_eq!(missing["ok"], false);
    assert!(cli::prepare(cli::Verb::Hide, &projects, &none, "nope", None).is_err());
}

#[test]
fn a_project_folds_and_unfolds() {
    let mut ui = TasksUi::default();
    let path = PathBuf::from("C:\\p\\a");
    ui.fold(&path, false);
    assert!(ui.unfolded.contains(&path));
    ui.fold(&path, true);
    assert!(ui.unfolded.is_empty());
}

#[test]
fn the_agent_answer_has_the_counts_and_the_tasks() {
    let projects = vec![project("a", LIST, true), project("empty", "", false)];
    let reply = cli::answer(
        &projects,
        &hide::Hidden::default(),
        None,
        Default::default(),
    );
    assert_eq!(reply["ok"], true);
    let data = &reply["data"];
    assert_eq!(
        (data["ready"].as_u64(), data["waiting"].as_u64()),
        (Some(2), Some(1))
    );
    let a = &data["projects"][0];
    assert_eq!(a["name"], "a");
    assert_eq!(a["tasks"][1]["number"], 2);
    assert_eq!(a["tasks"][1]["ready"], false);
    assert_eq!(a["tasks"][0]["kind"], "click");
    assert_eq!(a["tasks"][0]["line"], 3);
    assert_eq!(data["projects"][1]["ready"], 0, "listed with 0");
    let one = cli::answer(
        &projects,
        &hide::Hidden::default(),
        Some("A"),
        Default::default(),
    );
    assert_eq!(one["data"]["projects"].as_array().unwrap().len(), 1);
    let missing = cli::answer(
        &projects,
        &hide::Hidden::default(),
        Some("nope"),
        Default::default(),
    );
    assert_eq!(missing["ok"], false);
    assert!(cli::plain(&reply["data"]).contains("a  2 ready \u{b7} 1 waiting"));
}
