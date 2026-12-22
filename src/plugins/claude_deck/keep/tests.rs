//! The tests of the "Always keep" mark: nothing is opened and no server is
//! reached.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use deck_engine::view::search;

use crate::core::agents::engine;
use crate::core::claude_sessions::Age;
use crate::plugins::claude_deck::arrange::arrange;
use crate::plugins::claude_deck::find::opening_letter;
use crate::plugins::claude_deck::find::palette;
use crate::plugins::claude_deck::hover::with_away;
use crate::plugins::claude_deck::menu::{chat_items, Item};
use crate::plugins::claude_deck::model::{
    lines, stand_in, Archived, Chat, ChatLine, Fold, Line, Mark, View, DAY_MS,
};
use crate::plugins::claude_deck::servers::poll::HostView;
use crate::plugins::claude_deck::servers::probe;
use crate::plugins::claude_deck::servers::view::{self as server_view, ServerLine, Shape};
use crate::plugins::claude_deck::store::{load, save, Group, Saved, KEEP_GONE_MS};

use super::*;

const NOW: u64 = 200 * DAY_MS;
const FOLDER: &str = r"E:\code\app";

/// A chat of the app idle for `days` days.
fn idle(id: &str, days: u64) -> Chat {
    let mut chat = stand_in(&Archived::new(), id, Some(FOLDER.to_string()), 1);
    chat.title = format!("Chat {id}");
    chat.since = Some(NOW - days * DAY_MS);
    chat.mark = Mark::Idle(if days >= 2 { Age::Frozen } else { Age::Fresh });
    chat
}

fn group(chats: &[&str]) -> Group {
    Group {
        id: "g1".into(),
        name: "app".into(),
        folder: Some(FOLDER.to_lowercase()),
        chats: chats.iter().map(|id| id.to_string()).collect(),
        ..Group::default()
    }
}

fn kept(ids: &[&str]) -> BTreeMap<String, String> {
    ids.iter()
        .map(|id| (id.to_string(), format!("Chat {id}")))
        .collect()
}

fn view(saved: Saved) -> View {
    View {
        fold_cold: true,
        saved,
        cold_ms: 2 * DAY_MS,
        ..View::default()
    }
}

/// The ids of the chat lines in a group, and the ids under the cold line.
fn split(lines: &[Line]) -> (Vec<String>, Vec<String>) {
    let (mut warm, mut cold) = (Vec::new(), Vec::new());
    let mut in_cold = false;
    for line in lines {
        match line {
            Line::Cold(_) => in_cold = true,
            Line::Group(_) | Line::Hidden(_) | Line::Add(_) => in_cold = false,
            Line::Chat(chat) if in_cold => cold.push(chat.chat.id.to_string()),
            Line::Chat(chat) => warm.push(chat.chat.id.to_string()),
        }
    }
    (warm, cold)
}

fn line_of<'a>(lines: &'a [Line], id: &str) -> &'a ChatLine {
    lines
        .iter()
        .find_map(|line| match line {
            Line::Chat(chat) if chat.chat.id == id => Some(&**chat),
            _ => None,
        })
        .expect("the chat is listed")
}

fn row_line(chat: Chat, kept: bool) -> ChatLine {
    ChatLine {
        chat,
        stand_in: false,
        depth: 0,
        rails: Vec::new(),
        last: false,
        fold: Fold::None,
        favorite: false,
        badge: None,
        kept,
        hidden: false,
        adding: false,
        icon: Default::default(),
        no_window: false,
        note: None,
    }
}

#[test]
fn a_kept_chat_never_goes_cold_and_stopping_makes_it_cold_again() {
    let chats = vec![idle("local_old", 6), idle("local_new", 0)];
    let mut saved = Saved {
        groups: vec![group(&["local_old", "local_new"])],
        cold_open: true,
        kept: kept(&["local_old"]),
        ..Saved::default()
    };
    let shown = lines(&chats, &Archived::new(), &view(saved.clone()), NOW);
    let (warm, cold) = split(&shown);
    assert_eq!(warm, ["local_old", "local_new"]);
    assert!(cold.is_empty());
    let old = line_of(&shown, "local_old");
    assert!(old.kept);
    assert_eq!(
        old.chat.mark,
        Mark::Idle(Age::Frozen),
        "the mark stays real"
    );
    assert!(!line_of(&shown, "local_new").kept);

    set(&mut saved, "local_old", "Chat local_old", false);
    let shown = lines(&chats, &Archived::new(), &view(saved), NOW);
    assert_eq!(
        split(&shown),
        (vec!["local_new".into()], vec!["local_old".into()])
    );
}

#[test]
fn saved_data_of_a_kept_chat_survives_the_30_day_clean_up() {
    let mut saved = Saved {
        groups: vec![group(&["local_kept", "local_plain", "local_here"])],
        ..Saved::default()
    };
    for id in ["local_kept", "local_plain"] {
        saved.notes.insert(id.into(), "a note".into());
        saved.pinned.insert(id.into());
        saved.hidden.insert(id.into());
        saved.folded_chats.insert(id.into());
    }
    saved.kept = kept(&["local_kept"]);
    let here = vec![idle("local_here", 0)];
    let saved = arrange(&saved, &here, NOW, DAY_MS);
    let later = NOW + KEEP_GONE_MS + 1;
    let saved = arrange(&saved, &here, later, DAY_MS);
    assert_eq!(saved.groups[0].chats, ["local_kept", "local_here"]);
    assert!(saved.notes.contains_key("local_kept"));
    assert!(saved.pinned.contains("local_kept"));
    assert!(saved.hidden.contains("local_kept"));
    assert!(saved.folded_chats.contains("local_kept"));
    assert!(saved.kept.contains_key("local_kept"));
    assert!(!saved.notes.contains_key("local_plain"), "the others go");
    assert!(!saved.pinned.contains("local_plain"));
}

#[test]
fn an_archived_kept_chat_is_listed_with_its_tag_and_a_deleted_one_as_not_found() {
    let mut chats = vec![idle("local_here", 0)];
    let saved_kept = BTreeMap::from([
        ("local_archived".to_string(), "Court data".to_string()),
        ("local_gone".to_string(), "Old import".to_string()),
        ("srv/-home-x".to_string(), "On a server".to_string()),
    ]);
    let missing = missing(engine(), &chats, &saved_kept);
    assert_eq!(
        missing,
        HashSet::from(["local_archived".to_string(), "local_gone".to_string()]),
        "server chats come from their servers"
    );
    let archived = vec![idle("local_archived", 19), idle("local_other", 3)];
    add_rows(&mut chats, archived, &missing, &saved_kept);
    let ids: Vec<&str> = chats.iter().map(|chat| chat.id.key()).collect();
    assert_eq!(ids, ["local_here", "local_archived", "local_gone"]);
    assert_eq!(chats[1].away, Some(Away::Archived));
    assert_eq!(chats[2].away, Some(Away::NotFound));
    assert_eq!(chats[2].title, "Old import");

    let saved = Saved {
        groups: vec![group(&["local_here", "local_archived", "local_gone"])],
        kept: saved_kept,
        ..Saved::default()
    };
    let shown = lines(&chats, &Archived::new(), &view(saved), NOW);
    let (warm, _) = split(&shown);
    assert_eq!(warm, ["local_here", "local_archived", "local_gone"]);
    let archived = line_of(&shown, "local_archived");
    assert!(archived.kept && !archived.stand_in);
    assert_eq!(archived.chat.away.map(tag), Some("archived"));
    assert_eq!(
        line_of(&shown, "local_gone").chat.away.map(tag),
        Some("not found")
    );
    assert_eq!(
        with_away("verdict_ai_code \u{b7} main".into(), &archived.chat),
        "verdict_ai_code \u{b7} main\nAlways kept \u{b7} archived in the Claude app"
    );
}

#[test]
fn the_balloons_name_claudedeck_and_the_chat() {
    assert_eq!(
        archived_notice("Court data"),
        "Fleet could not open \"Court data\": the Claude app archived it. Open it from the app's archive."
    );
    assert_eq!(
        not_found_notice("Old import"),
        "Fleet cannot find \"Old import\" in the Claude app."
    );
}

#[test]
fn k_toggles_and_a_kept_chat_keeps_its_newest_name() {
    let mut saved = Saved::default();
    toggle(&mut saved, "local_a", "First name");
    assert_eq!(
        saved.kept.get("local_a").map(String::as_str),
        Some("First name")
    );
    let mut renamed = idle("local_a", 0);
    renamed.title = "New name".into();
    note_names(&mut saved, &[renamed]);
    assert_eq!(
        saved.kept.get("local_a").map(String::as_str),
        Some("New name")
    );
    let gone = not_found("local_a", "New name");
    note_names(&mut saved, &[gone]);
    assert_eq!(
        saved.kept.get("local_a").map(String::as_str),
        Some("New name")
    );
    toggle(&mut saved, "local_a", "New name");
    assert!(saved.kept.is_empty());
    assert_eq!(opening_letter("k"), None, "K never opens the search box");
    assert_eq!(opening_letter("K"), None);
}

#[test]
fn the_menu_has_always_keep_after_add_to_favorites_and_stop_keeping_on_a_kept_chat() {
    let plain = row_line(idle("local_a", 0), false);
    let items = chat_items(&plain, true);
    let pin = items
        .iter()
        .position(|item| *item == Item::Favorite(true))
        .unwrap();
    // The icon item sits between them (design "ClaudeDeck Chat Icons").
    assert_eq!(items[pin + 1..pin + 3], [Item::SetIcon, Item::Keep(true)]);
    let kept = row_line(idle("local_a", 0), true);
    let items = chat_items(&kept, true);
    let pin = items
        .iter()
        .position(|item| *item == Item::Favorite(true))
        .unwrap();
    assert_eq!(items[pin + 2], Item::Keep(false));
    assert_eq!((KEEP, STOP), ("Always keep", "Stop keeping"));

    let mut fork = row_line(idle("local_f", 0), false);
    fork.depth = 1;
    assert!(
        chat_items(&fork, true).contains(&Item::Keep(true)),
        "an app fork can be kept"
    );
    let mut hidden = kept.clone();
    hidden.hidden = true;
    assert!(chat_items(&hidden, true).contains(&Item::Keep(false)));
}

#[test]
fn terminal_forks_and_stand_ins_have_no_keep_item() {
    let mut terminal = row_line(idle("fork/abc", 0), false);
    terminal.chat.id = "fork/0f3a".into();
    terminal.chat.terminal = Some("this PC".into());
    let mut grey = row_line(idle("local_gone", 0), false);
    grey.stand_in = true;
    for line in [terminal, grey] {
        assert!(!can_keep(&line));
        let items = chat_items(&line, true);
        assert!(!items.iter().any(|item| matches!(item, Item::Keep(_))));
    }
}

#[test]
fn a_kept_away_chat_has_no_show_in_app_and_no_rename() {
    let mut chat = idle("local_a", 3);
    chat.away = Some(Away::Archived);
    let items = chat_items(&row_line(chat, true), true);
    assert!(!items.contains(&Item::ShowInApp));
    assert!(!items.contains(&Item::RenameChat));
    assert!(items.contains(&Item::Copy));
    assert!(items.contains(&Item::Keep(false)));
}

#[test]
fn a_kept_server_chat_skips_the_day_limit_and_the_cold_fold() {
    let script = probe::script_keeping(&[], &[], &["-home-me-projects-app".into()], DAY_MS);
    assert!(script.contains("kept='-home-me-projects-app'\n"));
    assert!(script.contains(r#"case " $kept " in *" $d "*) keep=1;; esac"#));
    let odd = probe::script_keeping(&[], &[], &["bad dir;rm".into()], DAY_MS);
    assert!(
        odd.contains("kept=''\n"),
        "only plain folder names reach the script"
    );

    share(&BTreeMap::from([
        ("home2/-a".to_string(), String::new()),
        ("home1/-b".to_string(), String::new()),
        ("local_x".to_string(), String::new()),
    ]));
    assert_eq!(server_dirs("home2"), ["-a"]);

    let chats = vec![idle("home2/-a", 5), idle("home2/-b", 5)];
    let views = vec![(
        "home2".to_string(),
        HostView {
            checked: Some(NOW),
            online: true,
            chats,
            ..HostView::default()
        },
    )];
    let none = BTreeSet::new();
    let kept_ids = kept(&["home2/-a"]);
    let shape = Shape {
        pinned: &none,
        hidden: &none,
        kept: &kept_ids,
        quiet_open: &none,
        hidden_open: &none,
        fold_cold: true,
        now: NOW,
    };
    let shown = server_view::lines(&views, &shape);
    let kept_row = shown.iter().any(
        |line| matches!(line, ServerLine::Chat { chat, kept: true, .. } if chat.id == "home2/-a"),
    );
    assert!(kept_row);
    assert!(shown
        .iter()
        .any(|line| matches!(line, ServerLine::Quiet { chats: 1, .. })));
}

#[test]
fn the_palette_lists_a_kept_archived_chat_with_archived_at_the_end() {
    let mut chats = vec![idle("local_here", 0)];
    let saved_kept = kept(&["local_archived"]);
    let missing = missing(engine(), &chats, &saved_kept);
    add_rows(
        &mut chats,
        vec![idle("local_archived", 19)],
        &missing,
        &saved_kept,
    );
    let saved = Saved {
        groups: vec![group(&["local_here", "local_archived"])],
        kept: saved_kept,
        ..Saved::default()
    };
    let shown = lines(&chats, &Archived::new(), &view(saved), NOW);
    let found = search::searched(&shown);
    let archived = found
        .iter()
        .find(|chat| chat.id == "local_archived")
        .expect("listed");
    let row = palette::row(archived, 1, NOW);
    assert!(
        row.subtitle.ends_with(" \u{b7} archived"),
        "{}",
        row.subtitle
    );
    let here = found.iter().find(|chat| chat.id == "local_here").unwrap();
    assert!(!palette::row(here, 1, NOW).subtitle.contains("archived"));
}

#[test]
fn the_keep_marks_survive_a_reload_and_old_files_read_without_them() {
    let folder =
        std::env::temp_dir().join(format!("wincraft-claude-deck-keep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    let path = folder.join("claude_deck.list.json");
    let saved = Saved {
        kept: kept(&["local_a"]),
        ..Saved::default()
    };
    save(&path, &saved);
    assert_eq!(load(&path).start().0.kept, saved.kept);
    std::fs::write(&path, r#"{"version":1,"pinned":["local_a"]}"#).expect("written");
    let old = load(&path).start().0;
    assert!(old.kept.is_empty());
    assert!(old.pinned.contains("local_a"));
    let _ = std::fs::remove_dir_all(&folder);
}
