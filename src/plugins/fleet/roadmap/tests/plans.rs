//! Which goal plan counts: from the plans' files and from the roadmap's own
//! list, and what is said while none is active.

use std::sync::Arc;

use super::super::goal::{self, State};
use super::super::plans::{active, resting, Plan};
use super::super::read::Part;
use super::super::stages::{read, Status};
use super::super::words;
use super::PLAIN;

/// 24 December 2026.
fn today() -> i32 {
    day("2026-12-24")
}

fn day(words: &str) -> i32 {
    super::super::text::date(words).expect("a date").0.day
}

/// The file of plan `number`, the newest first, with its state.
fn plans(all: &[(u32, &str)]) -> Vec<Plan> {
    let plan = |(number, state): &(u32, &str)| Plan {
        file: format!("2026-12-01-g{number}-x.md"),
        goal: Some(Arc::new(goal::read(&format!(
            "# Goal plan G{number} 'Plan {number}'\n\n> **{state}** \u{b7} **1 of 2 tasks done**\n"
        )))),
    };
    all.iter().map(plan).collect()
}

fn list(lines: &str) -> String {
    format!("# Roadmap\n\n## Goal plans\n\n{lines}\n\n## Stage 1: A\nStatus: current\n")
}

/// What is said under "No goal now" for these files and this list.
fn said(files: &[(u32, &str)], lines: &str) -> String {
    let roadmap = read(&list(lines));
    let plans = plans(files);
    let none = Part::Missing;
    assert_eq!(active(Some(&roadmap), &plans), none, "{files:?} {lines}");
    words::resting(resting(Some(&roadmap), &plans).as_ref(), today())
}

#[test]
fn a_plan_that_rests_says_how() {
    let none = "This project has no goal plan yet.";
    for (state, words) in [
        (
            "\u{2705} Finished 2026-12-21",
            "Last goal: Plan 1, finished 3 days ago",
        ),
        ("\u{2705} Finished", "Last goal: Plan 1, finished"),
        (
            "\u{2705} Closed 2026-12-23, all points met",
            "Last goal: Plan 1, finished yesterday",
        ),
        (
            "\u{1f7e0} Closed 2026-12-24, partly",
            "Last goal: Plan 1, closed today",
        ),
        ("\u{23f8} Paused 2026-12-20", "Goal paused: Plan 1"),
        ("\u{23f3} Waiting since 2026-12-20", "Goal waits: Plan 1"),
        (
            "\u{23f3} Waiting until 2027-01-06",
            "Goal waits until 6 Jan 2027: Plan 1",
        ),
        ("\u{2716} Dropped 2026-12-20", none),
    ] {
        assert_eq!(said(&[(1, state)], "None."), words, "{state}");
    }
    assert_eq!(
        said(&[], "None. `/roadmap-plan-next-goal` makes one."),
        none
    );
    let text =
        "# Goal plan G4 'Feed'\n> **\u{23f3} Waiting since 2026-12-01** \u{b7} 4 of 5 tasks done\n\
        > **Waits for:** a review, check again on 2026-12-30\n";
    let state = Some(State::Waiting(Some(day("2026-12-30"))));
    assert_eq!(goal::read(text).state, state);
}

#[test]
fn a_waiting_plan_goes_before_a_paused_one_and_that_before_the_last_one() {
    let done = "Finished 2026-12-20";
    let all = [
        (6, done),
        (5, "Dropped 2026-12-23"),
        (4, "Paused"),
        (3, "Waiting until 2026-12-31"),
        (2, "Waiting until 2026-12-28"),
        (1, "Waiting"),
    ];
    assert_eq!(said(&all, ""), "Goal waits until 28 Dec: Plan 2");
    assert_eq!(said(&all[..3], ""), "Goal paused: Plan 4");
    assert_eq!(
        said(&all[..2], ""),
        "Last goal: Plan 6, finished 4 days ago"
    );
    let two = [(8, done), (7, "Finished 2026-12-22")];
    let last = "Last goal: Plan 7, finished 2 days ago";
    assert_eq!(said(&two, ""), last, "the day, not the number");
}

#[test]
fn the_list_is_enough_and_a_file_goes_before_it() {
    let waits = "1. \u{23f3} **G4 'Shop feed'** \u{b7} made 2026-11-26 \u{b7} waiting since 2026-11-27 for a review \u{b7} check again 2026-12-30 \u{b7} 4 of 5 tasks done";
    let paused =
        "2. \u{23f8}\u{fe0f} **G2 'One host'** \u{b7} made 2026-11-24 \u{b7} paused 2026-11-28";
    let last = "Last closed: \u{2705} G1 'Ann's feeds' \u{b7} 2026-11-20 to 2026-12-23 \u{b7} [plan](goal-plans/2026-11-20-g1.md). Before: \u{2705} G0 'A' \u{b7} 2026-11-01 to 2026-11-02";
    let all = format!("{waits}\n{paused}\n\n{last}");
    assert_eq!(said(&[], &all), "Goal waits until 30 Dec: Shop feed");
    assert_eq!(
        said(&[], &format!("{paused}\n{last}")),
        "Goal paused: One host"
    );
    let closed = "Last goal: Ann's feeds, finished yesterday";
    assert_eq!(said(&[], last), closed);
    let partly = last.replace('\u{2705}', "\u{1f7e0}");
    assert_eq!(said(&[], &partly), closed.replace("finished", "closed"));
    let bold = "1. \u{2705} **G1 'Letters'** \u{b7} made 2026-12-02 \u{b7} finished 2026-12-22 \u{b7} Goal: by 2026-12-01 \u{b7} seen on 2026-12-13";
    assert_eq!(said(&[], bold), "Last goal: Letters, finished 2 days ago");
    let file = [(4, "Waiting since 2026-11-27")];
    let filled = "Goal waits until 30 Dec: Plan 4";
    assert_eq!(said(&file, waits), filled, "the day is in the list alone");
    let file = [(4, "Finished 2026-12-24")];
    assert_eq!(said(&file, waits), "Last goal: Plan 4, finished today");
}

#[test]
fn a_plan_nobody_can_read_is_not_no_goal() {
    let none = read(&list("None."));
    let of = |files: &[(u32, &str)]| active(Some(&none), &plans(files));
    assert_eq!(of(&[(1, "Sleeps")]), Part::Unread);
    let old = "Finished 2026-12-01";
    assert_eq!(of(&[(2, "Sleeps"), (1, old)]), Part::Unread, "the newest");
    assert_eq!(of(&[(2, old), (1, "Sleeps")]), Part::Missing, "an old one");
    let mut files = plans(&[(2, old), (1, old)]);
    files[0].goal = None;
    assert_eq!(active(Some(&none), &files), Part::Unread, "too large");
    let listed = read(&list(
        "1. \u{23f8} **G2 'B'** \u{b7} [plan](goal-plans/2026-12-01-g2-x.md)",
    ));
    assert_eq!(active(Some(&listed), &files), Part::Missing);
    let named = read(&list(
        "1. \u{1f7e1} **G2 'B'** \u{b7} [plan](goal-plans/2026-12-01-g2-x.md)",
    ));
    let found = active(Some(&named), &files);
    assert_eq!(found.get().map(|goal| &goal.name[..]), Some("B"));
}

#[test]
fn the_head_line_can_name_several_stages() {
    let stages = |line: &str| {
        let text = format!(
            "{line}\n\n## Stage 5: Flowers\nStatus: planned\n\n## Stage 2: Trees\nStatus: draft\n\n\
             ## Stage 7: Bees\nStatus: planned\n\n## Stage 8: Rain\nStatus: done\n"
        );
        let roadmap = read(&text);
        let now = roadmap.stages().filter(|s| s.status == Status::Current);
        now.map(|stage| stage.id.clone()).collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    for (line, ids) in [
        ("Current stage: 5 \"Flowers\"", &["5"][..]),
        ("Current stage: 5: Flowers, 2 trees and 7 bees", &["5"]),
        ("Current stage: 5 'Flowers, 2, 7'", &["5"]),
        ("Current stages: 5 (flowers, 7), 2 (trees)", &["5", "2"]),
        (
            "Current stages: 5, 2 and 7 (all of them); 8 is done",
            &["5", "2", "7"],
        ),
        ("**Current stage:** Stage 5 \u{b7} Stage 7", &["5", "7"]),
        ("Current stages: 5, 8", &["5"]),
        ("Current stage: none", &none),
    ] {
        assert_eq!(stages(line), ids, "{line}");
    }
    let lettered = "Current stage: T2 (oven), M1 (shop) and T1\n\n## Stage T2: A\nStatus: draft\n\
        ## Stage M1: B\nStatus: draft\n## Stage T1: C\nStatus: done\n";
    let roadmap = read(lettered);
    let now = roadmap.stages().filter(|s| s.status == Status::Current);
    assert_eq!(now.count(), 2);
}

#[test]
fn the_list_of_the_roadmap_tells_the_active_plan_from_the_others() {
    let roadmap = read(PLAIN);
    assert_eq!(roadmap.goal.map(|line| line.state), Some(State::Active));
    let rests: Vec<_> = roadmap
        .rests
        .iter()
        .map(|line| (&line.id[..], line.state))
        .collect();
    assert_eq!(rests, [("G1", State::Paused)]);
}
