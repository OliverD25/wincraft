use super::*;
use crate::claude::session_book::made::{utc, MIDNIGHT};

/// 10:00 on the last day.
const TEN: u64 = MIDNIGHT + 10 * HOUR;

fn today(clock: &Clock, now: u64) -> Day {
    clock.days(now, &utc).pop().expect("seven days")
}

fn minutes(day: &Day) -> Vec<(u64, u64, bool)> {
    let since_ten = |at: u64| (at - TEN) / MIN;
    day.stretches
        .iter()
        .map(|s| (since_ten(s.from_ms), since_ten(s.to_ms), s.worked))
        .collect()
}

#[test]
fn a_turn_is_work_and_the_time_to_the_next_message_is_waiting() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + MIN, false);
    clock.replied(TEN + 5 * MIN, true);
    clock.typed(TEN + 20 * MIN);
    clock.replied(TEN + 22 * MIN, true);
    let day = today(&clock, TEN + 24 * MIN);
    assert_eq!(
        minutes(&day),
        [
            (0, 5, true),
            (5, 20, false),
            (20, 22, true),
            (22, 24, false)
        ]
    );
    assert_eq!((day.worked_ms, day.waited_ms), (7 * MIN, 17 * MIN));
}

#[test]
fn only_the_first_hour_of_a_wait_counts() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + MIN, true);
    assert_eq!(today(&clock, TEN + 5 * HOUR).waited_ms, HOUR, "still open");
    clock.typed(TEN + 5 * HOUR);
    clock.replied(TEN + 5 * HOUR + MIN, true);
    let day = today(&clock, TEN + 5 * HOUR + MIN);
    assert_eq!(
        minutes(&day),
        [(0, 1, true), (1, 61, false), (300, 301, true)]
    );
}

#[test]
fn a_question_waits_for_its_own_answer() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.called(TEN + MIN, "other", false);
    clock.called(TEN + 2 * MIN, "question", true);
    assert!(clock.asks());
    clock.results(TEN + 2 * MIN, &["other"], false);
    assert!(clock.asks(), "another tool's result is no answer");
    clock.results(TEN + 9 * MIN, &["question"], false);
    assert!(!clock.asks());
    clock.replied(TEN + 10 * MIN, true);
    let day = today(&clock, TEN + 10 * MIN);
    assert_eq!(minutes(&day), [(0, 2, true), (2, 9, false), (9, 10, true)]);
}

#[test]
fn a_silent_gap_is_idle_unless_a_tool_ran() {
    let mut slept = Clock::default();
    slept.typed(TEN);
    slept.replied(TEN + 2 * MIN, false);
    slept.replied(TEN + 40 * MIN, false);
    slept.replied(TEN + 45 * MIN, true);
    let day = today(&slept, TEN + 45 * MIN);
    assert_eq!(minutes(&day), [(0, 2, true), (40, 45, true)]);

    let mut ran = Clock::default();
    ran.typed(TEN);
    ran.called(TEN + 2 * MIN, "build", false);
    ran.results(TEN + 40 * MIN, &["build"], false);
    ran.replied(TEN + 45 * MIN, true);
    assert_eq!(today(&ran, TEN + 45 * MIN).worked_ms, 45 * MIN);

    // The app was gone, so the tool never answered.
    let mut lost = Clock::default();
    lost.typed(TEN);
    lost.called(TEN + 2 * MIN, "build", false);
    lost.typed(TEN + 40 * MIN);
    lost.replied(TEN + 45 * MIN, true);
    let day = today(&lost, TEN + 45 * MIN);
    assert_eq!(minutes(&day), [(0, 2, true), (40, 45, true)]);
}

#[test]
fn a_note_starts_a_turn_only_when_the_agent_answers_it() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + MIN, true);
    clock.note(TEN + 10 * MIN);
    assert_eq!(today(&clock, TEN + 11 * MIN).worked_ms, MIN);
    clock.replied(TEN + 12 * MIN, true);
    let day = today(&clock, TEN + 12 * MIN);
    // The background task ran in between, and nobody waited for the user.
    assert_eq!(minutes(&day), [(0, 12, true)]);
    assert!(clock.answers.is_empty(), "the user did not answer");
}

#[test]
fn a_note_that_nothing_answered_does_not_make_the_wait_work() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + MIN, true);
    clock.note(TEN + MIN + 5_000);
    clock.replied(TEN + 6 * HOUR, false);
    clock.replied(TEN + 6 * HOUR + MIN, true);
    let day = today(&clock, TEN + 6 * HOUR + MIN);
    assert_eq!(
        minutes(&day),
        [(0, 1, true), (1, 61, false), (360, 361, true)]
    );
}

#[test]
fn a_stop_hook_that_goes_on_at_once_is_one_turn() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + MIN, true);
    clock.note(TEN + MIN + 2_000);
    clock.replied(TEN + MIN + 9_000, false);
    clock.replied(TEN + 3 * MIN, true);
    let day = today(&clock, TEN + 3 * MIN);
    assert_eq!(minutes(&day), [(0, 3, true)]);
}

#[test]
fn a_stop_by_the_user_ends_the_turn() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.called(TEN + MIN, "build", false);
    clock.stopped(TEN + 4 * MIN);
    clock.typed(TEN + 6 * MIN);
    let day = today(&clock, TEN + 6 * MIN);
    assert_eq!(minutes(&day), [(0, 4, true), (4, 6, false)]);
}

#[test]
fn a_running_tool_is_work_now_but_not_for_ever() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + MIN, false);
    assert_eq!(today(&clock, TEN + 9 * MIN).worked_ms, 9 * MIN);
    assert_eq!(today(&clock, TEN + 30 * MIN).worked_ms, MIN, "it slept");
    clock.called(TEN + 2 * MIN, "build", false);
    assert_eq!(today(&clock, TEN + 30 * MIN).worked_ms, 30 * MIN);
    assert_eq!(today(&clock, TEN + 9 * HOUR).worked_ms, 2 * MIN);
}

#[test]
fn stretches_are_cut_at_local_midnight() {
    // A zone 3 hours before UTC: its midnight is at 21:00 UTC.
    let kyiv = |at: u64| utc(at + 3 * HOUR);
    let midnight = MIDNIGHT + 21 * HOUR;
    let mut clock = Clock::default();
    clock.typed(midnight - 5 * MIN);
    clock.replied(midnight + 5 * MIN, true);
    let days = clock.days(midnight + 5 * MIN, &kyiv);
    assert_eq!(days.len(), 7);
    let numbers: Vec<i32> = days.iter().map(|day| day.day).collect();
    assert_eq!(numbers, (19_995..=20_001).collect::<Vec<_>>());
    assert_eq!(days[5].worked_ms, 5 * MIN);
    assert_eq!(days[5].stretches[0].to_ms, midnight);
    assert_eq!(days[6].stretches[0].from_ms, midnight);
    assert_eq!(days[6].worked_ms, 5 * MIN);
}

#[test]
fn the_usual_answer_is_the_middle_one_without_the_nights() {
    let mut clock = Clock::default();
    let mut at = TEN - 5 * DAY;
    for wait in [2 * MIN, 13 * HOUR, 10 * MIN, 90 * MIN] {
        clock.typed(at);
        clock.replied(at + MIN, true);
        at += MIN + wait;
    }
    assert_eq!(clock.answer_ms(at), None, "two answers are too few");
    clock.typed(at);
    assert_eq!(clock.answer_ms(at), Some(10 * MIN));
    assert_eq!(clock.answer_ms(at + 8 * DAY), None, "all are too old");
}

#[test]
fn a_copy_of_earlier_records_changes_nothing() {
    let mut clock = Clock::default();
    clock.typed(TEN);
    clock.replied(TEN + 5 * MIN, true);
    clock.typed(TEN + 20 * MIN);
    clock.replied(TEN + 25 * MIN, true);
    let before = clock.clone();
    clock.typed(TEN);
    clock.replied(TEN + 5 * MIN, true);
    assert_eq!(clock, before);
}

#[test]
fn old_stretches_are_dropped() {
    let mut clock = Clock::default();
    clock.typed(TEN - 20 * DAY);
    clock.replied(TEN - 20 * DAY + MIN, true);
    clock.typed(TEN);
    clock.replied(TEN + MIN, true);
    clock.drop_old(TEN + MIN);
    assert_eq!(clock.past, [(TEN, TEN + MIN, true)]);
}
