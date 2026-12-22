//! The tests of which chats "Only open windows" lists, the header's counts,
//! the "Add a chat…" line and the palette's Shift+Enter.

use std::collections::{BTreeMap, BTreeSet};

use crate::core::claude_sessions::Age;
use crate::plugins::claude_deck::find::palette::{self, Searched};
use crate::plugins::claude_deck::keep::{KEEP, STOP};
use crate::plugins::claude_deck::model::{lines, Archived, Chat, Line, Mark, View, DAY_MS};
use crate::plugins::claude_deck::select;
use crate::plugins::claude_deck::store::Saved;
use crate::search::Action;

use super::*;

const NOW: u64 = 100 * DAY_MS;
const MIN: u64 = 60_000;

fn chat(id: &str, minutes_ago: u64) -> Chat {
    Chat {
        id: id.into(),
        title: format!("Chat {id}"),
        folder: Some(r"E:\code\app".into()),
        branch: None,
        model: None,
        parent: None,
        created: 1,
        mark: Mark::Idle(Age::Fresh),
        since: Some(NOW - minutes_ago * MIN),
        jobs: 0,
        window: None,
        text: None,
        full: None,
        fork: None,
        terminal: None,
        news: false,
        job_on: None,
        context: None,
        away: None,
    }
}

fn kept(ids: &[&str]) -> BTreeMap<String, String> {
    ids.iter()
        .map(|id| (id.to_string(), format!("Chat {id}")))
        .collect()
}

/// The five kinds: with a window, kept, asks you, needs approval, other.
fn five() -> Vec<Chat> {
    let mut open = chat("open", 1);
    open.window = Some(7.into());
    let mut asks = chat("asks", 3);
    asks.mark = Mark::AsksYou;
    let mut approve = chat("approve", 4);
    approve.mark = Mark::NeedsApproval;
    vec![open, chat("kept", 2), asks, approve, chat("other", 5)]
}

fn only_open(saved: Saved, add_open: bool) -> View {
    View {
        only_open: true,
        add_open,
        saved,
        ..View::default()
    }
}

/// The lines as short words, as in the other tests: "+ n" is the Add line,
/// "A id" a chat under it.
fn shape(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Group(g) => format!("G {}", g.chats),
            Line::Chat(c) if c.adding => format!("A {}", c.chat.id),
            Line::Chat(c) => format!("C {}", c.chat.id),
            Line::Cold(c) => format!("~ {}", c.chats),
            Line::Hidden(h) => format!("H {}", h.chats),
            Line::Add(a) => format!("+ {}", a.chats),
        })
        .collect()
}

#[test]
fn only_open_windows_lists_open_kept_and_waiting_chats() {
    let chats = five();
    let rule = |at: usize, kept: bool| listed(&chats[at], true, kept);
    assert!(rule(0, false), "its own window");
    assert!(rule(1, true), "kept");
    assert!(!rule(1, false), "the same chat, not kept");
    assert!(rule(2, false), "asks you");
    assert!(rule(3, false), "needs approval");
    assert!(!rule(4, false), "other");
    let mut done = chat("done", 1);
    done.mark = Mark::DoneNotSeen;
    assert!(!listed(&done, true, false), "Done is answered: it leaves");
    assert!(
        chats.iter().all(|chat| listed(chat, false, false)),
        "with the setting off every chat is listed"
    );
}

#[test]
fn the_counts_and_the_waiting_count_follow_the_same_rule() {
    let mut chats = five();
    chats[1].mark = Mark::Working;
    chats[4].mark = Mark::Working;
    let none = BTreeMap::new();
    assert_eq!(
        counts(&chats, true, &kept(&["kept"])),
        vec![
            (Mark::NeedsApproval, 1),
            (Mark::AsksYou, 1),
            (Mark::Working, 1)
        ]
    );
    assert_eq!(
        counts(&chats, true, &none),
        vec![(Mark::NeedsApproval, 1), (Mark::AsksYou, 1)]
    );
    assert_eq!(
        counts(&chats, false, &none),
        vec![
            (Mark::NeedsApproval, 1),
            (Mark::AsksYou, 1),
            (Mark::Working, 2)
        ]
    );
    assert_eq!(select::waiting(&chats, true, &none), 2);
}

#[test]
fn the_add_line_lists_the_chats_not_shown_newest_first() {
    let mut chats = five();
    chats.push(chat("newer", 0));
    chats.push(chat("hid", 1));
    let mut terminal = chat("term", 1);
    terminal.terminal = Some("home2".into());
    chats.push(terminal);
    let saved = Saved {
        kept: kept(&["kept"]),
        hidden: BTreeSet::from(["hid".to_string()]),
        ..Saved::default()
    };
    let folded = lines(
        &chats,
        &Archived::new(),
        &only_open(saved.clone(), false),
        NOW,
    );
    let shape_folded = shape(&folded);
    assert_eq!(
        &shape_folded[shape_folded.len() - 2..],
        ["+ 2", "H 1"],
        "right before the hidden chats' line; not the hidden chat, not the terminal fork"
    );
    let open = lines(&chats, &Archived::new(), &only_open(saved, true), NOW);
    let shape_open = shape(&open);
    let at = shape_open.iter().position(|line| line == "+ 2").unwrap();
    assert_eq!(&shape_open[at..at + 3], ["+ 2", "A newer", "A other"]);
    for id in ["open", "kept", "asks", "approve"] {
        assert!(shape_open.contains(&format!("C {id}")), "{id} is listed");
    }
    let Line::Add(add) = &open[at] else {
        panic!("the Add line")
    };
    assert_eq!(add.label(), "Add a chat\u{2026} (2 not shown)");
}

#[test]
fn no_add_line_while_the_setting_is_off_or_every_chat_shows() {
    let off = View {
        add_open: true,
        ..View::default()
    };
    let all = lines(&five(), &Archived::new(), &off, NOW);
    assert!(!shape(&all).iter().any(|line| line.starts_with('+')));
    let shown: Vec<Chat> = five().into_iter().take(4).collect();
    let saved = Saved {
        kept: kept(&["kept"]),
        ..Saved::default()
    };
    let none_left = lines(&shown, &Archived::new(), &only_open(saved, true), NOW);
    assert!(!shape(&none_left).iter().any(|line| line.starts_with('+')));
}

#[test]
fn a_listed_chat_above_a_shown_fork_is_not_offered() {
    let mut fork = chat("fork", 1);
    fork.parent = Some("top".into());
    fork.window = Some(3.into());
    let chats = vec![chat("top", 9), fork];
    let got = lines(
        &chats,
        &Archived::new(),
        &only_open(Saved::default(), true),
        NOW,
    );
    assert!(!shape(&got).iter().any(|line| line.starts_with('+')));
}

#[test]
fn the_no_window_sign_marks_only_listed_pc_chats_without_a_window() {
    let chats = five();
    let saved = Saved {
        kept: kept(&["kept"]),
        ..Saved::default()
    };
    let got = lines(
        &chats,
        &Archived::new(),
        &only_open(saved.clone(), true),
        NOW,
    );
    let sign = |id: &str, adding: bool| {
        got.iter().find_map(|line| match line {
            Line::Chat(c) if c.chat.id == id && c.adding == adding => Some(c.no_window),
            _ => None,
        })
    };
    assert_eq!(sign("open", false), Some(false));
    assert_eq!(sign("kept", false), Some(true));
    assert_eq!(sign("asks", false), Some(true));
    assert_eq!(sign("approve", false), Some(true));
    assert_eq!(sign("other", true), Some(false), "a row under the Add line");
    let off = View {
        saved,
        ..View::default()
    };
    let all = lines(&chats, &Archived::new(), &off, NOW);
    assert!(all
        .iter()
        .all(|line| !matches!(line, Line::Chat(c) if c.no_window)));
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
            provider: crate::plugins::claude_deck::ID.to_string(),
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
    let mut terminal = chat("term", 1);
    terminal.terminal = Some("home2".into());
    let chats = vec![chat("a", 1), chat("b", 2), terminal];
    let view = View {
        saved: Saved {
            kept: kept(&["a"]),
            ..Saved::default()
        },
        ..View::default()
    };
    let found = palette::searched(&lines(&chats, &Archived::new(), &view, NOW));
    let of = |id: &str| found.iter().find(|chat| chat.id == id).unwrap();
    assert!(of("a").kept && of("a").can_keep);
    assert!(!of("b").kept && of("b").can_keep);
    assert!(!of("term").can_keep);
}
