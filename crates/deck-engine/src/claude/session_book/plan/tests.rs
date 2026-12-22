use serde_json::json;

use super::*;
use crate::claude::session_book::made::{self, states};

fn after(calls_of: &[(&str, Value)]) -> Plan {
    let mut plan = Plan::default();
    for (name, input) in calls_of {
        for call in call(name, input) {
            plan.apply(call);
        }
    }
    plan
}

fn items(states: &str) -> Value {
    let line = made::list(0, states);
    let record: Value = serde_json::from_str(&line).unwrap();
    record["message"]["content"][0]["input"].clone()
}

#[test]
fn advance_finishes_the_step_and_starts_the_next() {
    let plan = after(&[(PLAN, items("xn--")), (PLAN, json!({"advance": true}))]);
    assert_eq!(states(plan.steps()), "xxn-");
    let plan = after(&[(PLAN, items("xn")), (PLAN, json!({"advance": true}))]);
    assert_eq!(states(plan.steps()), "xx");
}

#[test]
fn steps_are_named_from_one_and_unknown_ones_are_passed_over() {
    let plan = after(&[
        (PLAN, items("n---")),
        (PLAN, json!({"done": [1, 3, 0, 9], "start": 4})),
    ]);
    assert_eq!(states(plan.steps()), "x-xn");
    let plan = after(&[(PLAN, items("n-")), (PLAN, json!({"start": 7}))]);
    assert_eq!(states(plan.steps()), "n-");
}

#[test]
fn a_new_list_replaces_the_old_one_and_wrap_up_checks_it_off() {
    let mut plan = after(&[(PLAN, items("xxx-")), (PLAN, items("n-"))]);
    assert_eq!(states(plan.steps()), "n-");
    plan.apply(Call::WrapUp);
    assert_eq!(states(plan.steps()), "xx", "still shown, as done");
}

#[test]
fn the_end_of_a_turn_checks_off_the_last_step_only() {
    let mut plan = after(&[(PLAN, items("xn-"))]);
    plan.turn_ended();
    assert_eq!(states(plan.steps()), "xn-");
    let mut plan = after(&[(PLAN, items("xxn"))]);
    plan.turn_ended();
    assert_eq!(states(plan.steps()), "xxx");
}

#[test]
fn todo_write_gives_the_whole_list_and_the_app_does_not_check_it_off() {
    let todos = json!({"todos": [
        {"content": " Read ", "status": "completed", "activeForm": "Reading"},
        {"content": "Write", "status": "in_progress"},
        {"content": "", "status": "pending"},
    ]});
    let mut plan = after(&[(TODOS, todos)]);
    plan.apply(Call::WrapUp);
    plan.turn_ended();
    assert_eq!(states(plan.steps()), "xn");
    assert_eq!(plan.steps().unwrap()[0].text, "Read");
    let none = after(&[(PLAN, items("n-")), (TODOS, json!({"todos": []}))]);
    assert_eq!(none.steps(), None);
}

#[test]
fn tasks_are_made_and_changed_by_their_id() {
    let make = |id: &str, text: &str| {
        let result = json!({"task": {"id": id, "subject": text}});
        made(&format!("{{\"type\":\"user\",\"toolUseResult\":{result}}}")).expect("a task")
    };
    let change = |plan: &mut Plan, input: Value| {
        for call in call(TASK_UPDATE, &input) {
            plan.apply(call);
        }
    };
    let mut plan = Plan::default();
    assert!(plan.apply(make("1", "Read")), "a new list");
    assert!(!plan.apply(make("2", "Write")));
    plan.apply(make("3", "Test"));
    change(&mut plan, json!({"taskId": "1", "status": "completed"}));
    change(&mut plan, json!({"task_id": 2, "status": "in_progress"}));
    change(&mut plan, json!({"taskId": "9", "status": "completed"}));
    assert_eq!(states(plan.steps()), "xn-");
    change(&mut plan, json!({"taskId": "3", "status": "deleted"}));
    change(
        &mut plan,
        json!({"taskId": "2", "subject": "Write it", "status": "completed"}),
    );
    assert_eq!(states(plan.steps()), "xx");
    assert_eq!(plan.steps().unwrap()[1].text, "Write it");
    assert!(plan.apply(make("4", "Next work")), "the old list was done");
    assert_eq!(states(plan.steps()), "-");
}

#[test]
fn a_task_that_was_only_read_is_not_made() {
    let read =
        "{\"toolUseResult\":{\"task\":{\"id\":\"1\",\"subject\":\"Read\",\"status\":\"pending\"}}}";
    assert_eq!(made(read), None);
}
