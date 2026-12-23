//! The search's rules without drawing: what matches, the filtered lines,
//! the counts, the no-match words, and the palette's rows.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::{Arc, Mutex};

use deck_engine::view::search::COLD_GROUP;

use super::palette::{self, Chats, Searched, BRING, OPENS};
use super::*;
use crate::core::claude_sessions::Age;
use crate::core::config::SearchConfig;
use crate::core::ui_bridge::PluginInfo;
use crate::plugins::fleet::arrange::arrange;
use crate::plugins::fleet::model::{stand_in, Archived, Chat, Mark, DAY_MS};
use crate::plugins::fleet::store::Saved;
use crate::search::{Action, Choice, Context, IconRef, Query, ResultItem, Router, SearchProvider};

const MIN: u64 = 60_000;
const NOW: u64 = 100 * DAY_MS;

fn chat(id: &str, title: &str, folder: &str) -> Chat {
    Chat {
        title: title.to_string(),
        mark: Mark::Idle(Age::Fresh),
        since: Some(NOW - MIN),
        branch: Some("main".into()),
        ..stand_in(&Archived::new(), id, Some(folder.to_string()), 1)
    }
}

/// Two projects: "VerdictAI" with a fork, "Other" holding a chat whose
/// project folder is "verdict-data" moved there by the user, plus a cold
/// chat and a hidden one.
fn chats() -> Vec<Chat> {
    let mut fork = chat("vd", "VerdictAI design", r"E:\c\verdict_ai_code");
    fork.parent = Some("vp".into());
    let mut cold = chat("ls", "Law search", r"E:\c\verdict_ai_code");
    cold.mark = Mark::Idle(Age::Cold);
    cold.since = Some(NOW - 2 * DAY_MS);
    vec![
        chat("vp", "VerdictAI platform", r"E:\c\verdict_ai_code"),
        fork,
        chat("nw", "NewsroomCMS", r"E:\c\newsroom"),
        chat("cd", "Court data import", r"E:\c\verdict-data"),
        chat("wd", "WinCraft design", r"E:\c\wincraft"),
        cold,
        chat("hv", "Hidden verdict chat", r"E:\c\wincraft"),
    ]
}

fn saved_for(chats: &[Chat]) -> Saved {
    let mut saved = arrange(&Saved::default(), chats, NOW, DAY_MS);
    saved.hidden = BTreeSet::from(["hv".to_string()]);
    saved
        .notes
        .insert("nw".into(), "Check the Verdict search".into());
    saved
}

fn all_lines(chats: &[Chat], saved: &Saved) -> Vec<Line> {
    let view = View {
        only_open: false,
        fold_cold: true,
        hidden_open: false,
        add_open: false,
        subs_open: true,
        saved: unfolded(saved),
        cold_ms: DAY_MS,
        ..View::default()
    };
    model::lines(chats, &Archived::new(), &view, NOW)
}

fn ids(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Group(g) => format!("G {} {}", g.name, g.chats),
            Line::Chat(c) => format!("C {} {}", c.chat.id, c.depth),
            Line::Cold(c) => format!("~ {}", c.chats),
            Line::Hidden(h) => format!("H {}", h.chats),
            Line::Add(a) => format!("+ {}", a.chats),
            Line::Outside(o) => format!("> {} {}", o.main, o.chats),
            Line::Forgotten(f) => format!("? {}", f.chats),
            Line::Sub(s) => format!("- {}", s.line.chat.id),
            Line::Space(s) => format!("P {}", s.name()),
        })
        .collect()
}

fn found(text: &str) -> Filtered {
    let chats = chats();
    let saved = saved_for(&chats);
    filter(&all_lines(&chats, &saved), &needle(text), &saved, NOW)
}

#[test]
fn matching_ignores_case_and_finds_text_inside_a_word() {
    assert_eq!(ranges("VerdictAI platform", "ver"), vec![0..3]);
    assert_eq!(ranges("Court data import", "ATA"), vec![7..10]);
    assert_eq!(
        ranges("Court data import", "zz"),
        Vec::<Range<usize>>::new()
    );
    assert_eq!(ranges("Court data import", "ata"), vec![7..10]);
    assert_eq!(ranges("aXa xa", "xa"), vec![1..3, 4..6]);
    assert_eq!(ranges("Größe", "öß"), vec![2..6]);
    assert!(hits("NewsroomCMS", "oomc"));
    assert!(!hits("NewsroomCMS", ""));
    assert_eq!(needle("  VeR "), "ver");
}

#[test]
fn a_chat_matches_by_name_note_and_project_and_a_group_by_its_name() {
    let shown = ids(&found("cms").lines);
    assert!(shown.contains(&"C nw 0".to_string()), "by name: {shown:?}");
    let shown = ids(&found("verdict search").lines);
    assert!(shown.contains(&"C nw 0".to_string()), "by note: {shown:?}");
    let shown = ids(&found("data").lines);
    assert!(
        shown.contains(&"C cd 0".to_string()),
        "by project: {shown:?}"
    );
    let filtered = found("ai_co");
    let shown = ids(&filtered.lines);
    assert_eq!(
        shown,
        ["G verdict_ai_code 2", "C vp 0", "C vd 1", "~ 1"],
        "the whole group by its name; the cold chat is in that project"
    );
}

#[test]
fn hidden_chats_are_never_searched_and_counts_count_the_matches() {
    let filtered = found("verdict");
    let shown = ids(&filtered.lines);
    assert!(!shown.iter().any(|line| line.contains("hv")), "{shown:?}");
    assert_eq!(filtered.total, 6, "the hidden chat is not counted");
    assert_eq!(filtered.matched, 5, "{shown:?}");
    assert_eq!(count_text(filtered.matched, filtered.total), "5 of 6");
    assert!(
        shown.contains(&"G verdict_ai_code 2".to_string()),
        "{shown:?}"
    );
}

#[test]
fn empty_groups_go_folded_groups_and_the_cold_area_keep_their_fold() {
    let chats = chats();
    let mut saved = saved_for(&chats);
    let lines = all_lines(&chats, &saved);
    let shown = ids(&filter(&lines, "design", &saved, NOW).lines);
    assert!(
        !shown.iter().any(|l| l.starts_with("G newsroom")),
        "{shown:?}"
    );
    assert!(shown.contains(&"C wd 0".to_string()));
    assert!(
        shown.contains(&"C vd 0".to_string()),
        "a fork whose chat is not shown moves to the top: {shown:?}"
    );
    for group in &mut saved.groups {
        group.folded = group.name == "verdict_ai_code";
    }
    saved.cold_open = false;
    let filtered = filter(&lines, "law", &saved, NOW);
    assert_eq!(ids(&filtered.lines), ["~ 1"], "the cold area stays folded");
    let filtered = filter(&lines, "verdictai", &saved, NOW);
    assert_eq!(ids(&filtered.lines), ["G verdict_ai_code 2"]);
    let Line::Group(group) = &filtered.lines[0] else {
        panic!("a group line");
    };
    assert!(group.folded, "the folded group stays folded");
    saved.cold_open = true;
    let filtered = filter(&lines, "law", &saved, NOW);
    assert_eq!(ids(&filtered.lines), ["~ 1", "C ls 0"]);
}

#[test]
fn a_chat_found_by_its_project_shows_the_project_in_its_tag() {
    let chats = chats();
    let saved = saved_for(&chats);
    let lines = filter(&all_lines(&chats, &saved), "data", &saved, NOW).lines;
    let line = lines
        .iter()
        .find_map(|line| match line {
            Line::Chat(c) if c.chat.id == "cd" => Some(c),
            _ => None,
        })
        .expect("listed");
    assert_eq!(project_tag(line, "data"), None, "the name matches too");
    assert_eq!(
        project_tag(line, "verdict-d"),
        Some("verdict-data".to_string())
    );
    assert_eq!(project_tag(line, ""), None);
}

#[test]
fn no_matches_say_so_and_the_letter_rules_keep_n_and_digits() {
    assert!(found("zeta").lines.is_empty());
    assert_eq!(
        no_match_line(" zeta "),
        "No chat matches \u{201c}zeta\u{201d}."
    );
    assert_eq!(opening_letter("v"), Some('v'));
    assert_eq!(opening_letter("V"), Some('V'));
    assert_eq!(opening_letter("n"), None);
    assert_eq!(opening_letter("N"), None);
    assert_eq!(opening_letter("3"), None);
    assert_eq!(opening_letter("0"), None);
    assert_eq!(opening_letter(" "), None);
}

fn searched() -> Vec<Searched> {
    let mut chats = chats();
    chats[0].window = Some(77.into());
    let saved = saved_for(&chats);
    palette::from_chats(
        &chats,
        &Archived::new(),
        &saved,
        &crate::plugins::fleet::Settings::default(),
        NOW,
    )
}

#[test]
fn palette_rows_bring_an_open_chat_forward_and_open_a_closed_one() {
    let rows = palette::rows(&searched(), "verd", 8, NOW);
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    assert!(titles.contains(&"VerdictAI platform"), "{titles:?}");
    assert!(titles.contains(&"NewsroomCMS"), "by its note: {titles:?}");
    assert!(!titles.contains(&"Hidden verdict chat"));
    assert!(rows.iter().all(|row| row.group == palette::group()));
    let open = &rows[titles
        .iter()
        .position(|t| *t == "VerdictAI platform")
        .unwrap()];
    assert_eq!(open.enter.as_ref().unwrap().label, BRING);
    assert!(matches!(
        open.enter.as_ref().unwrap().action,
        Action::Activate(77)
    ));
    assert_eq!(open.stands_for, Some(77));
    assert_eq!(open.subtitle, "verdict_ai_code \u{b7} idle \u{b7} 1 min");
    let closed = &rows[titles.iter().position(|t| *t == "NewsroomCMS").unwrap()];
    assert_eq!(closed.enter.as_ref().unwrap().label, OPENS);
    assert_eq!(closed.stands_for, None);
    let law = palette::rows(&searched(), "law", 8, NOW);
    assert!(
        law[0].subtitle.starts_with(COLD_GROUP),
        "{}",
        law[0].subtitle
    );
    assert!(palette::rows(&searched(), "  ", 8, NOW).is_empty());
}

/// A windows provider with the chat's window and one more.
struct Windows;

impl SearchProvider for Windows {
    fn id(&self) -> &'static str {
        "windows"
    }
    fn name(&self) -> &'static str {
        "Windows"
    }
    fn description(&self) -> &'static str {
        "Open windows"
    }
    fn blended(&self) -> bool {
        true
    }
    fn query(&mut self, _query: &Query, _context: &Context) -> Vec<ResultItem> {
        [(77, "VerdictAI platform"), (78, "Verdict notes - Notepad")]
            .into_iter()
            .map(|(hwnd, title)| ResultItem {
                group: "Windows".into(),
                title: title.into(),
                score: 50,
                icon: IconRef::Window {
                    hwnd,
                    exe: Default::default(),
                },
                enter: Some(Choice {
                    label: "Switch to".into(),
                    action: Action::Activate(hwnd),
                }),
                ..Default::default()
            })
            .collect()
    }
}

fn router() -> Router {
    let mut state = crate::plugins::fleet::window::DeckUi::default();
    state.chats = chats();
    state.chats[0].window = Some(77.into());
    state.saved = saved_for(&state.chats);
    let provider = Chats::new(Default::default(), Arc::new(Mutex::new(state)));
    Router::new(
        vec![
            (Some("fleet".to_string()), Box::new(provider)),
            (None, Box::new(Windows)),
        ],
        &BTreeMap::new(),
    )
}

fn titles_in(router: &mut Router, on: bool) -> Vec<(String, String)> {
    let fleet = PluginInfo {
        id: "fleet".into(),
        enabled: on,
        ..Default::default()
    };
    found_in(router, fleet)
        .into_iter()
        .map(|item| (item.group, item.title))
        .collect()
}

fn found_in(router: &mut Router, fleet: PluginInfo) -> Vec<ResultItem> {
    let plugins = [fleet];
    let search = SearchConfig {
        rank_by_use: false,
        ..SearchConfig::default()
    };
    let context = Context {
        commands: &[],
        plugins: &plugins,
        search: &search,
        folder: None,
    };
    router.opened();
    router.search(None, "verd", &context).items
}

#[test]
fn the_palette_finds_chats_with_the_list_off_but_keeps_none() {
    let mut router = router();
    let mut chats = |list_off: bool| -> Vec<ResultItem> {
        let fleet = PluginInfo {
            id: "fleet".into(),
            enabled: !list_off,
            list_off,
            ..Default::default()
        };
        let mut found = found_in(&mut router, fleet);
        found.retain(|item| item.group == palette::group());
        found
    };
    let (on, off) = (chats(false), chats(true));
    assert!(!on.is_empty() && on.len() == off.len());
    assert!(on.iter().any(|item| item.shift_enter.is_some()));
    assert!(off.iter().all(|item| item.shift_enter.is_none()));
    let ways = |rows: &[ResultItem]| -> Vec<_> { rows.iter().map(|r| r.enter.clone()).collect() };
    assert_eq!(ways(&on), ways(&off), "a chat opens the same way");
}

#[test]
fn the_palette_lists_chats_while_fleet_is_on_and_each_window_once() {
    let mut router = router();
    let on = titles_in(&mut router, true);
    let chat = (
        "WinCraft Chats".to_string(),
        "VerdictAI platform".to_string(),
    );
    assert!(on.contains(&chat), "{on:?}");
    assert!(
        !on.contains(&("Windows".to_string(), "VerdictAI platform".to_string())),
        "the chat's window is not repeated: {on:?}"
    );
    assert!(on.contains(&("Windows".to_string(), "Verdict notes - Notepad".to_string())));
    let off = titles_in(&mut router, false);
    assert!(
        off.iter().all(|(group, _)| group != palette::group()),
        "{off:?}"
    );
    assert!(off.contains(&("Windows".to_string(), "VerdictAI platform".to_string())));
}

fn server_views() -> Vec<(String, crate::plugins::fleet::servers::HostView)> {
    let mut old = chat("s1", "Backup job fix", "/home/rde/projects/backups");
    old.since = Some(NOW - 5 * DAY_MS);
    let mut new = chat("s2", "Verdict deploy", "/home/rde/projects/verdict");
    new.since = Some(NOW);
    let host = crate::plugins::fleet::servers::HostView {
        chats: vec![old, new],
        ..Default::default()
    };
    vec![("rdehome1".to_string(), host)]
}

fn scoped_router() -> Router {
    let provider = Chats::new(Default::default(), Default::default());
    Router::new(
        vec![(Some("fleet".to_string()), Box::new(provider))],
        &BTreeMap::new(),
    )
}

/// The PC chats and the server chats, as the scope searches them.
fn scoped_provider() -> Chats {
    let mut provider = Chats::new(Default::default(), Default::default());
    provider.chats = searched();
    provider.servers = palette::from_servers(&server_views(), &Saved::default());
    provider
}

/// What the provider answers to `text`, scoped or (with no prefix) blended.
fn scoped(provider: &mut Chats, prefix: Option<&str>, text: &str) -> Vec<String> {
    let plugins = [];
    let search = SearchConfig::default();
    let context = Context {
        commands: &[],
        plugins: &plugins,
        search: &search,
        folder: None,
    };
    let query = Query {
        text: text.to_string(),
        prefix: prefix.map(str::to_string),
        limit: 500,
    };
    let rows = provider.query(&query, &context);
    rows.into_iter().map(|item| item.title).collect()
}

#[test]
fn the_scope_word_is_cc_and_a_space_starts_it() {
    let router = scoped_router();
    assert_eq!(palette::SCOPE, "cc");
    assert_eq!(router.split("cc foo"), Some(("cc".to_string(), "foo")));
    assert_eq!(router.split("cc"), None);
    assert_eq!(router.chip("cc", "").0, "WinCraft Chats");
}

#[test]
fn the_scope_finds_server_chats_by_name_project_and_group() {
    let mut router = scoped_provider();
    assert!(scoped(&mut router, Some("cc"), "backup").contains(&"Backup job fix".to_string()));
    let by_project = scoped(&mut router, Some("cc"), "backups");
    assert!(
        by_project.contains(&"Backup job fix".to_string()),
        "{by_project:?}"
    );
    let by_group = scoped(&mut router, Some("cc"), "home1");
    assert_eq!(by_group.len(), 2, "{by_group:?}");
    let verdict = scoped(&mut router, Some("cc"), "verdict");
    assert!(verdict.contains(&"Verdict deploy".to_string()));
    assert!(verdict.contains(&"VerdictAI platform".to_string()));
}

#[test]
fn an_empty_scope_lists_every_chat_newest_first() {
    let mut router = scoped_provider();
    let all = scoped(&mut router, Some("cc"), "");
    assert_eq!(all.len(), 6 + 2, "{all:?}");
    assert_eq!(all[0], "Verdict deploy", "{all:?}");
    assert_eq!(all.last().unwrap(), "Backup job fix", "{all:?}");
}

#[test]
fn the_blended_rows_leave_server_chats_out() {
    let mut router = scoped_provider();
    let blended = scoped(&mut router, None, "verdict");
    assert!(
        !blended.contains(&"Verdict deploy".to_string()),
        "{blended:?}"
    );
    assert!(blended.contains(&"VerdictAI platform".to_string()));
}

#[test]
fn a_server_chat_opens_a_terminal_and_can_be_kept() {
    let servers = palette::from_servers(&server_views(), &Saved::default());
    let row = palette::row(&servers[1], 0, NOW);
    assert_eq!(row.enter.as_ref().unwrap().label, "Open a terminal there");
    assert_eq!(row.subtitle, "home1 \u{b7} idle \u{b7} 0 s");
    assert_eq!(row.shift_enter.as_ref().unwrap().label, "Always keep");
    assert!(!row.open && row.stands_for.is_none());
}

#[test]
fn the_search_never_reads_the_text_of_a_chat() {
    // The chat's words live in `text` and `full`, which are not searched.
    let mut talky = chat("t1", "Plain name", "/home/rde/projects/plain");
    talky.text = Some("the secretword is here".into());
    talky.full = Some("the secretword is here".into());
    let host = crate::plugins::fleet::servers::HostView {
        chats: vec![talky],
        ..Default::default()
    };
    let servers = palette::from_servers(&[("rdehome1".into(), host)], &Saved::default());
    let found = palette::scoped_rows(&servers.iter().collect::<Vec<_>>(), "secretword", 8, NOW);
    assert!(found.is_empty());
}

#[test]
fn the_scope_matches_letters_in_order_and_words_in_any_order() {
    let mut provider = scoped_provider();
    for text in ["wcd", "win des", "design win", "WINCRAFT design"] {
        let found = scoped(&mut provider, Some("cc"), text);
        assert_eq!(
            found.first().map(String::as_str),
            Some("WinCraft design"),
            "{text}: {found:?}"
        );
    }
    let pl = scoped(&mut provider, Some("cc"), "vapl");
    assert_eq!(
        pl.first().map(String::as_str),
        Some("VerdictAI platform"),
        "{pl:?}"
    );
    assert!(scoped(&mut provider, Some("cc"), "zqx").is_empty());
}

#[test]
fn a_fuzzy_match_in_the_name_ranks_above_one_in_the_project() {
    let mut provider = scoped_provider();
    // "Court data import" has the letters in its name; the VerdictAI
    // chats only in their project "verdict_ai_code".
    let found = scoped(&mut provider, Some("cc"), "cdi");
    assert_eq!(
        found.first().map(String::as_str),
        Some("Court data import"),
        "{found:?}"
    );
}

#[test]
fn the_blended_rows_stay_whole_text_only() {
    let mut provider = scoped_provider();
    assert!(scoped(&mut provider, None, "wcd").is_empty());
    assert!(scoped(&mut provider, None, "design win").is_empty());
}
