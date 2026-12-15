//! The tests of the "Recently handled" part as plain data.

use super::*;

fn ids(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

/// A look where every chat is listed and none is hidden.
fn look(handled: &mut Handled, waiting: &[&str]) {
    handled.update(&ids(waiting), |_| true, |_| false);
}

#[test]
fn a_chat_that_leaves_the_waiting_part_comes_first() {
    let mut handled = Handled::default();
    look(&mut handled, &["a", "b", "c"]);
    assert!(handled.ids().is_empty(), "the first look only remembers");
    look(&mut handled, &["a", "c"]);
    assert_eq!(handled.ids(), ids(&["b"]));
    look(&mut handled, &["c"]);
    assert_eq!(handled.ids(), ids(&["a", "b"]), "newest left first");
    look(&mut handled, &["c"]);
    assert_eq!(
        handled.ids(),
        ids(&["a", "b"]),
        "the same look changes nothing"
    );
}

#[test]
fn several_that_leave_at_once_keep_the_waiting_order() {
    let mut handled = Handled::default();
    look(&mut handled, &["x"]);
    look(&mut handled, &[]);
    look(&mut handled, &["a", "b"]);
    look(&mut handled, &[]);
    assert_eq!(handled.ids(), ids(&["a", "b", "x"]));
}

#[test]
fn it_keeps_ten_and_the_oldest_drops_off() {
    let mut handled = Handled::default();
    for n in 0..=MOST {
        let id = format!("c{n}");
        handled.update(&[id], |_| true, |_| false);
        handled.update(&[], |_| true, |_| false);
    }
    assert_eq!(handled.ids().len(), MOST);
    assert_eq!(handled.ids()[0], format!("c{MOST}"), "the newest first");
    assert!(
        !handled.ids().contains(&"c0".to_string()),
        "the oldest dropped off"
    );
}

#[test]
fn a_chat_that_waits_again_leaves_the_part_and_comes_back_on_top() {
    let mut handled = Handled::default();
    look(&mut handled, &["a", "b"]);
    look(&mut handled, &[]);
    assert_eq!(handled.ids(), ids(&["a", "b"]));
    look(&mut handled, &["b"]);
    assert_eq!(handled.ids(), ids(&["a"]), "never in both parts");
    look(&mut handled, &[]);
    assert_eq!(handled.ids(), ids(&["b", "a"]));
}

#[test]
fn hidden_and_unlisted_chats_never_come_in() {
    let mut handled = Handled::default();
    look(&mut handled, &["hid", "gone", "ok"]);
    handled.update(&[], |id| id != "gone", |id| id == "hid");
    assert_eq!(handled.ids(), ids(&["ok"]));
    handled.update(&[], |_| true, |id| id == "ok");
    assert!(handled.ids().is_empty(), "a chat hidden later leaves");
}

#[test]
fn a_chat_not_listed_for_a_while_stays() {
    let mut handled = Handled::default();
    look(&mut handled, &["a"]);
    look(&mut handled, &[]);
    handled.update(&[], |_| false, |_| false);
    assert_eq!(handled.ids(), ids(&["a"]), "a server that is read again");
}

#[test]
fn removing_by_hand_takes_out_only_that_chat() {
    let mut handled = Handled::default();
    look(&mut handled, &["a", "b"]);
    look(&mut handled, &[]);
    assert!(handled.remove("a"));
    assert!(!handled.remove("a"), "it is gone already");
    assert_eq!(handled.ids(), ids(&["b"]));
    look(&mut handled, &[]);
    assert_eq!(
        handled.ids(),
        ids(&["b"]),
        "it does not come back by itself"
    );
}

#[test]
fn the_part_comes_last_for_the_keys() {
    let mut picks = ids(&["w1", "h1", "w2", "s1", "h2"]);
    last(&mut picks, &ids(&["h2", "gone", "h1"]));
    assert_eq!(picks, ids(&["w1", "w2", "s1", "h2", "h1"]));
}

#[test]
fn after_a_removal_the_next_row_is_picked_else_the_one_above() {
    let order = ids(&["a", "b", "c"]);
    assert_eq!(neighbour(&order, &"b".to_string()), Some("c".to_string()));
    assert_eq!(neighbour(&order, &"c".to_string()), Some("b".to_string()));
    assert_eq!(neighbour(&ids(&["a"]), &"a".to_string()), None);
    assert_eq!(neighbour(&order, &"x".to_string()), None);
}
