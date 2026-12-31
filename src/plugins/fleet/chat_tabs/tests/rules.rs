//! The rules without a window.

use super::super::memory::REOPENS;
use super::super::rules::{dropped_at, reveal, widths, Many, Of, Row, MOST, MOST_PINNED};
use crate::plugins::fleet::page::Page;

fn chat(id: &str) -> Of {
    Of::Chat(id.to_string())
}

fn names(row: &Row) -> String {
    let names = row.all().map(|tab| {
        let (Of::Chat(id) | Of::Space(id)) = &tab.of;
        let after = if row.is_preview(tab.slot) { "?" } else { "" };
        format!("{id}{after}")
    });
    names.collect::<Vec<_>>().join(" ")
}

fn picked(row: &Row) -> Option<&Of> {
    row.picked().map(|tab| &tab.of)
}

/// These chats opened and picked one after another.
fn with(ids: &[&str]) -> Row {
    let mut row = Row::default();
    for id in ids {
        let slot = row.open(chat(id), Page::Stats);
        row.pick(slot);
    }
    row
}

fn slot(row: &Row, id: &str) -> u64 {
    row.find(&chat(id)).expect(id)
}

fn used(row: &Row) -> Vec<String> {
    let of = |slot: &u64| match &row.get(*slot).expect("a tab").of {
        Of::Chat(id) | Of::Space(id) => id.clone(),
    };
    row.round().iter().map(of).collect()
}

#[test]
fn the_next_preview_takes_the_place_of_the_last() {
    let mut row = with(&["a"]);
    assert!(!row.show(chat("b"), Page::Tasks), "it came from a kept tab");
    let first = slot(&row, "b");
    assert!(row.show(chat("c"), Page::Tasks), "the preview went on");
    assert_eq!(names(&row), "a c?");
    assert_eq!(slot(&row, "c"), first, "it is the same tab");
    assert_eq!(picked(&row), Some(&chat("c")));
    assert_eq!(row.picked().unwrap().place.page, Page::Tasks);
}

#[test]
fn a_kept_preview_stays_and_the_next_one_is_a_new_tab() {
    let mut row = Row::default();
    row.show(chat("a"), Page::Stats);
    assert!(row.keep(slot(&row, "a")));
    assert!(!row.keep(slot(&row, "a")), "it is kept");
    row.show(chat("b"), Page::Stats);
    assert_eq!(names(&row), "a b?");
    row.show(Of::Space("project".into()), Page::Stats);
    let space = row.picked().unwrap().slot;
    assert!(!row.keep(space), "a project cannot stay");
    assert_eq!(names(&row), "a project?");
}

#[test]
fn a_chat_opens_once_and_a_new_tab_is_not_picked() {
    let mut row = with(&["a", "b"]);
    row.open(chat("c"), Page::Stats);
    row.open(chat("a"), Page::Stats);
    assert_eq!(names(&row), "a b c");
    assert_eq!(picked(&row), Some(&chat("b")));
    row.show(chat("d"), Page::Stats);
    row.open(chat("d"), Page::Stats);
    assert_eq!(names(&row), "a b c d", "the preview stays then");
    assert_eq!(used(&row), ["d", "b", "a", "c"]);
}

#[test]
fn closing_forgets_the_use_and_opening_again_brings_the_place_back() {
    let mut row = with(&["a", "b", "c"]);
    let b = slot(&row, "b");
    row.get_mut(b).unwrap().place.page = Page::Roadmap;
    row.close(b);
    assert_eq!(picked(&row), Some(&chat("c")));
    row.close(slot(&row, "c"));
    assert_eq!((names(&row).as_str(), picked(&row)), ("a", None));
    assert_eq!(used(&row), ["a"]);
    let c = row.reopen(|_| true).unwrap();
    assert_eq!(row.get(c).unwrap().of, chat("c"));
    let b = row.reopen(|_| true).unwrap();
    assert_eq!(names(&row), "a b c", "each is where it was");
    assert_eq!(row.get(b).unwrap().place.page, Page::Roadmap);
    assert_eq!(row.reopen(|_| true), None);
}

#[test]
fn opening_again_leaves_out_what_is_gone_or_open() {
    let mut row = with(&["a", "b", "c", "d"]);
    for id in ["a", "b", "c"] {
        row.close(slot(&row, id));
    }
    row.open(chat("c"), Page::Stats);
    let back = row.reopen(|id| id != "b");
    assert_eq!(back, row.find(&chat("a")));
    assert_eq!(names(&row), "a d c");

    let mut row = with(&["a"]);
    row.close(slot(&row, "a"));
    row.show(chat("a"), Page::Stats);
    row.reopen(|_| true);
    assert_eq!(names(&row), "a", "its preview stays now");
}

#[test]
fn only_the_last_twenty_closed_tabs_come_back() {
    let ids: Vec<String> = (0..25).map(|at| format!("c{at}")).collect();
    let mut row = Row::default();
    for id in &ids {
        let slot = row.open(chat(id), Page::Stats);
        row.close(slot);
    }
    let mut back = 0;
    while row.reopen(|_| true).is_some() {
        back += 1;
    }
    assert_eq!(back, REOPENS);
    assert!(row.find(&chat("c4")).is_none());
    assert!(row.find(&chat("c5")).is_some());
}

#[test]
fn a_pinned_tab_stands_first_and_the_menu_lines_leave_it() {
    let mut row = with(&["a", "b", "c", "d"]);
    assert!(row.pin(slot(&row, "c")) && row.pin(slot(&row, "b")));
    assert_eq!(names(&row), "c b a d");
    row.move_to(slot(&row, "c"), 9);
    assert_eq!(names(&row), "b c a d", "among the pinned ones");
    row.move_to(slot(&row, "d"), 0);
    assert_eq!(names(&row), "b c d a", "after the pinned ones");
    let ids = |row: &Row, many| {
        let closed = row.many(slot(row, "d"), many);
        closed
            .iter()
            .map(|one| names_of(row, *one))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&row, Many::All), ["d", "a"]);
    assert_eq!(ids(&row, Many::Others), ["a"]);
    row.close(slot(&row, "b"));
    row.reopen(|_| true);
    assert_eq!(names(&row), "b c d a", "it is pinned again");
    assert!(row.unpin(slot(&row, "b")));
    assert_eq!(names(&row), "c b d a");

    row.show(chat("e"), Page::Stats);
    assert!(row.pin(slot(&row, "e")), "the preview stays then");
    assert_eq!(names(&row), "c e b d a");
    row.show(Of::Space("project".into()), Page::Stats);
    let space = row.picked().unwrap().slot;
    assert!(!row.pin(space), "a project cannot stay");
}

fn names_of(row: &Row, slot: u64) -> String {
    match &row.get(slot).expect("a tab").of {
        Of::Chat(id) | Of::Space(id) => id.clone(),
    }
}

#[test]
fn the_limit_never_takes_a_pinned_tab_and_the_preview_has_room() {
    let ids: Vec<String> = (0..MOST).map(|at| format!("c{at}")).collect();
    let mut row = with(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    for id in &ids {
        let pinned = row.pin(slot(&row, id));
        assert_eq!(pinned, id != ids.last().unwrap(), "{id}");
    }
    assert_eq!(
        row.kept().iter().filter(|tab| tab.pinned).count(),
        MOST_PINNED
    );
    row.show(chat("look"), Page::Stats);
    assert_eq!(row.count(), MOST);
    assert!(row.find(&chat("c19")).is_none(), "the one with no pin");
    let new = row.open(chat("new"), Page::Stats);
    assert_eq!(row.count(), MOST);
    assert!(row.get(new).is_some() && row.find(&chat("c0")).is_some());
}

#[test]
fn one_tab_too_many_closes_the_one_not_used_for_longest() {
    let ids: Vec<String> = (0..MOST).map(|at| format!("c{at}")).collect();
    let mut row = with(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    row.pick(slot(&row, "c0"));
    let new = row.open(chat("new"), Page::Stats);
    assert_eq!(row.count(), MOST);
    assert!(row.find(&chat("c1")).is_none(), "used the longest ago");
    assert!(row.get(new).is_some());
    row.show(chat("look"), Page::Stats);
    assert_eq!(row.count(), MOST, "the preview counts");
    assert!(row.get(new).is_none(), "it was never used");
    row.show(chat("look more"), Page::Stats);
    assert_eq!(row.count(), MOST, "in its place none closes");
    assert!(row.can_reopen());
}

#[test]
fn a_gone_chat_never_comes_back() {
    let mut row = with(&["a", "b"]);
    row.drop_gone(slot(&row, "b"));
    assert_eq!((names(&row).as_str(), picked(&row)), ("a", None));
    assert_eq!(row.reopen(|_| true), None);
}

#[test]
fn the_menu_lines_close_these() {
    let mut row = with(&["a", "b", "c"]);
    row.show(chat("d"), Page::Stats);
    let of = |many| {
        let closed = row.many(slot(&row, "b"), many);
        let ids = closed.iter().map(|slot| match &row.get(*slot).unwrap().of {
            Of::Chat(id) | Of::Space(id) => id.as_str(),
        });
        ids.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(of(Many::Others), "a c d");
    assert_eq!(of(Many::Right), "c d");
    assert_eq!(of(Many::All), "a b c d");
}

#[test]
fn a_tab_moves_and_the_preview_stays_last() {
    let mut row = with(&["a", "b", "c"]);
    row.show(chat("d"), Page::Stats);
    row.move_to(slot(&row, "a"), 1);
    assert_eq!(names(&row), "b a c d?");
    row.move_to(slot(&row, "b"), 99);
    assert_eq!(names(&row), "a c b d?");
    row.step(slot(&row, "a"), false);
    assert_eq!(names(&row), "a c b d?");
    row.step(slot(&row, "a"), true);
    assert_eq!(names(&row), "c a b d?");
    row.move_to(slot(&row, "d"), 0);
    assert_eq!(names(&row), "c a b d?");
}

#[test]
fn the_tabs_share_the_room_and_no_one_gets_less_than_the_least() {
    assert_eq!(widths(&[100.0, 230.0], 120.0, 400.0), [100.0, 230.0]);
    // 100 has what it wants; the others share the 300 that are left.
    let shared = widths(&[100.0, 230.0, 200.0], 120.0, 400.0);
    assert_eq!(shared, [100.0, 150.0, 150.0]);
    assert_eq!(widths(&[230.0; 6], 120.0, 500.0), [120.0; 6], "it scrolls");
    assert!(widths(&[], 120.0, 500.0).is_empty());
}

#[test]
fn the_row_scrolls_no_more_than_it_must() {
    assert_eq!(reveal(0.0, (120.0, 240.0), 500.0), 0.0);
    assert_eq!(reveal(0.0, (480.0, 600.0), 500.0), 100.0);
    assert_eq!(reveal(300.0, (120.0, 240.0), 500.0), 120.0);
}

#[test]
fn a_dragged_tab_goes_past_the_middle_of_the_others() {
    let others = [100.0, 200.0];
    let at = |x| dropped_at(&others, x);
    assert_eq!([at(-5.0), at(49.0), at(51.0)], [0, 0, 1]);
    assert_eq!([at(199.0), at(201.0), at(900.0)], [1, 2, 2]);
}
