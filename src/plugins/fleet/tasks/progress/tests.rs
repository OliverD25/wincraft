use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use super::super::{parse, steps};
use super::*;

const TASK: &str = "**Steps**\n\n- [x] 1-4. Set up (2026-12-22; checked)\n- [ ] 5. Open\n\
                    - [ ] 6. Look\n- [ ] 7. Close\n- [ ] 8. Send\n";
const PARTS: &str = "- [x] Part A: the start (2026-12-21; seen)\n\n**Part B. The middle**\n\n\
                     - [ ] 1. Open\n- [ ] 2. Look\n\n**Part C. The end** (later)\n\n\
                     - [ ] 1. Close\n- [ ] 2. Send\n";

fn body(raw: &str) -> Body {
    steps::read(raw, 1)
}

/// A walk where these keys were said, in this order, from time 1 on.
fn walk(body: &Body, said: &[(&str, Say)]) -> Walk {
    let mut walk = Walk::default();
    for (at, (key, say)) in said.iter().enumerate() {
        walk.say(body, key, say.clone(), at as u64 + 1);
    }
    walk
}

fn wrong(note: &str) -> Say {
    Say::Wrong(note.to_string())
}

#[test]
fn the_users_word_wins_over_the_file() {
    let body = body(TASK);
    let steps: Vec<&Step> = body.steps().collect();
    assert_eq!(stand(steps[0], None), Stand::Agent);
    assert_eq!(stand(steps[1], None), Stand::Open);
    let walk = walk(&body, &[("Set up", wrong("no")), ("Open", Say::Done)]);
    assert_eq!(stand(steps[0], Some(&walk)), Stand::Wrong(1, "no".into()));
    assert_eq!(stand(steps[1], Some(&walk)), Stand::Yours(2));
    let counts = counts(&body, Some(&walk));
    assert_eq!((counts.done, counts.wrong, counts.total), (1, 4, 8));
}

#[test]
fn after_a_step_the_next_open_one_is_on() {
    let body = body(TASK);
    assert_eq!(current(&body, None).unwrap().key, "Open");
    let mut walk = walk(&body, &[("Look", Say::Done)]);
    assert_eq!(current(&body, Some(&walk)).unwrap().key, "Close");
    walk.say(&body, "Close", wrong(""), 2);
    walk.say(&body, "Send", Say::Done, 3);
    assert_eq!(walk.on.as_deref(), Some("Open"), "back to the one left out");
    walk.say(&body, "Open", Say::Done, 4);
    assert_eq!(current(&body, Some(&walk)), None);
    walk.on = Some("gone".into());
    walk.said.remove("Close");
    assert_eq!(current(&body, Some(&walk)).unwrap().key, "Close");
}

#[test]
fn only_the_users_own_tick_is_taken_back_in_the_file() {
    let body = body("- [x] 1. Set up\n- [ ] 2. Open\n");
    let mut walk = Walk::default();
    assert_eq!(walk.say(&body, "Open", Say::Done, 1), Some(true));
    assert_eq!(walk.say(&body, "gone", Say::Done, 1), None);
    assert_eq!(
        walk.say(&body, "Set up", Say::Open, 1),
        Some(false),
        "asked for"
    );
    // The file has the tick now.
    let body = steps::read("- [x] 1. Set up\n- [x] 2. Open\n", 1);
    assert_eq!(walk.say(&body, "Open", wrong("x"), 2), Some(false));
    assert_eq!(walk.say(&body, "Open", Say::Open, 3), None, "it was a note");
    assert_eq!(walk.said.len(), 0);
    assert_eq!(
        walk.say(&body, "Set up", wrong("x"), 4),
        None,
        "an agent's tick"
    );
    walk.say(&body, "Open", Say::Done, 5);
    assert_eq!(walk.say(&body, "Open", Say::Open, 6), Some(false));
    assert_eq!(walk.on.as_deref(), Some("Open"));
}

#[test]
fn the_report_names_only_what_the_user_did() {
    let body = body(TASK);
    let said = |said: &[(&str, Say)]| report(107, &body, Some(&walk(&body, said)));
    let done = Say::Done;
    assert_eq!(report(107, &body, None), "107: not done: 5-8.");
    assert_eq!(
        said(&[("Open", done.clone())]),
        "107: step 5 done. Not done: 6-8."
    );
    assert_eq!(
        said(&[
            ("Open", done.clone()),
            ("Look", wrong("it says\n \"no\"")),
            ("Close", done.clone())
        ]),
        "107: steps 5, 7 done. Step 6 looks wrong: \"it says 'no'\". Not done: 8."
    );
    assert_eq!(
        said(&[("Look", wrong(""))]),
        "107: step 6 looks wrong. Not done: 5, 7-8."
    );
    let mut all = vec![("Open", done.clone()), ("Look", done.clone())];
    all.extend([("Close", done.clone()), ("Send", done)]);
    assert_eq!(said(&all), "107 done");
    assert_eq!(report(5, &steps::read("Just call.", 1), None), "5 done");
}

#[test]
fn parts_that_count_again_are_named() {
    let body = body(PARTS);
    let walk = walk(
        &body,
        &[
            ("Open", Say::Done),
            ("Look", Say::Done),
            ("Close", wrong("red")),
        ],
    );
    assert_eq!(
        report(100, &body, Some(&walk)),
        "100: Part B steps 1-2 done. Part C step 1 looks wrong: \"red\". Not done: Part C 2."
    );
    let steps = in_parts(&body);
    assert_eq!(step_name(&steps[0].0, steps[0].1), "Part A");
    let loose = steps::read(
        "- [ ] Call the \"big\" shop and ask them for the price\n",
        1,
    );
    assert_eq!(
        report(1, &loose, None),
        "1: not done: \"Call the 'big' shop and ask them for the\u{2026}\"."
    );
}

#[test]
fn a_decision_is_reported_by_its_option() {
    let body =
        body("**Options**\n\n- **Keep the old token** (recommended): no change.\n- **New**\n");
    assert_eq!(report(3, &body, None), "3: nothing picked yet");
    let walk = Walk {
        choice: Some("Keep the old token".into()),
        ..Walk::default()
    };
    assert_eq!(report(3, &body, Some(&walk)), "3: Keep the old token");
}

#[test]
fn a_picked_option_ends_with_one_full_stop() {
    let picked = |name: &str| {
        let walk = Walk {
            choice: Some(name.into()),
            ..Walk::default()
        };
        let body = body(&format!(
            "- [x] 1. Read it.\n\n**Options**\n\n- **{name}**\n"
        ));
        report(35, &body, Some(&walk))
    };
    assert_eq!(picked("A. Go on"), "35 done. Picked: A. Go on.");
    let quoted = "A. Call it \"Desktop\".";
    assert_eq!(picked(quoted), format!("35 done. Picked: {quoted}"));
    assert_eq!(picked("Ask \"why?\""), "35 done. Picked: Ask \"why?\"");
    assert_eq!(picked("The \"old\""), "35 done. Picked: The \"old\".");
}

#[test]
fn the_same_pick_again_clears_it_and_leaves_nothing_behind() {
    let body = body(TASK);
    let mut walk = Walk::default();
    walk.choose("Keep", 5);
    walk.reported = Some(6);
    walk.choose("New", 7);
    let now = (walk.choice.as_deref(), walk.last, walk.reported);
    assert_eq!(now, (Some("New"), 7, None), "another one moves the pick");
    walk.reported = Some(8);
    walk.choose("New", 9);
    assert_eq!(walk, Walk::default(), "the task is not begun");
    walk.say(&body, "Open", Say::Done, 10);
    let ticked = walk.clone();
    walk.choose("Keep", 11);
    walk.choose("Keep", 12);
    assert_eq!(walk, ticked);
}

fn project(path: &str, raw: &str, numbers: &[u32]) -> Project {
    let text: String = numbers
        .iter()
        .map(|number| format!("### {number}. Task\n{raw}\n"))
        .collect();
    Project {
        name: "x".into(),
        path: PathBuf::from(path),
        file: PathBuf::from(path).join("my-tasks.md"),
        modified: SystemTime::UNIX_EPOCH,
        tasks: Arc::new(parse::tasks(&text)),
        checked: None,
        chat: None,
        chat_at: 0,
        files: Arc::default(),
        gone: Arc::default(),
    }
}

#[test]
fn the_newest_unfinished_task_is_continued() {
    let path = Path::new("E:\\X");
    let open: Vec<(u32, Body)> = (1..=4).map(|number| (number, body(TASK))).collect();
    let mut memory = Memory::default();
    assert_eq!(to_continue(&memory, path, &open), None);
    for (number, at) in [(1, 10), (2, 20), (3, 30), (9, 90)] {
        let walk = memory.walk_mut(path, number);
        walk.say(&open[0].1, "Open", Say::Done, at);
    }
    memory.walk_mut(path, 3).reported = Some(31);
    // Only looked at: nothing to go on with.
    memory.walk_mut(path, 4).on = Some("Look".into());
    assert_eq!(to_continue(&memory, Path::new("e:/x/"), &open), Some(2));
    for key in ["Look", "Close", "Send"] {
        memory.walk_mut(path, 2).say(&open[0].1, key, Say::Done, 40);
    }
    assert_eq!(to_continue(&memory, path, &open), Some(1));
}

#[test]
fn closed_tasks_are_forgotten_after_a_month() {
    let project = project("E:\\x", TASK, &[1]);
    let body = body(TASK);
    let mut memory = Memory::default();
    for (path, number) in [("E:\\x", 1), ("E:\\x", 2), ("E:\\x", 3), ("E:\\other", 1)] {
        let at = if number == 3 { FORGET_AFTER } else { 1 };
        let walk = memory.walk_mut(Path::new(path), number);
        walk.say(&body, "Open", Say::Done, at);
    }
    let projects = [project];
    assert!(!memory.forget(&projects, FORGET_AFTER));
    assert!(memory.forget(&projects, FORGET_AFTER + 1));
    let left: Vec<u32> = memory.projects["e:\\x"].keys().copied().collect();
    assert_eq!(left, [1, 3]);
    assert!(memory.walk(Path::new("E:\\other"), 1).is_some(), "not read");
}

#[test]
fn the_memory_survives_a_restart_and_a_broken_file() {
    let dir = std::env::temp_dir().join(format!("wincraft-walks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("fleet.tasks.json");
    assert_eq!(load(&path), Memory::default());
    let body = body(TASK);
    let (one, two) = (
        walk(&body, &[("Open", Say::Done), ("Look", wrong("red"))]),
        walk(&body, &[("Send", Say::Done)]),
    );
    let project = Path::new("E:\\x");
    put(&path, project, 1, one.clone());
    put(&path, project, 2, two.clone());
    let memory = load(&path);
    assert_eq!(memory.walk(project, 1), Some(&one));
    assert_eq!(memory.walk(project, 2), Some(&two));
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(load(&path), Memory::default());
    let bad = std::fs::read_to_string(dir.join("fleet.tasks.json.bad")).unwrap();
    assert_eq!(bad, "{ not json");
    let _ = std::fs::remove_dir_all(&dir);
}
