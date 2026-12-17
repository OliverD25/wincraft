//! Favorite chats: the Favorites group, its numbers, the move from pins,
//! the menu, the keys, the drag spots, QuickJump's ask and the agent
//! commands.

use egui::{Key, Modifiers};

use super::deck::{sample, Deck};
use super::*;
use crate::core::agent_cli::{self, Cli};
use crate::core::agent_door;
use crate::core::quick_pins::Ask;
use crate::core::ui_bridge::HostRequest;
use crate::plugins::claude_deck::drop::{chat_spot, favorite_spot, kinds, step_chat, Placed};
use crate::plugins::claude_deck::favorites::cli::{self, Known, Verb};
use crate::plugins::claude_deck::favorites::{self, badge_of, Badge, Sync};
use crate::plugins::claude_deck::menu::{chat_items, favorites_items, with_quick, Item};
use crate::plugins::claude_deck::window::Pick;
use crate::plugins::claude_deck::Settings;

const WC: &str = r"E:\code\WinCraft";

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| id.to_string()).collect()
}

fn view(saved: Saved, favorites: &[&str]) -> View {
    View {
        saved,
        favorites: ids(favorites),
        ..View::default()
    }
}

fn family() -> Vec<Chat> {
    vec![
        chat("a", Some(WC), 1),
        fork("f", "a", 2),
        chat("b", Some(WC), 3),
        chat("c", Some(WC), 4),
    ]
}

fn badge(lines: &[Line], id: &str) -> Option<Badge> {
    chat_line(lines, id).badge
}

#[test]
fn a_favorite_shows_only_in_favorites_with_its_forks_and_its_number() {
    let chats = family();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let got = lines(
        &chats,
        &Archived::new(),
        &view(saved.clone(), &["c", "a"]),
        NOW,
    );
    assert_eq!(
        shape(&got),
        [
            "G Favorites 3",
            "C c 0",
            "C a 0",
            "C f 1",
            "G WinCraft 1",
            "C b 0"
        ]
    );
    assert_eq!(badge(&got, "c"), Some(Badge::Number(0)));
    assert_eq!(badge(&got, "a"), Some(Badge::Number(1)));
    assert_eq!(
        badge(&got, "f"),
        Some(Badge::Empty),
        "a fork keeps the place"
    );
    assert_eq!(badge(&got, "b"), None);
    assert!(chat_line(&got, "a").favorite && !chat_line(&got, "f").favorite);
    // The project group still holds it: that is where it goes back.
    assert!(saved.groups[0].chats.contains(&"a".to_string()));
    let back = lines(&chats, &Archived::new(), &view(saved.clone(), &["c"]), NOW);
    assert_eq!(
        shape(&back),
        [
            "G Favorites 1",
            "C c 0",
            "G WinCraft 3",
            "C a 0",
            "C f 1",
            "C b 0"
        ]
    );
    let folded = Saved {
        favorites_folded: true,
        ..saved
    };
    let got = lines(&chats, &Archived::new(), &view(folded, &["c", "a"]), NOW);
    assert_eq!(shape(&got), ["G Favorites 3", "G WinCraft 1", "C b 0"]);
}

#[test]
fn a_cold_favorite_stays_a_hidden_one_waits_and_a_gone_one_is_a_stand_in() {
    let chats = vec![chat("a", Some(WC), 1), cold("old", Some(WC), 5)];
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let cold_view = View {
        fold_cold: true,
        ..view(saved.clone(), &["old"])
    };
    let got = lines(&chats, &Archived::new(), &cold_view, NOW);
    assert_eq!(&shape(&got)[..2], ["G Favorites 1", "C old 0"]);
    let hidden = Saved {
        hidden: ["a".to_string()].into(),
        ..saved.clone()
    };
    let got = lines(&chats, &Archived::new(), &view(hidden, &["a"]), NOW);
    assert!(!shape(&got).contains(&"G Favorites 1".to_string()));
    let got = lines(&chats, &Archived::new(), &view(saved, &["zz", "a"]), NOW);
    assert_eq!(
        &shape(&got)[..3],
        ["G Favorites 2", "S Chat not found", "C a 0"]
    );
    assert_eq!(badge(&got, "a"), Some(Badge::Number(1)));
}

#[test]
fn numbers_follow_add_remove_and_reorder_and_the_eleventh_has_none() {
    let mut list = Vec::new();
    for id in ["a", "b", "c"] {
        assert!(favorites::add(&mut list, id));
    }
    assert!(!favorites::add(&mut list, "a"), "a favorite once");
    assert!(favorites::remove(&mut list, "b"));
    assert_eq!(list, ["a", "c"], "c moves up to number 2");
    assert!(favorites::move_to(&mut list, "c", 0));
    assert_eq!(list, ["c", "a"]);
    assert!(
        !favorites::step(&mut list, "c", true),
        "never out at the top"
    );
    assert!(!favorites::step(&mut list, "a", false), "nor at the bottom");
    assert!(favorites::step(&mut list, "c", false));
    assert_eq!(list, ["a", "c"]);
    assert_eq!(badge_of(0), Badge::Number(0));
    assert_eq!(badge_of(9), Badge::Number(9));
    assert_eq!(badge_of(10), Badge::Empty);
    let chats: Vec<Chat> = (0..11)
        .map(|n| chat(&format!("c{n}"), Some(WC), n))
        .collect();
    let all: Vec<String> = chats.iter().map(|c| c.id.clone()).collect();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let got = lines(
        &chats,
        &Archived::new(),
        &View {
            saved,
            favorites: all,
            ..View::default()
        },
        NOW,
    );
    assert_eq!(badge(&got, "c9"), Some(Badge::Number(9)));
    assert_eq!(
        badge(&got, "c10"),
        Some(Badge::Empty),
        "no number, same place"
    );
    assert_eq!(favorites::text(&ids(&["a", "b"])), "a|b");
    assert_eq!(favorites::parse(" a | b |a||"), ["a", "b"]);
}

#[test]
fn the_pinned_chats_become_favorites_once_in_group_order() {
    let mut saved = Saved {
        groups: vec![
            Group {
                id: "g1".into(),
                chats: ids(&["x", "y"]),
                ..Group::default()
            },
            Group {
                id: "g2".into(),
                chats: ids(&["z", "w"]),
                ..Group::default()
            },
        ],
        pinned: ["w", "x", "server"]
            .iter()
            .map(|id| id.to_string())
            .collect(),
        ..Saved::default()
    };
    let mut list = ids(&["q"]);
    assert!(favorites::migrate(&mut saved, &mut list));
    assert_eq!(list, ["q", "x", "w"]);
    assert_eq!(
        saved.pinned.iter().collect::<Vec<_>>(),
        ["server"],
        "a server chat keeps its pin"
    );
    assert!(saved.favorites_ready);
    assert!(!favorites::migrate(&mut saved, &mut list), "only once");
    // A file from before favorites still reads its pins.
    let old: Saved = serde_json::from_str(r#"{"version":1,"pinned":["local_a"]}"#).unwrap();
    assert!(old.pinned.contains("local_a") && !old.favorites_ready);
}

#[test]
fn quickjump_hears_the_favorites_when_they_change_or_it_comes_on() {
    let named = |id: &str| (format!("Chat {id}"), None);
    let mut sync = Sync::default();
    assert!(
        sync.ask(&ids(&["a"]), false, named).is_none(),
        "QuickJump off"
    );
    let Some(Ask::Favorites { chats, dropped }) = sync.ask(&ids(&["a"]), true, named) else {
        panic!("QuickJump came on");
    };
    assert_eq!(chats[0].session, "a");
    assert_eq!(chats[0].name, "Chat a");
    assert!(dropped.is_empty());
    assert!(sync.ask(&ids(&["a"]), true, named).is_none(), "nothing new");
    let Some(Ask::Favorites { dropped, .. }) = sync.ask(&ids(&["b"]), true, named) else {
        panic!("changed");
    };
    assert_eq!(dropped, ["a"], "a lost its number");
    assert!(sync.ask(&ids(&["b"]), false, named).is_none());
    assert!(
        sync.ask(&ids(&["b"]), true, named).is_some(),
        "QuickJump on again hears them again"
    );
}

#[test]
fn the_menu_offers_favorites_only_to_a_top_chat_and_a_favorite_has_no_number_items() {
    let chats = family();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let got = lines(&chats, &Archived::new(), &view(saved, &["a"]), NOW);
    let favorite = chat_line(&got, "a");
    let items = chat_items(favorite, true);
    assert!(items.contains(&Item::Favorite(false)));
    assert!(items.contains(&Item::MoveTo) && !items.contains(&Item::NewWith));
    let mut desktop = favorite.clone();
    desktop.chat.id = "local_9f2c-41".into();
    let items = chat_items(&desktop, true);
    assert_eq!(
        with_quick(items.clone(), &desktop, Some(Some(2))),
        items,
        "its place gives its number"
    );
    assert_eq!(
        with_quick(items.clone(), &desktop, Some(None)),
        items,
        "a favorite has no letter items either"
    );
    let plain = chat_line(&got, "b");
    assert!(chat_items(plain, true).contains(&Item::Favorite(true)));
    let fork = chat_line(&got, "f");
    assert!(!chat_items(fork, true)
        .iter()
        .any(|item| matches!(item, Item::Favorite(_))));
    let mut terminal = plain.clone();
    terminal.chat.terminal = Some("rdehome2:E:/code".into());
    assert!(!chat_items(&terminal, true).contains(&Item::Favorite(true)));
    assert!(
        !chat_items(plain, false).contains(&Item::Favorite(true)),
        "not under the cold line"
    );
    assert_eq!(
        favorites_items(false),
        [Item::FoldGroup, Item::FoldAll, Item::UnfoldAll]
    );
    assert_eq!(favorites_items(true)[0], Item::UnfoldGroup);
}

fn deck_with(favorites: &[&str]) -> Deck {
    let settings = Settings {
        favorites: ids(favorites),
        ..Settings::default()
    };
    let mut deck = Deck::new(sample(), settings);
    deck.settle();
    deck
}

#[test]
fn the_menu_adds_and_removes_a_favorite_and_sends_the_setting() {
    let mut deck = deck_with(&[]);
    let painted = deck.settle();
    deck.right_click(painted.at("Chat a2"));
    let menu_up = deck.settle();
    deck.click(menu_up.at(favorites::ADD));
    assert_eq!(deck.state.favorites.list, ["a2"]);
    let painted = deck.settle();
    assert_eq!(deck.settings.favorites, ["a2"], "sent on the next frame");
    let sent = deck.requests().into_iter().any(|request| {
        matches!(request, HostRequest::SetSetting { key, value, .. }
            if key == favorites::KEY && value == "a2")
    });
    assert!(sent, "the host saves it as the setting");
    assert!(painted.has(favorites::GROUP_NAME));
    deck.right_click(painted.at("Chat a2"));
    let again = deck.settle();
    deck.click(again.at(favorites::REMOVE));
    assert!(deck.state.favorites.list.is_empty());
    let painted = deck.settle();
    assert!(!painted.has(favorites::GROUP_NAME));
}

#[test]
fn an_agents_change_to_the_setting_shows_at_once() {
    let mut deck = deck_with(&["a2"]);
    assert_eq!(deck.state.favorites.list, ["a2"]);
    deck.settings.favorites = ids(&["b1", "a2"]);
    deck.settle();
    assert_eq!(deck.state.favorites.list, ["b1", "a2"]);
    let echoed = deck.requests().into_iter().any(
        |request| matches!(request, HostRequest::SetSetting { key, .. } if key == favorites::KEY),
    );
    assert!(!echoed, "the window does not send the agent's change back");
}

#[test]
fn alt_arrows_move_a_favorite_inside_favorites_only() {
    let mut deck = deck_with(&["a1", "b1"]);
    let groups = deck.state.saved.clone();
    let alt = Modifiers::ALT;
    deck.state.selected = Some(Pick::Chat("a1".into()));
    deck.key_with(Key::ArrowDown, alt);
    assert_eq!(deck.state.favorites.list, ["b1", "a1"]);
    deck.key_with(Key::ArrowDown, alt);
    assert_eq!(deck.state.favorites.list, ["b1", "a1"], "it stays in");
    deck.key_with(Key::ArrowUp, alt);
    deck.key_with(Key::ArrowUp, alt);
    assert_eq!(deck.state.favorites.list, ["a1", "b1"]);
    assert_eq!(deck.state.saved, groups, "no project group changed");
    // The first chat of the first project group does not go up into it.
    deck.state.selected = Some(Pick::Chat("n".into()));
    deck.key_with(Key::ArrowUp, alt);
    assert_eq!(deck.state.favorites.list, ["a1", "b1"]);
    assert_eq!(deck.state.saved, groups);
    // A drop at the end, then before b1, as the drag does it.
    favorites::drop_at(&mut deck.state, "a1", None);
    assert_eq!(deck.state.favorites.list, ["b1", "a1"]);
    favorites::drop_at(&mut deck.state, "a1", Some("b1"));
    assert_eq!(deck.state.favorites.list, ["a1", "b1"]);
}

/// The lines placed one under another, 20 px each.
fn placed(lines: &[Line]) -> Vec<Placed> {
    kinds(lines)
        .into_iter()
        .enumerate()
        .map(|(at, kind)| Placed {
            kind,
            top: at as f32 * 20.0,
            bottom: at as f32 * 20.0 + 20.0,
        })
        .collect()
}

#[test]
fn a_favorite_lands_only_among_the_favorites_and_nothing_else_lands_there() {
    let chats = family();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let got = lines(&chats, &Archived::new(), &view(saved, &["c", "a"]), NOW);
    // 0 Favorites, 1 c, 2 a, 3 f, 4 WinCraft, 5 b
    let at = placed(&got);
    assert_eq!(favorite_spot(&at, 22.0), Some((Some("c".into()), 20.0)));
    assert_eq!(favorite_spot(&at, 35.0), Some((Some("a".into()), 40.0)));
    assert_eq!(
        favorite_spot(&at, 75.0),
        Some((None, 80.0)),
        "after a's fork"
    );
    assert_eq!(
        favorite_spot(&at, 115.0),
        Some((None, 80.0)),
        "below the group it stays at the end"
    );
    assert_eq!(
        chat_spot(&at, 35.0),
        None,
        "a chat cannot drop into Favorites"
    );
    assert_eq!(step_chat(&at, "b", true), None, "nor step up into it");
}

#[test]
fn the_agent_commands_parse_with_dry_run() {
    let args = |words: &[&str]| -> Vec<String> {
        std::iter::once("wincraft.exe")
            .chain(words.iter().copied())
            .map(str::to_string)
            .collect()
    };
    let parsed = |words: &[&str]| agent_cli::parse(&args(words)).expect("an agent command");
    let Ok(done) = parsed(&["favorites", "add", "My", "chat", "--dry-run"]) else {
        panic!("parses");
    };
    let Cli::Favorites {
        verb,
        chat,
        dry_run,
        ..
    } = done.cli
    else {
        panic!("a favorites command");
    };
    assert_eq!((verb, chat.as_str(), dry_run), (Verb::Add, "My chat", true));
    let Ok(done) = parsed(&["favorites", "move", "local_a", "2"]) else {
        panic!("parses");
    };
    assert!(matches!(
        done.cli,
        Cli::Favorites {
            to: Some(2),
            dry_run: false,
            ..
        }
    ));
    assert!(parsed(&["favorites", "move", "local_a", "x"]).is_err());
    assert!(parsed(&["favorites", "add"]).is_err(), "a chat is needed");
    assert!(parsed(&["favorites", "list"]).is_ok());
}

#[test]
fn the_agent_commands_find_the_chat_and_refuse_what_cannot_be() {
    let known = vec![
        Known {
            id: "local_a".into(),
            title: "Alpha".into(),
            fork: false,
        },
        Known {
            id: "local_f".into(),
            title: "Alpha fork".into(),
            fork: true,
        },
        Known {
            id: "local_s1".into(),
            title: "Same".into(),
            fork: false,
        },
        Known {
            id: "local_s2".into(),
            title: "Same".into(),
            fork: false,
        },
    ];
    let list = ids(&["local_s1"]);
    let plan = |verb, chat, to| cli::plan(verb, &list, &known, chat, to);
    assert_eq!(
        plan(Verb::Add, "alpha", None).unwrap(),
        ("local_a".to_string(), ids(&["local_s1", "local_a"]))
    );
    let fork = plan(Verb::Add, "local_f", None).unwrap_err();
    assert_eq!(agent_door::exit_of(&fork), agent_door::Exit::Refused);
    let same = plan(Verb::Add, "Same", None).unwrap_err();
    assert!(same["error"]["hint"].as_str().unwrap().contains("local_s2"));
    let server = plan(Verb::Add, "rdehome2-chat", None).unwrap_err();
    assert_eq!(agent_door::exit_of(&server), agent_door::Exit::Failed);
    assert!(
        plan(Verb::Remove, "local_a", None).is_err(),
        "not a favorite"
    );
    assert_eq!(
        plan(Verb::Remove, "local_s1", None).unwrap().1,
        Vec::<String>::new()
    );
    let two = ids(&["local_s1", "local_a"]);
    let moved = cli::plan(Verb::Move, &two, &known, "local_a", Some(1)).unwrap();
    assert_eq!(moved.1, ["local_a", "local_s1"]);
    assert!(cli::plan(Verb::Move, &two, &known, "local_a", Some(0)).is_err());
    let eleven: Vec<String> = (0..11).map(|n| format!("local_{n}")).collect();
    let reply = cli::answer(&eleven, &known);
    let rows = reply["data"]["favorites"].as_array().unwrap();
    assert_eq!(rows[9]["digit"], 0);
    assert!(rows[10]["digit"].is_null(), "the eleventh has no number");
}

#[test]
fn the_badge_sits_first_with_its_digit_and_an_empty_place_keeps_names_in_line() {
    use crate::plugins::claude_deck::favorites::draw;
    use crate::plugins::claude_deck::rows::{self, GroupState, Look};
    use egui::{pos2, vec2, Rect};
    let mut screen = super::screen::Screen::new(crate::core::config::ThemeChoice::Dark);
    let tokens = screen.tokens();
    let settings = Settings::default();
    let look = Look {
        tokens: &tokens,
        settings: &settings,
        now: NOW,
        clock: None,
        shares: &Default::default(),
        find: "",
    };
    let chats = family();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let mut all: Vec<String> = (0..10).map(|n| format!("x{n}")).collect();
    all.insert(1, "a".into());
    all.push("c".into());
    let got = lines(
        &chats,
        &Archived::new(),
        &View {
            saved,
            favorites: all,
            ..View::default()
        },
        NOW,
    );
    let row = Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, 34.0));
    let mut boxes = Vec::new();
    let painted = screen.frame(Vec::new(), |ui| {
        boxes.push(rows::chat(
            ui.painter(),
            row,
            chat_line(&got, "a"),
            &look,
            false,
            false,
            None,
        ));
        boxes.push(rows::chat(
            ui.painter(),
            row,
            chat_line(&got, "c"),
            &look,
            false,
            false,
            None,
        ));
        boxes.push(rows::chat(
            ui.painter(),
            row,
            chat_line(&got, "b"),
            &look,
            false,
            false,
            None,
        ));
    });
    assert!(painted.has("2"), "a is favorite 2: {:?}", painted.texts);
    assert_eq!(
        boxes[0],
        Some(draw::badge_rect(row)),
        "the badge is its number box"
    );
    assert_eq!(boxes[1], None, "the 12th favorite has an empty place");
    assert_eq!(boxes[2], None);
    let a = painted.at("Chat a");
    let c = painted.at("Chat c");
    let b = painted.at("Chat b");
    // The middles of two names of nearly the same width.
    assert!((a.x - c.x).abs() < 1.0, "names stay in line");
    assert!(b.x < a.x, "a row outside Favorites has no place for it");
    assert!(
        draw::badge_rect(row).left()
            < rows::chevron_rect(draw::shifted(row, chat_line(&got, "a")), 0).left()
    );
    let group = GroupLine {
        key: favorites::GROUP_ID.into(),
        name: favorites::GROUP_NAME.into(),
        colour: None,
        chats: 2,
        folded: false,
        icon: None,
        roll: Mark::Unknown,
        roll_since: None,
    };
    let painted = screen.frame(Vec::new(), |ui| {
        rows::group(ui.painter(), row, &group, &look, GroupState::default());
    });
    let plain = screen.frame(Vec::new(), |ui| {
        rows::group(
            ui.painter(),
            row,
            &GroupLine {
                key: "g1".into(),
                ..group.clone()
            },
            &look,
            GroupState::default(),
        );
    });
    assert!(painted.shapes > plain.shapes, "the star is drawn");
    assert!(painted.at(favorites::GROUP_NAME).x > plain.at(favorites::GROUP_NAME).x);
}
