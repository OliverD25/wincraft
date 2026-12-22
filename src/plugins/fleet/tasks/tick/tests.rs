use std::path::PathBuf;

use super::*;

const LIST: &str =
    "# Tasks\n\n### 1. First\n\n- [ ] 1. Open the terminal.\n- [ ] 2. Look\n  twice.\n\n\
                    ```\n- [ ] 1. Open the terminal.\n```\n\n### 2. Second\n\n\
                    - [ ] 1. Open the terminal.\n- [x] 2. Done (2026-12-22; seen)\n";

/// The step of a task by its place, as it was read from `text`.
fn step(text: &str, task: u32, at: usize) -> Step {
    let task = parse::tasks(text)
        .into_iter()
        .find(|t| t.number == task)
        .unwrap();
    let body = steps::read(&task.raw, task.line);
    let step = body.steps().nth(at).cloned();
    step.unwrap()
}

/// Where two texts of the same length differ, in bytes.
fn differences(one: &str, two: &str) -> Vec<usize> {
    assert_eq!(one.len(), two.len());
    let both = one.bytes().zip(two.bytes()).enumerate();
    both.filter(|(_, (a, b))| a != b)
        .map(|(at, _)| at)
        .collect()
}

#[test]
fn only_the_letter_in_the_box_changes() {
    let crlf = LIST.replace('\n', "\r\n");
    let bom = format!("\u{feff}{crlf}");
    let no_end = LIST.trim_end().to_string();
    let mixed = LIST.replacen('\n', "\r\n", 5);
    for text in [LIST.to_string(), crlf, bom, no_end, mixed] {
        for (task, at, on) in [(1, 0, true), (1, 1, true), (2, 0, true), (2, 1, false)] {
            let step = step(&text, task, at);
            let now = changed(&text, task, &step, on).unwrap();
            let places = differences(&text, &now);
            assert_eq!(places.len(), 1);
            let line = now[..places[0]].matches('\n').count() + 1;
            assert_eq!(line, step.line);
            assert_eq!(
                &now[places[0] - 1..places[0] + 2],
                if on { "[x]" } else { "[ ]" }
            );
            let back = changed(&now, task, &step, !on).unwrap();
            assert_eq!(back, text);
        }
    }
}

#[test]
fn a_step_that_moved_is_found_in_its_own_task() {
    let first = step(LIST, 2, 0);
    let longer = LIST.replace("# Tasks\n", "# Tasks\n\nnew\nlines\n");
    let now = changed(&longer, 2, &first, true).unwrap();
    let (before, after) = now.split_once("### 2.").unwrap();
    assert!(!before.contains("[x]"), "the same line of task 1 stays");
    assert!(after.contains("- [x] 1. Open the terminal."));
    // The line of task 1 stands where the one of task 2 was.
    let shorter = LIST.replace("# Tasks\n\n### 1. First\n\n", "### 1. First\n");
    let moved = step(&shorter, 2, 0);
    assert_ne!(moved.line, first.line);
    assert!(changed(&shorter, 2, &first, true).is_ok());
}

#[test]
fn a_step_that_changed_is_left_alone() {
    let step = step(LIST, 1, 0);
    let moved = |text: &str| assert_eq!(changed(text, 1, &step, true), Err(Ticked::Moved));
    moved(&LIST.replacen("1. Open the terminal.", "3. Open the terminal.", 1));
    moved(&LIST.replacen("- [ ] 1. Open the terminal.\n", "", 1));
    moved(&LIST.replace("### 1. First", "### 9. First"));
    moved("");
    // Twice in its task, and neither at the old place.
    let line = "- [ ] 1. Open the terminal.\n";
    let twice = LIST.replacen(line, &format!("\n{line}{line}"), 1);
    moved(&twice);
    // Twice, one at the old place.
    let after = LIST.replacen(line, &format!("{line}{line}"), 1);
    let now = changed(&after, 1, &step, true).unwrap();
    let ticked = now.lines().position(|line| line.contains("[x]")).unwrap() + 1;
    assert_eq!(ticked, step.line);
}

#[test]
fn a_box_that_is_right_already_and_no_box_are_said() {
    let open = step(LIST, 1, 0);
    let by_an_agent = LIST.replacen("- [ ] 1.", "- [X] 1.", 1);
    assert_eq!(changed(&by_an_agent, 1, &open, true), Err(Ticked::Same));
    assert_eq!(changed(LIST, 1, &open, false), Err(Ticked::Same));
    let old = "### 1. Old\n\n1. Open it\n";
    let plain = step(old, 1, 0);
    assert_eq!(changed(old, 1, &plain, true), Err(Ticked::NoBox));
}

fn file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wincraft-tick-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("my-tasks.md")
}

#[test]
fn the_file_is_read_again_before_it_is_written() {
    let path = file("again");
    let step = step(LIST, 1, 1);
    assert_eq!(set(&path, 1, &step, true), Ticked::Failed, "no file");
    assert!(!path.exists());
    // An agent added a line since the step was read.
    let newer = LIST.replace("# Tasks\n", "# Tasks\nUpdated today.\n");
    std::fs::write(&path, newer.replace('\n', "\r\n")).unwrap();
    assert_eq!(set(&path, 1, &step, true), Ticked::Written);
    assert_eq!(set(&path, 1, &step, true), Ticked::Same);
    let want = newer.replace("- [ ] 2. Look", "- [x] 2. Look");
    let now = std::fs::read_to_string(&path).unwrap();
    assert_eq!(now, want.replace('\n', "\r\n"));
    let beside = std::fs::read_dir(path.parent().unwrap()).unwrap().count();
    assert_eq!(beside, 1, "nothing is left beside it");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_file_that_is_not_utf8_is_not_touched() {
    let path = file("bytes");
    let mut bytes = LIST.as_bytes().to_vec();
    bytes.push(0xff);
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(set(&path, 1, &step(LIST, 1, 0), true), Ticked::Failed);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
