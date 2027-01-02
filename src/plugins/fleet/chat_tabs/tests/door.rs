//! The tabs for agents, on the window's own state.

use super::super::door::{called, list, set, stand, Stand};
use super::*;
use crate::plugins::fleet::icons::cli::Known;

#[test]
fn an_agent_opens_a_tab_that_is_not_picked_and_closes_it() {
    let mut deck = scene();
    pick(&mut deck, "a1");
    deck.state.keyboard = true;
    assert_eq!(stand(&deck.state, "a1"), Stand::Preview);
    set(&mut deck.state, "b1", Stand::Open);
    let painted = deck.settle();
    assert_eq!(row(&deck), "b1 >a1?");
    assert!(deck.state.keyboard, "the keyboard stays");
    assert!(
        painted.commands.is_empty(),
        "nothing is asked of the window"
    );
    agree(&deck);
    let listed = list(&deck.state);
    let tab = &listed["tabs"][0];
    assert_eq!(
        (&tab["chat"], &tab["name"]),
        (&"b1".into(), &"Chat b1".into())
    );
    assert_eq!(
        (&tab["project"], &tab["page"]),
        (&"Beta".into(), &"stats".into())
    );
    assert_eq!(
        (&tab["preview"], &tab["picked"]),
        (&false.into(), &false.into())
    );

    set(&mut deck.state, "b1", Stand::Pinned);
    assert_eq!(stand(&deck.state, "b1"), Stand::Pinned);
    let listed = list(&deck.state);
    assert_eq!(listed["tabs"][0]["pinned"], true);
    set(&mut deck.state, "b1", Stand::Open);
    assert_eq!(stand(&deck.state, "b1"), Stand::Open);
    set(&mut deck.state, "h", Stand::Pinned);
    assert_eq!(stand(&deck.state, "h"), Stand::Pinned, "it had no tab");

    for id in ["b1", "a1", "h"] {
        set(&mut deck.state, id, Stand::Closed);
        deck.settle();
    }
    assert_eq!(row(&deck), "");
    agree(&deck);
    let listed = list(&deck.state);
    let closed = listed["closed"].as_array().unwrap();
    let closed: Vec<&str> = closed.iter().filter_map(|c| c["chat"].as_str()).collect();
    assert_eq!(closed, ["h", "a1", "b1"], "the newest first");
}

#[test]
fn a_chat_is_named_by_its_id_or_its_whole_name() {
    let known = |id: &str, title: &str| Known {
        id: id.into(),
        title: title.into(),
        is_sub: false,
        under_a_row: false,
    };
    let all = [known("1", "One"), known("2", "Two"), known("3", "two")];
    assert_eq!(called(&all, "3").unwrap().id, "3");
    assert_eq!(called(&all, " \"one\" ").unwrap().id, "1");
    assert!(called(&all, "two").unwrap_err().1.contains("2, 3"));
    assert!(called(&all, "On").unwrap_err().0.contains("no chat"));
}
