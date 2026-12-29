use std::time::{Duration, Instant};

use super::super::hide::Hidden;
use super::super::parse;
use super::super::progress::{counts, current, stand};
use super::*;

const LIST: &str = "### 1. First\r\n\r\n- [x] 1. Set up\r\n- [ ] 2. Open\r\n- [ ] 3. Look\r\n\
                    - [ ] 4. Close\r\n\r\n### 2. Old\r\n\r\n1. Call\r\n2. Write\r\n";

fn project(file: &Path, text: &str, version: u64) -> Project {
    Project {
        name: "x".into(),
        path: PathBuf::from("E:\\x"),
        file: file.to_path_buf(),
        modified: SystemTime::UNIX_EPOCH + Duration::from_secs(version),
        tasks: Arc::new(parse::tasks(text)),
        checked: None,
        chat: None,
        chat_at: 0,
        files: Arc::default(),
        gone: Arc::default(),
    }
}

/// A window with its files in a folder of the test.
fn on_disk(name: &str) -> (TasksUi, Project, PathBuf) {
    let dir = std::env::temp_dir().join(format!("wincraft-walks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("my-tasks.md");
    std::fs::write(&file, LIST).unwrap();
    let mut ui = TasksUi::default();
    ui.walks.path = Some(dir.join("fleet.tasks.json"));
    (ui, project(&file, LIST, 1), dir)
}

fn frame(ui: &mut TasksUi) {
    ui.tick(&[], &Hidden::default(), Default::default(), || {});
}

/// Frames until the writing thread is through.
fn finish(ui: &mut TasksUi) {
    let start = Instant::now();
    while ui.walks.work.lock().unwrap().running {
        assert!(start.elapsed() < Duration::from_secs(10), "it never ends");
        std::thread::sleep(Duration::from_millis(5));
    }
    frame(ui);
}

fn stands(ui: &mut TasksUi, project: &Project, number: u32) -> Vec<Stand> {
    let body = ui.body(project, number).unwrap();
    let walk = ui.walk(&project.path, number);
    body.steps().map(|step| stand(step, walk)).collect()
}

fn on(ui: &mut TasksUi, project: &Project, number: u32) -> Option<String> {
    let body = ui.body(project, number)?;
    current(&body, ui.walk(&project.path, number)).map(|step| step.key.clone())
}

#[test]
fn ticks_reach_the_file_and_the_memory_in_their_order() {
    let (mut ui, project, dir) = on_disk("order");
    for (at, key) in ["Open", "Look", "Close"].into_iter().enumerate() {
        ui.say(&project, 1, key, Say::Done, at as u64 + 1);
    }
    ui.say(&project, 1, "Look", Say::Open, 4);
    ui.say(&project, 1, "Close", Say::Wrong("red".into()), 5);
    assert_eq!(on(&mut ui, &project, 1).as_deref(), Some("Look"));
    finish(&mut ui);
    assert_eq!(ui.walks.last_box, Some(Ticked::Written));
    let text = std::fs::read_to_string(&project.file).unwrap();
    assert_eq!(text, LIST.replace("[ ] 2.", "[x] 2."));
    let saved = progress::load(&dir.join("fleet.tasks.json"));
    assert_eq!(saved, ui.walks.memory);
    // The same after a read of the changed file.
    let again = self::project(&project.file, &text, 2);
    let want = [
        Stand::Agent,
        Stand::Yours(1),
        Stand::Open,
        Stand::Wrong(5, "red".into()),
    ];
    assert_eq!(stands(&mut ui, &again, 1), want);
    assert_eq!(on(&mut ui, &again, 1).as_deref(), Some("Look"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_agents_tick_is_taken_back_when_asked_for() {
    let (mut ui, project, dir) = on_disk("agent");
    ui.say(&project, 1, "Set up", Say::Open, 1);
    assert_eq!(stands(&mut ui, &project, 1)[0], Stand::Open, "at once");
    finish(&mut ui);
    let text = std::fs::read_to_string(&project.file).unwrap();
    assert_eq!(text, LIST.replace("[x] 1.", "[ ] 1."));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_step_that_moved_is_said_and_the_memory_keeps_the_tick() {
    let (mut ui, project, dir) = on_disk("moved");
    std::fs::write(&project.file, LIST.replace("2. Open", "2. Open it now")).unwrap();
    ui.say(&project, 1, "Open", Say::Done, 1);
    ui.say(&project, 1, "Set up", Say::Open, 2);
    finish(&mut ui);
    assert_eq!(ui.walks.last_box, Some(Ticked::Written));
    ui.say(&project, 1, "Open", Say::Done, 3);
    assert_eq!(ui.walks.last_box, None);
    finish(&mut ui);
    assert_eq!(ui.walks.last_box, Some(Ticked::Moved));
    assert_eq!(stands(&mut ui, &project, 1)[1], Stand::Yours(3));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_step_with_no_box_is_only_remembered() {
    let (mut ui, project, dir) = on_disk("old");
    ui.say(&project, 2, "Call", Say::Done, 1);
    assert_eq!(ui.walks.last_box, Some(Ticked::NoBox));
    finish(&mut ui);
    assert_eq!(std::fs::read_to_string(&project.file).unwrap(), LIST);
    assert_eq!(stands(&mut ui, &project, 2), [Stand::Yours(1), Stand::Open]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_test_or_demo_window_writes_nothing() {
    let (_, project, dir) = on_disk("quiet");
    let mut ui = TasksUi::default();
    ui.say(&project, 1, "Open", Say::Done, 1);
    ui.stand_on(&project.path, 1, "Close");
    assert!(ui.walks.store().is_none());
    assert!(!ui.walks.work.lock().unwrap().running);
    assert_eq!(std::fs::read_to_string(&project.file).unwrap(), LIST);
    assert_eq!(on(&mut ui, &project, 1).as_deref(), Some("Close"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_agents_tick_moves_the_frame_on_and_the_users_word_stays() {
    let file = Path::new("E:\\x\\docs\\my-tasks.md");
    let mut ui = TasksUi::default();
    let first = project(file, LIST, 1);
    ui.say(&first, 1, "Open", Say::Done, 1);
    assert_eq!(on(&mut ui, &first, 1).as_deref(), Some("Look"));
    let newer = LIST
        .replace("[ ] 3.", "[x] 3.")
        .replace("### 1. First\r\n", "### 1. First\r\n\r\nMore.\r\n");
    let second = project(file, &newer, 2);
    assert_eq!(
        stands(&mut ui, &second, 1),
        [Stand::Agent, Stand::Yours(1), Stand::Agent, Stand::Open]
    );
    assert_eq!(on(&mut ui, &second, 1).as_deref(), Some("Close"));
    // A step the user goes back to by hand keeps the frame.
    ui.stand_on(&second.path, 1, "Look");
    let third = project(file, &newer, 3);
    assert_eq!(on(&mut ui, &third, 1).as_deref(), Some("Look"));
}

#[test]
fn the_memory_file_is_read_again_when_a_command_changed_it() {
    let (mut ui, project, dir) = on_disk("command");
    let path = dir.join("fleet.tasks.json");
    let projects = Arc::new(vec![project.clone()]);
    assert!(ui.walks.reading().read().is_none(), "no file yet");
    let mut walk = Walk::default();
    let body = ui.body(&project, 1).unwrap();
    walk.say(&body, "Open", Say::Done, 7);
    progress::put(&path, &project.path, 1, walk);
    let fresh = ui.walks.reading().read();
    assert!(fresh.is_some());
    // The user ticks while the file is read: what was read is old.
    ui.say(&project, 1, "Look", Say::Done, 8);
    ui.walks.follow(&projects, fresh, 9);
    assert_eq!(stands(&mut ui, &project, 1)[2], Stand::Yours(8));
    finish(&mut ui);
    let fresh = ui.walks.reading().read();
    ui.walks.follow(&projects, fresh, 9);
    assert!(ui.walks.reading().read().is_none(), "read once");
    assert_eq!(ui.walks.memory, progress::load(&path));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_decision_and_a_report_are_kept_and_a_tick_clears_the_report() {
    let mut ui = TasksUi::default();
    let project = project(Path::new("E:\\x\\docs\\my-tasks.md"), LIST, 1);
    assert_eq!(ui.continues(&project), None);
    ui.say(&project, 1, "Open", Say::Done, 1);
    ui.say(&project, 2, "Call", Say::Done, 2);
    assert_eq!(ui.continues(&project), Some(2));
    ui.reported(&project.path, 2, 3);
    assert_eq!(ui.continues(&project), Some(1));
    ui.say(&project, 2, "Write", Say::Wrong("no".into()), 4);
    let walk = ui.walk(&project.path, 2).unwrap();
    assert_eq!((walk.reported, walk.last), (None, 4));
    ui.choose(&project.path, 9, "Keep", 5);
    assert_eq!(
        ui.walk(&project.path, 9).unwrap().choice.as_deref(),
        Some("Keep")
    );
    let body = ui.body(&project, 2).unwrap();
    assert_eq!(counts(&body, ui.walk(&project.path, 2)).wrong, 1);
}

#[test]
fn a_cleared_pick_does_not_come_back_after_a_restart() {
    let (mut ui, project, dir) = on_disk("cleared");
    let path = dir.join("fleet.tasks.json");
    let saved = || {
        let memory = progress::load(&path);
        memory.walk(&project.path, 9).unwrap().choice.clone()
    };
    ui.choose(&project.path, 9, "Keep", 5);
    finish(&mut ui);
    assert_eq!(saved().as_deref(), Some("Keep"));
    ui.choose(&project.path, 9, "Keep", 6);
    finish(&mut ui);
    assert_eq!(saved(), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn read_now_asks_for_a_read_at_the_next_frame() {
    let mut ui = TasksUi {
        asked: Some(Instant::now()),
        ..TasksUi::default()
    };
    ui.read_now();
    assert!(ui.asked.is_none() && !ui.reading());
}
