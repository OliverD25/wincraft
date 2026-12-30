//! The waiting count of "Only open windows", and Shift+Enter in the
//! palette, which keeps a chat. The rule itself is tested in
//! `deck_engine::list::listed`.

use std::collections::BTreeMap;

use super::*;
use deck_engine::view::search;

use crate::plugins::fleet::find::palette::{self, Searched};
use crate::plugins::fleet::keep::{KEEP, STOP};
use crate::search::Action;

fn kept(ids: &[&str]) -> BTreeMap<String, String> {
    ids.iter()
        .map(|id| (id.to_string(), format!("Chat {id}")))
        .collect()
}

/// The five kinds: with a window, kept, asks you, needs approval, other.
fn five() -> Vec<Chat> {
    let mut open = chat("open", Some(r"E:\code\app"), 1);
    open.window = Some(7.into());
    let mut asks = chat("asks", Some(r"E:\code\app"), 3);
    asks.mark = Mark::AsksYou;
    let mut approve = chat("approve", Some(r"E:\code\app"), 4);
    approve.mark = Mark::NeedsApproval;
    vec![
        open,
        chat("kept", Some(r"E:\code\app"), 2),
        asks,
        approve,
        chat("other", Some(r"E:\code\app"), 5),
    ]
}

#[test]
fn the_waiting_count_follows_the_lists_rule() {
    let mut chats = five();
    chats[1].mark = Mark::Working;
    let settings = crate::plugins::fleet::Settings {
        only_open: true,
        ..Default::default()
    };
    let deck = super::deck::Deck::new(chats, settings);
    assert_eq!(crate::plugins::fleet::inbox::count(&deck.state), 2);
}

fn searched(kept: bool, can_keep: bool) -> Searched {
    Searched {
        icon: None,
        id: "local_a".into(),
        title: "A chat".into(),
        note: None,
        project: None,
        group: "app".into(),
        mark: Mark::Idle(Age::Fresh),
        since: None,
        window: None,
        away: None,
        kept,
        can_keep,
        server: None,
    }
}

#[test]
fn shift_enter_in_the_palette_keeps_or_stops_keeping() {
    let keep = palette::row(&searched(false, true), 1, NOW).shift_enter;
    let keep = keep.expect("a chat that can be kept");
    assert_eq!(keep.label, KEEP);
    assert_eq!(
        keep.action,
        Action::Provider {
            provider: crate::plugins::fleet::ID.to_string(),
            command: "keep:local_a".into(),
        }
    );
    let stop = palette::row(&searched(true, true), 1, NOW).shift_enter;
    assert_eq!(stop.expect("a kept chat").label, STOP);
    assert!(
        palette::row(&searched(false, false), 1, NOW)
            .shift_enter
            .is_none(),
        "a fork in a terminal cannot be kept"
    );
}

#[test]
fn the_palette_knows_which_chats_are_kept_and_can_be_kept() {
    let mut terminal = chat("term", Some(r"E:\code\app"), 1);
    terminal.terminal = Some("home2".into());
    let chats = vec![
        chat("a", Some(r"E:\code\app"), 1),
        chat("b", Some(r"E:\code\app"), 2),
        terminal,
    ];
    let view = View {
        saved: Saved {
            kept: kept(&["a"]),
            ..Saved::default()
        },
        ..View::default()
    };
    let found = search::searched(&lines(&chats, &Archived::new(), &view, NOW));
    let of = |id: &str| found.iter().find(|chat| chat.id == id).unwrap();
    assert!(of("a").kept && of("a").can_keep);
    assert!(!of("b").kept && of("b").can_keep);
    assert!(!of("term").can_keep);
}
