//! Reading the agents' queue and their log.

use super::super::queue::{log, read, Done, State};
use super::super::text::date;

const QUEUE: &str = "# Agents tasks queue: Bakery

Updated 2026-12-20

## Run plan

- Q1, then Q3

## Queue

### Q1. Bread by itself
- Stage: T2 'Bread at night'
- Stage point: Nobody is in the bakery at night
- State: held by Oven chat since 2026-12-20 09:15 (branch `work/bread`)
- Size: M

### Q2b. A bell: when the bread is done
Stage: 4 'Shop'
State: ready
Size: S

### Q3. The door sign
- **Stage:** none (small fix) \u{b7} **Size:** S \u{b7} **State:** waits: my-task 12 (the words)

### Q4. The site
- State: waits: Q1

### Q5. The van
- State: waits for the owner's yes

### Q6. The tax
- State: perhaps

### Q7. Flour
- State: held by the night run since 2026-12-19: it goes on
- Size: about 3

## Done (last 14 days)

- Q8. The oven, new, 2026-12-18, PR 7
- Q9 (part two). The shelf (PR 5, 2026-12-17; live)
- 2026-12-16 \u{b7} **Q10** Live check \u{b7} all fine
### Q11. The window (done 2026-12-15)
- It was cleaned on 2026-12-14.
- a line with no date

## Dropped

- Q12. The roof, 2026-12-10, too dear
";

#[test]
fn a_queue_says_who_holds_what() {
    let queue = read(QUEUE);
    assert!(queue.known);
    let ids: Vec<&str> = queue.tasks.iter().map(|task| &task.id[..]).collect();
    assert_eq!(ids, ["Q1", "Q2b", "Q3", "Q4", "Q5", "Q6", "Q7"]);
    let task = |at: usize| &queue.tasks[at];
    let since = date("2026-12-20 09:15").map(|(when, _)| when);
    assert_eq!(task(0).state, State::Held("Oven chat".into(), since));
    assert_eq!(task(0).stage.as_deref(), Some("T2"));
    assert_eq!(task(0).size.as_deref(), Some("M"));
    let point = "Nobody is in the bakery at night";
    assert_eq!(task(0).point.as_deref(), Some(point));
    assert_eq!(
        QUEUE.lines().nth(task(0).line - 1),
        Some("### Q1. Bread by itself")
    );
    assert_eq!(task(1).name, "A bell: when the bread is done");
    assert_eq!(
        (&task(1).state, task(1).stage.as_deref()),
        (&State::Ready, Some("4"))
    );
    assert_eq!(
        (&task(2).state, &task(2).stage),
        (&State::User(Some(12)), &None)
    );
    assert_eq!(task(3).state, State::Waits);
    assert_eq!(task(4).state, State::User(None));
    assert_eq!(task(5).state, State::Unread, "no guess");
    let day = date("2026-12-19").map(|(when, _)| when);
    assert_eq!(task(6).state, State::Held("the night run".into(), day));
    assert_eq!(task(6).size, None);
}

fn said(done: &[Done]) -> Vec<String> {
    let one = |done: &Done| {
        let id = done.id.as_deref().unwrap_or("-");
        format!("{id} {} {}", done.name, done.when.day)
    };
    done.iter().map(one).collect()
}

fn day(words: &str) -> i32 {
    date(words).expect("a date").0.day
}

#[test]
fn the_finished_tasks_of_the_queue_have_their_day() {
    let first = day("2026-12-18");
    assert_eq!(
        said(&read(QUEUE).done),
        [
            format!("Q8 The oven, new {first}"),
            format!("Q9 (part two). The shelf {}", first - 1),
            format!("Q10 Live check {}", first - 2),
            format!("Q11 The window {}", first - 3),
        ]
    );
}

#[test]
fn the_table_form_is_read() {
    let text = "# Queue\n\n| # | Task | Stage | Size | Files | Holder |\n|---|---|---|---|---|---|\n\
        | Q17 | Step 2: the list goes | D11 | M | a.rs | waits for the date |\n| Q13 | A pin | D4 | S | b.rs | free |\n";
    let queue = read(text);
    assert!(queue.known);
    let states: Vec<&State> = queue.tasks.iter().map(|task| &task.state).collect();
    assert_eq!(states, [&State::Waits, &State::Ready]);
    assert_eq!(queue.tasks[0].name, "Step 2: the list goes");
    assert_eq!(queue.tasks[1].stage.as_deref(), Some("D4"));
    assert_eq!(queue.tasks[1].line, 6);
}

#[test]
fn an_empty_queue_is_known_and_other_text_is_not() {
    assert!(read("## Queue\n\n## Done\n").known);
    assert!(!read("# Notes\n\nQueue up here.\n").known);
    assert!(!read("").known);
}

#[test]
fn a_log_is_read_by_its_dates() {
    let text = "# Agents tasks log: Bakery, 2026-12\n\n### Q1. Bread \u{b7} done 2026-12-20 14:10\n- Result: PR 3\n\
        - Done when: it is warm \u{2192} met 2026-12-19\n\n### A walk through the shop \u{b7} done 2026-12-19\n\n\
        ### Q2. The roof \u{b7} dropped 2026-12-18\n\n## Q3 to Q5 The cellar\n- Finished: 2026-12-17 \u{b7} no more\n\n\
        ## Q6. The lamp\n- State: done 2026-12-16. PR 9\n\n## Q7. A note\n- Taken: 2026-12-15 by a chat\n\n\
        ## Q8. The old sign\n- State: dropped 2026-12-14\n";
    let log = log(text);
    let first = day("2026-12-20");
    assert_eq!(
        said(&log.done),
        [
            format!("Q1 Bread {first}"),
            format!("- A walk through the shop {}", first - 1),
            format!("Q3 to Q5 The cellar {}", first - 3),
            format!("Q6 The lamp {}", first - 4),
        ]
    );
    assert_eq!(log.done[0].when.minute, Some(850));
    assert_eq!(log.undated, 1);
}
