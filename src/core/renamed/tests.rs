use super::*;
use std::time::{Duration, SystemTime};

/// A data folder of its own, gone after the test.
struct Data(PathBuf);

impl Data {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("wincraft-renamed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("plugins")).unwrap();
        Self(dir)
    }

    /// Writes one file, `age` seconds old.
    fn write(&self, name: &str, part: &str, text: &str, age: u64) {
        let file = path(&self.0, name, part);
        fs::write(&file, text).unwrap();
        let at = SystemTime::now() - Duration::from_secs(age);
        let open = fs::File::options().write(true).open(&file).unwrap();
        open.set_modified(at).unwrap();
    }

    fn read(&self, name: &str, part: &str) -> Option<String> {
        fs::read_to_string(path(&self.0, name, part)).ok()
    }

    fn used_before() -> Self {
        let data = Self::new(&format!("used-{:?}", std::thread::current().id()));
        for (part, text) in [("", "{\"hotkeys\":1}"), ("list", "groups"), ("usage", "u")] {
            data.write(OLD, part, text, 1000);
        }
        data
    }

    fn all(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.0.join("plugins"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_new_folder_has_the_new_names_and_no_note() {
    let data = Data::new("fresh");
    assert_eq!(need(&data.0), Need::Nothing);
    run(&data.0).unwrap();
    assert!(data.all().is_empty());
    assert_eq!(file_in(&data.0, "").file_name().unwrap(), "fleet.json");
    assert_eq!(
        file_in(&data.0, "list").file_name().unwrap(),
        "fleet.list.json"
    );
}

#[test]
fn every_old_file_is_copied_and_stays() {
    let data = Data::new("every");
    for part in PARTS {
        data.write(OLD, part, &format!("text of {part}"), 5);
    }
    assert_eq!(name_in(&data.0), OLD, "before the move the old ones count");
    run(&data.0).unwrap();
    for part in PARTS {
        let text = Some(format!("text of {part}"));
        assert_eq!(data.read(NEW, part), text);
        assert_eq!(data.read(OLD, part), text);
    }
    assert_eq!(
        data.all().len(),
        21,
        "ten, ten and the note: {:?}",
        data.all()
    );
    assert_eq!(name_in(&data.0), NEW);
    assert!(!data.0.join("before-rename-1").exists());
}

#[test]
fn the_next_start_keeps_what_the_new_version_wrote() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    data.write(NEW, "list", "newer groups", 0);
    run(&data.0).unwrap();
    assert_eq!(data.read(NEW, "list").unwrap(), "newer groups");
    assert_eq!(data.read(OLD, "list").unwrap(), "groups");
}

#[test]
fn a_failed_update_and_a_good_one_after_it_lose_nothing() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    data.write(NEW, "list", "written by the failed version", 0);
    data.write(NEW, "news", "only the new one had this", 0);

    // The old version is back and the user changes a group in it.
    data.write(OLD, "list", "the newest groups", 0);
    assert_eq!(name_in(&data.0), OLD);

    run(&data.0).unwrap();
    assert_eq!(data.read(NEW, "list").unwrap(), "the newest groups");
    assert_eq!(data.read(NEW, "").unwrap(), "{\"hotkeys\":1}");
    assert_eq!(data.read(NEW, "news").unwrap(), "only the new one had this");
    let kept = data.0.join("before-rename-1");
    let kept = |part| fs::read_to_string(path(&kept, NEW, part)).unwrap();
    assert_eq!(kept("list"), "written by the failed version");
    assert_eq!(need(&data.0), Need::Nothing, "and only once");

    // It fails a second time: the first folder is not written over.
    data.write(OLD, "list", "newer again", 0);
    run(&data.0).unwrap();
    assert_eq!(kept("list"), "written by the failed version");
    assert!(data.0.join("before-rename-2").exists());
}

#[test]
fn a_file_the_old_version_made_later_is_copied_too() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    data.write(OLD, "forks", "a fork", 0);
    run(&data.0).unwrap();
    assert_eq!(data.read(NEW, "forks").unwrap(), "a fork");
}

#[test]
fn a_new_time_on_the_same_content_is_no_change() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    data.write(OLD, "list", "groups", 0);
    assert_eq!(need(&data.0), Need::Nothing);
    data.write(OLD, "list", "sgroup", 0);
    assert_eq!(need(&data.0), Need::Copy, "the same length, another text");
}

#[test]
fn a_file_that_fails_stops_the_whole_move() {
    let data = Data::used_before();
    let failing = |from: &Path, to: &Path| {
        if to.ends_with("fleet.usage.json") {
            return Err("the disk is full".to_string());
        }
        replace(from, to)
    };
    assert_eq!(copy(&data.0, &failing), Err("the disk is full".into()));
    assert!(
        data.all().iter().all(|name| name.starts_with(OLD)),
        "{:?}",
        data.all()
    );
    assert_eq!(name_in(&data.0), OLD, "this run goes on with the old files");
    run(&data.0).unwrap();
    assert_eq!(
        data.read(NEW, "usage").unwrap(),
        "u",
        "the next start does it"
    );
}

#[test]
fn a_later_move_that_fails_gives_the_new_files_back() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    data.write(NEW, "", "new settings", 0);
    data.write(OLD, "", "old settings, changed", 0);
    let failing = |from: &Path, to: &Path| {
        if to.ends_with("fleet.list.json") {
            return Err("no".to_string());
        }
        replace(from, to)
    };
    assert!(copy(&data.0, &failing).is_err());
    assert_eq!(data.read(NEW, "").unwrap(), "new settings");
    assert_eq!(name_in(&data.0), OLD);
}

#[test]
fn a_move_stopped_in_the_middle_is_done_again() {
    let data = Data::used_before();
    data.write(NEW, "", "{\"hotkeys\":1}", 0);
    assert_eq!(need(&data.0), Need::Copy);
    run(&data.0).unwrap();
    assert_eq!(data.read(NEW, "list").unwrap(), "groups");
}

#[test]
fn a_deleted_note_does_not_bring_old_groups_back() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    data.write(NEW, "list", "groups of today", 0);
    fs::remove_file(path(&data.0, NEW, NOTE)).unwrap();
    assert_eq!(need(&data.0), Need::Note);
    assert_eq!(name_in(&data.0), NEW);
    run(&data.0).unwrap();
    assert_eq!(data.read(NEW, "list").unwrap(), "groups of today");
    assert_eq!(need(&data.0), Need::Nothing);
}

#[test]
fn the_note_holds_no_text_of_the_files() {
    let data = Data::used_before();
    run(&data.0).unwrap();
    let note = data.read(NEW, NOTE).unwrap();
    assert!(!note.contains("groups"), "{note}");
}

#[test]
fn an_old_id_from_outside_is_the_new_one() {
    for (old, new) in [
        ("claude_deck", "fleet"),
        ("claude_deck.open", "fleet.open"),
        ("claude_deck./server/home2", "fleet./server/home2"),
        ("commands:claude_deck/hotkey/5", "commands:fleet/hotkey/5"),
        (
            "settings:plugin:claude_deck/sound",
            "settings:plugin:fleet/sound",
        ),
    ] {
        assert_eq!(id(old), new);
        assert_eq!(id(new), new);
    }
    for other in [
        "",
        "bitwarden.search",
        "my_claude_deck.open",
        "claude_decks.open",
    ] {
        assert_eq!(id(other), other);
    }
}

#[test]
fn a_window_saved_with_the_old_taskbar_id_has_the_new_one() {
    assert_eq!(group("WinCraft.ClaudeDeck"), "WinCraft.Fleet");
    assert_eq!(
        group("wincraft.claudedeck.dpitest"),
        "wincraft.Fleet.dpitest"
    );
    assert_eq!(group("Fleet.ClaudeDeck"), "Fleet.Fleet");
    for other in ["", "WinCraft.Fleet", "Other.ClaudeDeck", "Chrome"] {
        assert_eq!(group(other), other);
    }
}

#[test]
fn an_agent_command_with_the_old_id_reaches_the_tool() {
    use crate::core::agent_door::decode;
    let asked = br#"{"reply_to":7,"request":{"action":"cmd.run","target":"claude_deck.open"}}"#;
    assert_eq!(decode(asked).unwrap().request.target, "fleet.open");
}

#[test]
fn saved_shortcuts_and_the_palettes_ranking_keep_working() {
    let data = Data::new("ids");
    let config =
        r#"{"shortcuts": {"claude_deck.command-2": "Win+Alt+K", "wincraft.quit": "Win+Alt+J"}}"#;
    fs::write(data.0.join("config.json"), config).unwrap();
    let shortcuts = config::Config::load_in(&data.0).shortcuts;
    let ids: Vec<&String> = shortcuts.keys().collect();
    assert_eq!(ids, ["fleet.command-2", "wincraft.quit"]);

    let pick = r#"{"score": 3.0, "updated": 1000}"#;
    let old = "commands:claude_deck/hotkey/5";
    let usage = data.0.join("palette_usage.json");
    let text = format!(
        r#"{{"version": 1, "entries": {{"{old}": {pick}}}, "typed": {{"fl": {{"{old}": {pick}}}}}}}"#
    );
    fs::write(&usage, text).unwrap();
    let usage = crate::search::usage::Usage::load(usage);
    assert!(usage.score("commands:fleet/hotkey/5", 1000) > 2.9);
    assert_eq!(usage.score(old, 1000), 0.0);
}

#[test]
fn the_kept_copy_of_an_older_plugin_list_names_it_fleet() {
    let entry = r#"{"id": "claude_deck", "name": "Fleet", "version": "1", "author": "", "description": "",
        "readme": "", "icon": "claude-deck"}"#;
    let text = format!(r#"{{"wincraft_version": "0.29.0", "plugins": [{entry}]}}"#);
    let index = crate::store::index::parse(&text).unwrap();
    assert_eq!(index.plugins[0].id, "fleet");
    assert_eq!(index.plugins[0].icon.as_deref(), Some("fleet"));
}

#[test]
fn layout_keeper_finds_its_window_saved_under_the_old_name() {
    use crate::core::window_identity::{match_windows, WindowIdentity};
    let full = [-11, -11, 3851, 2099];
    let old = WindowIdentity::new("wincraft.exe", "WinCraft \u{b7} ClaudeDeck", full, true)
        .in_group("WinCraft.ClaudeDeck");
    for title in ["WinCraft \u{b7} Fleet", "WinCraft Chats"] {
        let live =
            WindowIdentity::new("wincraft.exe", title, full, false).in_group("WinCraft.Fleet");
        assert_eq!(
            match_windows(std::slice::from_ref(&old), &[live]).pairs,
            [(0, 0)]
        );
    }
}

#[test]
fn a_window_named_before_keeps_its_name() {
    let rule = r#"{"name": "My chats", "group": "WinCraft.ClaudeDeck", "app_title": "Fleet",
        "rect": [0, 0, 1, 1], "created": 1, "last_used": 1}"#;
    let text = format!(r#"{{"version": 1, "rules": [{rule}]}}"#);
    let rules = crate::plugins::window_namer::rules::parse(&text).unwrap();
    assert_eq!(rules[0].group, "WinCraft.Fleet");
}
