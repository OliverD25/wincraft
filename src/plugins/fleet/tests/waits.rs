//! The Waits for you tab: which chats it lists and in what order, its
//! count, its place among the tabs, and the tab drawn in a whole window.

use egui::{Key, Modifiers};

use super::deck::{sample, Deck};
use super::*;
use crate::plugins::fleet::edit;
use crate::plugins::fleet::model;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::servers::view::ServerLine;
use crate::plugins::fleet::waits::{self, build, server_chats};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

fn waiting(id: &str, folder: &str, mark: Mark, ago: u64) -> Chat {
    Chat {
        mark,
        since: Some(NOW - ago),
        ..chat(id, Some(folder), 10)
    }
}

/// Approve, two that ask, a done one, a fork that asks under a folded
/// parent, a hidden one that asks, and idle ones; all groups folded.
fn listed() -> (Vec<Chat>, View) {
    let alpha = r"E:\a\Alpha";
    let beta = r"E:\b\Beta";
    let mut fork_asks = waiting("fk", beta, Mark::AsksYou, 20 * MIN);
    fork_asks.parent = Some("parent".into());
    let chats = vec![
        waiting("q", alpha, Mark::AsksYou, 5 * MIN),
        waiting("p", alpha, Mark::NeedsApproval, MIN),
        waiting("d", beta, Mark::DoneNotSeen, 30 * MIN),
        chat("parent", Some(beta), 2),
        fork_asks,
        waiting("hid", beta, Mark::AsksYou, 50 * MIN),
        waiting("w", alpha, Mark::Working, 40 * MIN),
        chat("idle", Some(alpha), 3),
    ];
    let mut saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    edit::fold_all(&mut saved, true);
    saved.folded_chats.insert("parent".into());
    saved.hidden.insert("hid".into());
    let view = View {
        fold_cold: true,
        saved,
        cold_ms: DAY_MS,
        ..View::default()
    };
    (chats, view)
}

fn ids(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Chat(c) => format!("{} {}", c.chat.id, c.depth),
            _ => "not a chat".to_string(),
        })
        .collect()
}

#[test]
fn it_lists_the_waiting_chats_of_folded_groups_and_forks_but_not_hidden_ones() {
    let (chats, view) = listed();
    let folded = model::lines(&chats, &Default::default(), &view, NOW);
    assert!(
        !shape(&folded).iter().any(|line| line.starts_with("C ")),
        "the Chats tab shows no chat row: every group is folded: {:?}",
        shape(&folded)
    );
    let waits = build(&chats, &Default::default(), &view, NOW);
    assert_eq!(
        ids(&waits.lines),
        ["p 0", "fk 0", "q 0", "d 0"],
        "Approve, then Asks (oldest first), then Done; flat; no hidden, idle or working chat"
    );
    for line in waits.lines.iter() {
        let Line::Chat(c) = line else { continue };
        assert_eq!(c.fold, Fold::None);
        assert!(c.rails.is_empty());
    }
    assert!(waits.groups.contains_key("p") && waits.groups.contains_key("d"));
    assert!(
        !waits.groups.contains_key("fk"),
        "a fork has no Pin or Move to group on the Chats tab either"
    );
}

#[test]
fn it_ignores_only_open_windows_so_a_closed_chat_still_waits() {
    let (chats, mut view) = listed();
    view.only_open = true;
    assert!(chats.iter().all(|chat| chat.window.is_none()));
    let waits = build(&chats, &Default::default(), &view, NOW);
    assert_eq!(ids(&waits.lines), ["p 0", "fk 0", "q 0", "d 0"]);
}

fn row(id: &str, mark: Mark, hidden: bool) -> Line {
    Line::Chat(Box::new(ChatLine {
        chat: waiting(id, r"E:\a\Alpha", mark, MIN),
        stand_in: false,
        depth: 1,
        rails: vec![true],
        last: true,
        fold: Fold::None,
        favorite: true,
        badge: None,
        kept: false,
        hidden,
        adding: false,
        icon: Default::default(),
        no_window: false,
        note: Some("a note".into()),
    }))
}

#[test]
fn chats_under_the_cold_line_count_and_hidden_ones_do_not() {
    let all = vec![
        Line::Cold(ColdLine {
            chats: 1,
            days: (3, 3),
            open: false,
        }),
        row("cold", Mark::DoneNotSeen, false),
        Line::Hidden(HiddenLine {
            chats: 1,
            open: true,
        }),
        row("hidden", Mark::AsksYou, true),
    ];
    let waits = deck_engine::view::waits::of_lines(&all);
    assert_eq!(ids(&waits.lines), ["cold 0"]);
    let Line::Chat(c) = &waits.lines[0] else {
        panic!("a chat")
    };
    assert!(c.favorite && c.note.is_some(), "the saved flags stay");
    assert!(waits.groups.is_empty(), "no group under the cold line");
}

#[test]
fn server_chats_come_without_server_lines_in_the_same_order() {
    let server_chat = |id: &str, mark: Mark, ago: u64| ServerLine::Chat {
        chat: Box::new(waiting(id, "/home/rde/x", mark, ago)),
        server: "rdehome2".into(),
        greyed: false,
        pinned: false,
        hidden: false,
        kept: false,
    };
    let lines = vec![
        ServerLine::Server(0),
        server_chat("asks new", Mark::AsksYou, MIN),
        server_chat("asks old", Mark::AsksYou, 9 * MIN),
        ServerLine::Server(1),
        server_chat("approve", Mark::NeedsApproval, 2 * MIN),
    ];
    let order: Vec<String> = server_chats(lines)
        .iter()
        .map(|line| match line {
            ServerLine::Chat { chat, .. } => chat.id.to_string(),
            _ => "server".into(),
        })
        .collect();
    assert_eq!(order, ["approve", "asks old", "asks new"]);
}

#[test]
fn a_server_chat_names_its_server_beside_its_branch() {
    let mut chat = waiting("asks", "/home/rde/x", Mark::AsksYou, MIN);
    chat.branch = Some("main".into());
    let line = |chat: Chat, server: &str| ServerLine::Chat {
        chat: Box::new(chat),
        server: server.into(),
        greyed: false,
        pinned: false,
        hidden: false,
        kept: false,
    };
    let mut bare = waiting("bare", "/home/rde/y", Mark::AsksYou, 2 * MIN);
    bare.branch = None;
    let tags: Vec<[Option<String>; 2]> =
        server_chats(vec![line(chat, "rdehome2"), line(bare, "office1")])
            .iter()
            .map(|line| match line {
                ServerLine::Chat { chat, .. } => [chat.server.clone(), chat.branch.clone()],
                _ => [None, None],
            })
            .collect();
    assert_eq!(
        tags,
        [
            [Some("office1".to_string()), None],
            [Some("home2".to_string()), Some("main".to_string())]
        ]
    );
}

/// The badge on the tab: the words painted right after its name on the
/// strip.
fn badge(painted: &super::screen::Painted) -> Option<String> {
    let (_, name) = painted.rects.iter().find(|(t, _)| t == waits::TAB)?;
    painted
        .rects
        .iter()
        .filter(|(_, at)| (at.center().y - name.center().y).abs() < 2.0 && at.left() > name.right())
        .min_by(|a, b| a.1.left().total_cmp(&b.1.left()))
        .map(|(t, _)| t.clone())
}

fn ctrl_tab(deck: &mut Deck, shift: bool) {
    deck.key_with(
        Key::Tab,
        Modifiers {
            ctrl: true,
            command: true,
            shift,
            ..Modifiers::NONE
        },
    );
}

#[test]
fn the_tab_is_second_and_ctrl_tab_reaches_it_both_ways() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.settle();
    assert_eq!(deck.state.news.tab, Tab::Chats, "the window opens on Chats");
    ctrl_tab(&mut deck, false);
    assert_eq!(deck.state.news.tab, Tab::Waits);
    ctrl_tab(&mut deck, false);
    assert_eq!(deck.state.news.tab, Tab::Tasks);
    ctrl_tab(&mut deck, true);
    ctrl_tab(&mut deck, true);
    assert_eq!(deck.state.news.tab, Tab::Chats);
}

#[test]
fn the_tab_draws_the_waiting_chats_with_a_count_and_their_keys() {
    let mut deck = Deck::new(sample(), Settings::default());
    let painted = deck.settle();
    assert_eq!(badge(&painted).as_deref(), Some("1"), "one chat asks");
    deck.click(painted.at(waits::TAB));
    assert_eq!(deck.state.news.tab, Tab::Waits);
    let painted = deck.settle();
    assert!(painted.has("Chat a2"), "{:?}", painted.texts);
    assert!(!painted.has("Chat b1"), "a working chat is not listed");
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a2".into())));
    let before = deck.state.saved.clone();
    deck.key_with(
        Key::ArrowDown,
        Modifiers {
            alt: true,
            ..Modifiers::NONE
        },
    );
    assert_eq!(deck.state.saved, before, "Alt+Down moves nothing here");
    deck.key(Key::K);
    assert!(deck.state.saved.kept.contains_key("a2"), "K keeps the chat");
}

#[test]
fn with_nothing_waiting_the_tab_says_so_and_has_no_count() {
    let chats: Vec<Chat> = sample()
        .into_iter()
        .filter(|chat| chat.mark != Mark::AsksYou)
        .collect();
    let mut deck = Deck::new(chats, Settings::default());
    deck.state.news.tab = Tab::Waits;
    let painted = deck.settle();
    assert!(painted.has("Nothing waits for you."), "{:?}", painted.texts);
    assert!(painted.has("have a reply you have not opened show here."));
    assert_ne!(badge(&painted).as_deref(), Some("0"), "no badge at 0");
    assert!(
        badge(&painted).is_none_or(|next| next == crate::plugins::fleet::tasks::TAB),
        "the next words on the strip are the Tasks tab's"
    );
}
