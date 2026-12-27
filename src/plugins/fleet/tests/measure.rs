//! The measuring of Fleet (`fleet::measure`): its flag, its script, the
//! invented files it runs on (`tools\measure-fleet-data.ps1`) and its sums.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use deck_engine::chats::ChatId;
use deck_engine::claude::{Claude, Places};
use deck_engine::codex::{self, Codex};
use deck_engine::engine::Engine;
use deck_engine::list::model::Mark;
use egui::{Event, Key, Modifiers};

use super::deck::{sample, Deck};
use crate::core::agents::Pc;
use crate::core::clock;
use crate::plugins::fleet::measure::meter::{shows, Effect, Look};
use crate::plugins::fleet::measure::script::{button, press, release, there, wheel, CTRL};
use crate::plugins::fleet::measure::{self, parse, Plan};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::servers::Aliases;
use crate::plugins::fleet::status::Seen;
use crate::plugins::fleet::{roadmap, tasks, Settings};

#[test]
fn a_plan_is_its_words_and_a_file() {
    let plan = parse(r"first,none,corner:C:\made\times.txt").expect("a plan");
    assert_eq!(
        plan,
        Plan {
            whole: false,
            no_chats: true,
            corner: true,
            file: PathBuf::from(r"C:\made\times.txt"),
        }
    );
    assert!(parse(r"whole:C:\made\times.txt").expect("a plan").whole);
    for wrong in ["", "whole", "whole:", r"C:\made\times.txt", "half:x"] {
        assert_eq!(parse(wrong), None, "{wrong}");
    }
}

/// No test sets a plan, so this process is an app without the flag.
#[test]
fn without_the_flag_nothing_is_measured() {
    measure::start();
    measure::place(0);
    let mut deck = Deck::new(sample(), Settings::default());
    deck.settle();
    assert!(!measure::on());
    let real = clock::input_idle_ms();
    assert!(measure::input_idle_ms().abs_diff(real) < 5_000);
}

#[test]
fn an_effect_counts_when_it_is_in_the_picture() {
    let before = Look {
        shown: true,
        listed: true,
        picture: 1,
        ..Look::default()
    };
    let typed = |picture| Look {
        typed: "o".into(),
        picture,
        ..before.clone()
    };
    assert!(!shows(Effect::Typed, &before, &before));
    assert!(!shows(Effect::Typed, &before, &typed(1)), "not drawn yet");
    assert!(shows(Effect::Typed, &before, &typed(2)));
    assert!(!shows(Effect::Tab, &before, &typed(2)), "another effect");
    let boxed = Look {
        boxed: true,
        ..typed(2)
    };
    assert!(shows(Effect::Boxed, &before, &boxed));
    assert!(!shows(Effect::Boxed, &boxed, &typed(3)), "it closed");
    let tab = Look {
        tab: Tab::Stats,
        picture: 2,
        ..before.clone()
    };
    assert!(shows(Effect::Tab, &before, &tab));
    let page = Look {
        page: Page::Roadmap,
        picture: 2,
        ..before.clone()
    };
    assert!(shows(Effect::Page, &before, &page));
    assert!(!shows(Effect::Moved, &before, &page));
    let at = |heights: std::ops::Range<u32>| Look {
        heights: heights.collect(),
        ..before.clone()
    };
    assert!(shows(Effect::Moved, &at(0..20), &at(100..120)));
    assert!(!shows(Effect::Moved, &at(0..20), &at(0..23)), "a tooltip");
    assert!(shows(Effect::Shown, &Look::default(), &before));
    let empty = Look {
        listed: false,
        ..before.clone()
    };
    assert!(!shows(Effect::Shown, &Look::default(), &empty));
    let changed = Look {
        changed: 2,
        ..before.clone()
    };
    assert!(shows(Effect::Changed(2), &before, &changed));
    assert!(!shows(Effect::Changed(3), &before, &changed));
}

/// The script's events do in a drawn window what it waits for.
#[test]
fn the_scripts_events_do_what_they_are_for() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.settle();
    let key = |deck: &mut Deck, key: Key, held: Modifiers| {
        deck.frame(press(key, held));
        deck.frame(release(key));
    };
    key(&mut deck, Key::ArrowDown, Modifiers::NONE);
    let first = deck.state.selected.clone();
    assert!(first.is_some(), "Down picks");
    key(&mut deck, Key::ArrowDown, Modifiers::NONE);
    assert_ne!(deck.state.selected, first);
    key(&mut deck, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(deck.state.selected, first);

    let at = deck.settle().at("a2");
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(button(at, true));
    deck.frame(button(at, false));
    assert_ne!(deck.state.selected, first, "a click picks");
    deck.frame(vec![Event::PointerGone]);

    key(&mut deck, Key::F, CTRL);
    deck.settle();
    deck.frame(vec![Event::Text("a".into())]);
    assert_eq!(deck.state.find.text, "a");
    key(&mut deck, Key::Backspace, Modifiers::NONE);
    assert_eq!(deck.state.find.text, "");
    key(&mut deck, Key::Escape, Modifiers::NONE);
    assert!(!deck.state.find.open);

    key(&mut deck, Key::P, CTRL);
    assert!(deck.state.over.is_open());
    deck.frame(vec![Event::Text("a".into())]);
    assert_eq!(deck.state.over.text(), Some("a"));
    key(&mut deck, Key::Backspace, Modifiers::NONE);
    assert_eq!(deck.state.over.text(), Some(""));
    key(&mut deck, Key::Escape, Modifiers::NONE);
    assert!(!deck.state.over.is_open());

    let Event::MouseWheel { delta, .. } = wheel(true)[0] else {
        panic!("a wheel");
    };
    assert!(delta.y < 0.0, "down");
    let ways: Vec<bool> = (0..50).map(there).collect();
    assert_eq!(ways.iter().filter(|down| **down).count(), 30);
    assert!(ways[..10].iter().all(|down| *down) && !ways[10]);
}

fn tool(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools")
        .join(name)
}

fn powershell(args: &[&str]) -> String {
    let output = Command::new("powershell")
        .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass"])
        .args(args)
        .output()
        .expect("powershell runs");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The invented files are files Fleet can read: the engine lists every chat,
/// some work, and the projects have their tasks and roadmaps.
#[test]
fn the_made_up_files_are_read_as_real_ones() {
    let root = std::env::temp_dir().join(format!("fleet-made-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let script = tool("measure-fleet-data.ps1");
    powershell(&[
        "-File",
        script.to_str().expect("a path"),
        "-Root",
        root.to_str().expect("a path"),
        "-Chats",
        "30",
        "-Projects",
        "6",
        "-LargeMB",
        "0.2",
    ]);
    let home = root.join("Home");
    let claude = Arc::new(Claude::new(
        Places {
            app: Some(root.join("Roaming/Claude")),
            app_data: None,
            projects: Some(home.join(".claude/projects")),
            settings: None,
            terminals: Vec::new(),
            book: None,
        },
        Arc::new(Pc),
    ));
    let codex = Arc::new(Codex::new(
        codex::Places {
            home: Some(home.join(".codex")),
            terminals: Vec::new(),
        },
        Arc::new(Pc),
    ));
    let engine = Engine::new(vec![claude.clone(), codex]);
    engine.read_now();
    let now = clock::now_ms();
    let read = || {
        super::picture(
            &engine,
            (&[], &Seen::default()),
            &Aliases::default(),
            (now, 48 * 3_600_000),
        )
        .0
        .chats
    };
    let ids: Vec<ChatId> = read().iter().map(|chat| chat.id.clone()).collect();
    engine.watch(&ids);
    engine.read_now();
    claude.read_transcripts();
    let chats = read();
    assert_eq!(chats.len(), 30);
    let working = chats.iter().filter(|chat| chat.mark == Mark::Working);
    assert_eq!(working.count(), 2);
    let codex_chats = chats.iter().filter(|chat| chat.id.agent() == codex::AGENT);
    assert_eq!(codex_chats.count(), 4);
    assert!(chats.iter().all(|chat| chat.folder.is_some()));
    let read_words = |chat: &&deck_engine::list::model::Chat| {
        engine.replies(&chat.id).is_some_and(|all| !all.is_empty())
    };
    assert!(chats.iter().filter(read_words).count() > 20);

    let mut cache = tasks::read::Cache::default();
    let sessions = claude.sessions().0;
    let projects = tasks::read::read(&sessions, &[], &mut cache);
    assert_eq!(projects.len(), 6);
    assert!(projects.iter().all(|project| project.tasks.len() == 14));
    let mut cache = roadmap::read::Cache::default();
    for project in &projects {
        let found = roadmap::read::light(&project.path, &mut cache, std::time::SystemTime::now());
        assert_eq!(found.goal, Some(true), "{:?}", project.path);
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_sums_are_the_middle_and_the_worst() {
    let sums = tool("measure-fleet-sums.ps1");
    let lines = r#"'{"phase":"running"}','{"name":"key.down","ms":30,"built":9,"painted":2,"of":""}','{"name":"key.down","ms":10,"built":5,"painted":4,"of":""}','{"name":"key.down","ms":20,"built":7,"painted":3,"of":""}','{"name":"key.down","of":"","missed":true}','{"name":"key.tab","ms":4,"of":"stats"}','{"name":"key.tab","ms":8,"of":"news"}','{"name":"key.t'"#;
    let text = powershell(&[
        "-Command",
        &format!(
            ". '{}'; $all = @(Get-Numbers (ConvertFrom-Times @({lines}))); \
             ConvertTo-Json $all -Depth 5 -Compress; Format-Numbers $all",
            sums.display()
        ),
    ]);
    let (json, table) = text.split_once('\n').expect("two parts");
    let numbers: serde_json::Value = serde_json::from_str(json.trim()).expect("JSON");
    let down = &numbers[0];
    assert_eq!(down["name"], "key.down");
    assert_eq!((&down["median"], &down["worst"]), (&20.into(), &30.into()));
    assert_eq!((&down["built"], &down["missed"]), (&7.into(), &1.into()));
    assert_eq!(down["runs"].as_array().map(Vec::len), Some(3));
    let tab = &numbers[1];
    assert_eq!(
        (&tab["median"], &tab["worst_of"]),
        (&6.into(), &"news".into())
    );
    assert!(
        table.contains("Down or Up in the list (build 7, paint 3)"),
        "{table}"
    );
}
