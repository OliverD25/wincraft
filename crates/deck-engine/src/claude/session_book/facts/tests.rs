use serde_json::json;

use super::*;
use crate::claude::session_book::made::{self, states, utc, DAY, HOUR, MIDNIGHT, MIN};

const TEN: u64 = MIDNIGHT + 10 * HOUR;

fn read(lines: &[String]) -> Facts {
    let mut facts = Facts::default();
    let mut offset = 0;
    for line in lines {
        facts.line(line, offset, &utc);
        offset += line.len() as u64;
    }
    facts
}

#[test]
fn the_users_messages_are_counted_by_day() {
    let facts = read(&[
        "{\"type\":\"mode\",\"mode\":\"normal\"}\n".to_string(),
        made::typed(TEN - DAY, "Yesterday"),
        made::said(TEN - DAY + MIN),
        made::typed(TEN, "Today"),
        made::note(TEN + MIN),
        made::typed(TEN + 2 * MIN, "And this"),
    ]);
    assert_eq!(facts.started_ms, Some(TEN - DAY));
    assert_eq!(facts.messages_on(20_000), 2);
    assert_eq!(facts.messages_on(19_999), 1);
    assert_eq!(facts.messages_on(19_998), 0);
}

#[test]
fn a_part_of_the_file_written_again_changes_nothing() {
    let summary = made::user(TEN + 3 * MIN, json!("So far"), "\"isCompactSummary\":true,");
    let first = [
        made::typed(TEN, "Go"),
        made::list(TEN + MIN, "n---"),
        made::plan(TEN + 2 * MIN, json!({"advance": true})),
        summary,
        made::typed(TEN + 20 * MIN, "More"),
        made::plan(TEN + 21 * MIN, json!({"advance": true})),
    ];
    let once = read(&first);
    let mut again = first.to_vec();
    again.extend_from_slice(&first[..4]);
    let twice = read(&again);
    assert_eq!(states(twice.plan()), "xxn-");
    assert_eq!((twice.compactions, twice.messages_on(20_000)), (1, 2));
    assert_eq!(twice, once);
}

#[test]
fn the_plan_ends_with_its_turn_and_stays_through_the_next_message() {
    let mut lines = vec![
        made::typed(TEN, "Go"),
        made::list(TEN + MIN, "xn"),
        made::said(TEN + 2 * MIN),
    ];
    assert_eq!(states(read(&lines).plan()), "xx");
    lines.push(made::typed(TEN + 3 * MIN, "Something else"));
    assert_eq!(states(read(&lines).plan()), "xx");
}

#[test]
fn a_failed_turn_leaves_the_plan_as_it_was() {
    let failed = made::said(TEN + 2 * MIN);
    let failed = failed.replace("\"uuid\":", "\"isApiErrorMessage\":true,\"uuid\":");
    let facts = read(&[made::list(TEN + MIN, "xn"), failed]);
    assert_eq!(states(facts.plan()), "xn");
}

#[test]
fn saved_facts_hold_no_text_and_know_where_the_plan_starts() {
    let go = made::typed(TEN, "Secret words");
    let facts = read(&[
        go.clone(),
        made::list(TEN + MIN, "n-"),
        made::plan(TEN + 2 * MIN, json!({"advance": true})),
    ]);
    assert_eq!(facts.plan_from, Some(go.len() as u64));
    let saved = serde_json::to_string(&facts).unwrap();
    assert!(
        !saved.contains("Secret") && !saved.contains("Step"),
        "{saved}"
    );
    let back: Facts = serde_json::from_str(&saved).unwrap();
    assert!(back.lacks_plan() && !facts.lacks_plan());
    assert_eq!(back.plan(), None);
}
