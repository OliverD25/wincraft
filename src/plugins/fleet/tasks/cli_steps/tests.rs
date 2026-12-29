use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use super::super::parse;
use super::*;

const LIST: &str = "### 7. Try it\r\n\r\n- **You do:** look.\r\n\r\n\
                    - [x] Part A: the start (2026-12-21; seen)\r\n\r\n**Part B. The middle**\r\n\r\n\
                    - [ ] 1. Open `x.exe`. You see: a window.\r\n- [ ] 2. Look\r\n\r\n\
                    **Part C. The end**\r\n\r\n- [ ] 1. Close\r\n\r\n### 8. Old\r\n\r\n1. Call\r\n";

fn on_disk(name: &str) -> (Project, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("wincraft-ticks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("my-tasks.md");
    std::fs::write(&file, LIST).unwrap();
    let project = Project {
        name: "shop".into(),
        path: dir.clone(),
        file,
        modified: SystemTime::now(),
        tasks: Arc::new(parse::tasks(LIST)),
        checked: Some("2026-12-22".into()),
        chat: None,
        chat_at: 0,
        files: Arc::default(),
        gone: Arc::default(),
    };
    (project, dir.join("fleet.tasks.json"), dir)
}

#[test]
fn a_dry_run_says_both_changes_and_makes_none() {
    let (project, store, dir) = on_disk("dry");
    let said = ("Part B step 1", Say::Done);
    let reply = change(&store, &project, &project.tasks[0], said, true, 5);
    assert_eq!(reply["dry_run"], true);
    assert_eq!(reply["changes"][0]["field"], "Part B step 1");
    assert_eq!(reply["changes"][0]["from"], "open");
    assert_eq!(reply["changes"][0]["to"], "done");
    assert_eq!(reply["changes"][1]["to"], "[x]");
    assert_eq!(std::fs::read_to_string(&project.file).unwrap(), LIST);
    assert!(!store.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_tick_changes_the_box_and_the_memory_and_open_takes_it_back() {
    let (mut project, store, dir) = on_disk("tick");
    let task = project.tasks[0].clone();
    let reply = change(&store, &project, &task, ("2", Say::Done), false, 5);
    assert_eq!(reply["verify"]["passed"], true, "{reply}");
    assert_eq!(reply["verify"]["checks"], 2);
    assert_eq!(reply["box"], "written");
    let text = std::fs::read_to_string(&project.file).unwrap();
    assert_eq!(text, LIST.replace("[ ] 2.", "[x] 2."));
    let memory = progress::load(&store);
    let data = answer(&project, &task, memory.walk(&project.path, 7));
    assert_eq!(data["blocks"][3]["stand"], "done");
    assert_eq!(data["current"], "Part C step 1");
    assert_eq!(
        data["report"],
        "7: Part B step 2 done. Not done: Part B 1, Part C 1."
    );

    project.tasks = Arc::new(parse::tasks(&text));
    let task = project.tasks[0].clone();
    let again = change(&store, &project, &task, ("look", Say::Done), false, 6);
    assert_eq!(again["changes"].as_array().unwrap().len(), 0);
    let back = change(&store, &project, &task, ("Look", Say::Open), false, 7);
    assert_eq!(back["changes"][0]["to"], "open");
    assert_eq!(std::fs::read_to_string(&project.file).unwrap(), LIST);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_note_leaves_the_box_and_a_moved_step_is_said() {
    let (project, store, dir) = on_disk("note");
    let task = &project.tasks[0];
    let wrong = Say::Wrong("no \"card\"".into());
    let reply = change(&store, &project, task, ("Part C step 1", wrong), false, 5);
    assert_eq!(reply["changes"][0]["to"], "looks wrong: no \"card\"");
    assert_eq!(reply["changes"].as_array().unwrap().len(), 1);
    assert_eq!(reply["box"], "not touched");
    std::fs::write(&project.file, "### 7. Try it\n").unwrap();
    let reply = change(&store, &project, task, ("2", Say::Done), false, 6);
    assert_eq!(reply["verify"]["passed"], false);
    assert_eq!(reply["changes"].as_array().unwrap().len(), 1);
    assert!(reply["box"].as_str().unwrap().starts_with("not changed"));
    let old = &project.tasks[1];
    let reply = change(&store, &project, old, ("1", Say::Done), false, 7);
    assert_eq!(reply["box"], "none: only WinCraft Chats remembers it");
    assert_eq!(reply["verify"]["passed"], true);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_step_is_found_by_its_number_its_name_or_its_words() {
    let task = &parse::tasks(LIST)[0];
    let body = steps::read(&task.raw, task.line);
    let found = |wanted: &str| step_of(&body, wanted).map(|(_, step)| step.key.clone());
    assert_eq!(found("2").unwrap(), "Look");
    assert_eq!(
        found("part b 1").unwrap(),
        found("Part B, step 1.").unwrap()
    );
    assert_eq!(found("Part A").unwrap(), "Part A: the start");
    assert_eq!(found("clo").unwrap(), "Close");
    let (message, hint) = found("1").unwrap_err();
    assert!(message.contains("more than one"), "{message}");
    assert_eq!(hint, "say which: Part B step 1; Part C step 1");
    assert!(found("9").unwrap_err().1.contains("Part A; Part B step 1"));
    assert!(found("").is_err());
}

#[test]
fn the_steps_of_a_task_read_as_json_and_as_lines() {
    let (project, _, dir) = on_disk("json");
    let data = answer(&project, &project.tasks[0], None);
    assert_eq!((&data["done"], &data["total"]), (&json!(1), &json!(4)));
    assert_eq!(data["you_do"], "look.");
    let step = &data["blocks"][2];
    assert_eq!(step["text"], "Open `x.exe`.");
    assert_eq!(step["you_see"], "a window.");
    assert_eq!(step["copy"], json!(["x.exe"]));
    assert_eq!(step["line"], 9);
    let lines = plain(&data);
    assert!(lines.contains("> Part B step 1: open"), "{lines}");
    assert!(
        lines.ends_with("Report: 7: not done: Part B 1-2, Part C 1.\n"),
        "{lines}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
