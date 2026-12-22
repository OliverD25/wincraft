use super::*;

const FILE: &str = "# Tasks on you: Demo

Updated: 2026-11-08.

Next number: 9

## Open

### 2. Run the full tests

- **State:** Ready to test. Checked live 2026-11-08.
- **Kind:** test \u{b7} **Added:** 2026-11-08 (PC, branch work/x)
- **Why:** PR 206 waits for it.

**Steps**

1. Open the WSL terminal.
2. Paste this block:
   ```bash
   ### 99. not a task
   pnpm test
   ```

**Done when:** the run ends with no failures.

### 3. Choose: keep the old token

- **State:** Waits for your answer.
- **Kind:** decision \u{b7} **Added:** 2026-11-09 (home2)

### 5. Run the checkout test

- **State:** Wait: deploy the checkout fix.
- **Kind:** test \u{b7} **Added:** 2026-11-10 (PC)

#### Steps

1. Pay with the test card.

### 6. Click through the new page

- **State:** Partly ready: steps 1-2 Ready, 3 waits.
- **Kind:** click

### 7. A task with no state

- **Kind:** other

### 8. Put aside by a Wait line

- **Kind:** review
- **Wait:** put aside (busy with other projects)

## Done

### 1. Old task
- **State:** Ready
";

fn by_number(tasks: &[Task], number: u32) -> &Task {
    tasks.iter().find(|t| t.number == number).unwrap()
}

#[test]
fn reads_the_open_tasks_before_done() {
    let tasks = tasks(FILE);
    let numbers: Vec<u32> = tasks.iter().map(|t| t.number).collect();
    assert_eq!(numbers, vec![2, 3, 5, 6, 7, 8]);
}

#[test]
fn ready_and_waiting_follow_the_state() {
    let tasks = tasks(FILE);
    assert!(by_number(&tasks, 2).ready, "Ready to test");
    assert!(by_number(&tasks, 3).ready, "Waits for your answer is ready");
    assert!(!by_number(&tasks, 5).ready, "Wait: deploy");
    assert!(by_number(&tasks, 6).ready, "Partly ready is ready");
    assert!(by_number(&tasks, 7).ready, "no state is ready");
    assert!(!by_number(&tasks, 8).ready, "a Wait line holds it");
}

#[test]
fn reads_title_kind_added_line_and_text() {
    let tasks = tasks(FILE);
    let two = by_number(&tasks, 2);
    assert_eq!(two.title, "Run the full tests");
    assert_eq!(two.kind.as_deref(), Some("test"));
    assert_eq!(two.added.as_deref(), Some("2026-11-08"));
    assert_eq!(
        two.state.as_deref(),
        Some("Ready to test. Checked live 2026-11-08.")
    );
    assert_eq!(two.line, 9);
    assert!(two.text.starts_with("- State: Ready to test."));
    assert!(two.text.contains("### 99. not a task"), "a fence keeps it");
    assert!(two
        .text
        .ends_with("Done when: the run ends with no failures."));
    let five = by_number(&tasks, 5);
    assert!(five.text.contains("#### Steps"), "a level 4 heading stays");
    assert_eq!(by_number(&tasks, 7).kind.as_deref(), Some("other"));
    assert_eq!(by_number(&tasks, 6).added, None);
}

#[test]
fn crlf_reads_the_same() {
    let crlf = FILE.replace('\n', "\r\n");
    let lf = tasks(FILE);
    let both = tasks(&crlf);
    assert_eq!(lf.len(), both.len());
    for (a, b) in lf.iter().zip(&both) {
        assert_eq!(a.title, b.title);
        assert_eq!(a.ready, b.ready);
        assert_eq!(a.line, b.line);
        assert!(!b.text.contains('\r'));
    }
}

#[test]
fn an_old_file_is_read_as_far_as_it_goes() {
    let old = "# My tasks\n\n### Without a number\n\nSome words.\n\n\
               ### 4) Older heading style\n\n* **state**: waiting for the server\n\
               * **Kind**: login\n\n### 10: Colon style\n\nNo bullets at all.\n";
    let tasks = tasks(old);
    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[0].number, 4);
    assert_eq!(tasks[0].title, "Older heading style");
    assert!(!tasks[0].ready);
    assert_eq!(tasks[0].kind.as_deref(), Some("login"));
    assert_eq!(tasks[1].number, 10);
    assert!(tasks[1].ready);
}

#[test]
fn rubbish_never_panics() {
    for text in [
        "",
        "###",
        "### ",
        "### 9",
        "## Done",
        "- **State:**",
        "### 1.\u{b7}\u{b7}",
        "\u{feff}### 3. Bom",
    ] {
        let _ = tasks(text);
    }
    assert_eq!(tasks("### 9")[0].title, "");
}

#[test]
fn wait_none_does_not_hold() {
    let text = "### 1. Ask father\n- **State:** Ready\n- **Wait:** none. He answered.\n";
    assert!(tasks(text)[0].ready);
    assert!(waits("WAIT: until 2027-01-13"));
    assert!(waits("Waiting"));
    assert!(!waits("Waits for your answer."));
    assert!(!waits("Ready"));
}

#[test]
fn the_time_in_a_headings_last_brackets_is_taken_out_of_the_title() {
    for (inside, minutes) in [
        ("about 1 minute", 1),
        ("about 3 minutes left", 3),
        ("about 5 minutes, on 2026-12-16 evening", 5),
        ("on 2026-12-16, about 5 minutes", 5),
        ("about 10 minutes per account", 10),
        ("about 5 minutes for you, 10 for her", 5),
        ("about 2 minutes now, 2 minutes later", 2),
        ("about 1 hour in all", 60),
        ("1 hour 30 minutes", 90),
        ("1 h 05 min", 65),
        ("About 15 Minutes", 15),
        ("5min", 5),
    ] {
        let title = format!("Try real (terminal) sessions ({inside})");
        let expected = ("Try real (terminal) sessions", Some(minutes));
        assert_eq!(title_and_minutes(&title), expected, "{inside}");
    }
    for title in [
        "Try real sessions",
        "Test it (part 2)",
        "Test it (on 2026-12-16)",
        "Wait (about 5 minutes) for the mail",
        "(about 5 minutes)",
        "Broken (99999999999 minutes)",
        "Broken (99999999 hours)",
        "Only a bracket)",
        "",
    ] {
        assert_eq!(title_and_minutes(title), (title, None));
    }
}

#[test]
fn the_newest_check_of_the_states_counts() {
    let of = |text: &str| checked(text, &tasks(text));
    let head = "# Tasks\n\nUpdated: 2026-12-20. Kept by the skill.\n\n";
    assert_eq!(
        of(&format!("{head}### 1. A\n")).as_deref(),
        Some("2026-12-20")
    );
    let list = format!(
        "{head}### 1. A\n- **State:** Ready. Checked 2026-12-22: open.\n\n\
         ### 2. B\n- **State:** Ready,\n  with more. Checked 2026-12-22, 21:23: open.\n\
         - **Why:** Checked 2026-12-30.\n\n### 3. C\n- **State:** Ready. Checked 2026-12-21 evening.\n"
    );
    assert_eq!(of(&list).as_deref(), Some("2026-12-22, 21:23"));
    assert_eq!(of("### 1. A\n- **State:** Checked by hand\n"), None);
    assert_eq!(of("Updated: \u{434}\u{435}\u{43d}\u{44c} 2026\n"), None);
}
