//! Which chats "Only open windows" lists, the header's counts and the
//! "Add a chat…" line.

use super::*;
use crate::list::listed::{counts, in_list, listed};

fn quiet(id: &str, minutes_ago: u64) -> Chat {
    Chat {
        since: Some(NOW - minutes_ago * MIN),
        ..chat(id, Some(r"E:\code\app"), 1)
    }
}

fn keeps(ids: &[&str]) -> Saved {
    Saved {
        kept: kept(ids),
        ..Saved::default()
    }
}

fn kept(ids: &[&str]) -> BTreeMap<String, String> {
    ids.iter()
        .map(|id| (id.to_string(), format!("Chat {id}")))
        .collect()
}

/// The five kinds: with a window, kept, asks you, needs approval, other.
fn five() -> Vec<Chat> {
    let mut open = quiet("open", 1);
    open.window = Some(7.into());
    let mut asks = quiet("asks", 3);
    asks.mark = Mark::AsksYou;
    let mut approve = quiet("approve", 4);
    approve.mark = Mark::NeedsApproval;
    vec![open, quiet("kept", 2), asks, approve, quiet("other", 5)]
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
fn words(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Group(g) => format!("G {}", g.chats),
            Line::Chat(c) if c.adding => format!("A {}", c.chat.id),
            Line::Chat(c) => format!("C {}", c.chat.id),
            Line::Hidden(h) => format!("H {}", h.chats),
            Line::Add(a) => format!("+ {}", a.chats),
            Line::Space(s) => format!("P {}", s.name()),
            Line::HiddenSubs(h) => format!("> {}", h.chats),
            Line::Forgotten(f) => format!("? {}", f.chats),
            Line::Sub(s) => format!("- {}", s.line.chat.id),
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
    let mut done = quiet("done", 1);
    done.mark = Mark::DoneNotSeen;
    assert!(!listed(&done, true, false), "Done is answered: it leaves");
    assert!(
        chats.iter().all(|chat| listed(chat, false, false)),
        "with the setting off every chat is listed"
    );
}

#[test]
fn the_counts_follow_the_same_rule() {
    let mut chats = five();
    chats[1].mark = Mark::Working;
    chats[4].mark = Mark::Working;
    let none = Saved::default();
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(true, keeps(&["kept"])))),
        vec![
            (Mark::NeedsApproval, 1),
            (Mark::AsksYou, 1),
            (Mark::Working, 1)
        ]
    );
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(true, none.clone()))),
        vec![(Mark::NeedsApproval, 1), (Mark::AsksYou, 1)]
    );
    assert_eq!(
        counts(&chats, &in_list(&chats, &view_of(false, none))),
        vec![
            (Mark::NeedsApproval, 1),
            (Mark::AsksYou, 1),
            (Mark::Working, 2)
        ]
    );
}

#[test]
fn the_add_line_lists_the_chats_not_shown_newest_first() {
    let mut chats = five();
    chats.push(quiet("newer", 0));
    chats.push(quiet("hid", 1));
    let mut terminal = quiet("term", 1);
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
    let shape_folded = words(&folded);
    assert_eq!(
        &shape_folded[shape_folded.len() - 2..],
        ["+ 2", "H 1"],
        "right before the hidden chats' line; not the hidden chat, not the terminal fork"
    );
    let open = lines(&chats, &Archived::new(), &only_open(saved, true), NOW);
    let shape_open = words(&open);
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
    assert!(!words(&all).iter().any(|line| line.starts_with('+')));
    let shown: Vec<Chat> = five().into_iter().take(4).collect();
    let saved = Saved {
        kept: kept(&["kept"]),
        ..Saved::default()
    };
    let none_left = lines(&shown, &Archived::new(), &only_open(saved, true), NOW);
    assert!(!words(&none_left).iter().any(|line| line.starts_with('+')));
}

#[test]
fn a_listed_chat_above_a_shown_fork_is_not_offered() {
    let mut fork = quiet("fork", 1);
    fork.parent = Some("top".into());
    fork.window = Some(3.into());
    let chats = vec![quiet("top", 9), fork];
    let got = lines(
        &chats,
        &Archived::new(),
        &only_open(Saved::default(), true),
        NOW,
    );
    assert!(!words(&got).iter().any(|line| line.starts_with('+')));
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

#[test]
fn a_chat_that_stays_counts_as_one_with_a_window() {
    let chats = five();
    let view = View {
        stays: std::sync::Arc::new(["other".to_string()].into()),
        ..only_open(Saved::default(), false)
    };
    let shown = lines(&chats, &Archived::new(), &view, NOW);
    let words = words(&shown);
    assert!(words.contains(&"C other".to_string()), "{words:?}");
    assert!(words.contains(&"+ 1".to_string()), "{words:?}");
    let sign = |id: &str| {
        shown.iter().any(|line| match line {
            Line::Chat(line) => line.chat.id == *id && line.no_window,
            _ => false,
        })
    };
    assert!(!sign("other"), "its row looks as before");
    assert!(sign("asks"));
    let all = View {
        only_open: false,
        ..view
    };
    assert_eq!(lines(&chats, &Archived::new(), &all, NOW).len(), 6);
}
