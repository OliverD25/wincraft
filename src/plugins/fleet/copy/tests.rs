use std::cell::Cell;

use super::*;
use crate::core::app::tests::as_app;
use crate::plugins::fleet::store::Group;

/// Two data folders in the temp folder, gone at the end.
struct Pc(PathBuf);

impl Pc {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("wincraft-copy-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Fleet")).unwrap();
        Self(root)
    }
    fn own(&self) -> PathBuf {
        self.0.join("Fleet")
    }
    fn wincraft(&self) -> PathBuf {
        self.0.join("WinCraft")
    }
}

impl Drop for Pc {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(dir: &Path, name: &str, text: &str) {
    config::write_atomic(&place(dir, name), text).unwrap();
}

fn json_of(dir: &Path, name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(place(dir, name)).unwrap()).unwrap()
}

/// Every file under `dir` with its text.
fn files(dir: &Path) -> std::collections::BTreeMap<PathBuf, String> {
    let mut all = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            all.extend(files(&path));
        } else {
            all.insert(path.clone(), std::fs::read_to_string(&path).unwrap());
        }
    }
    all
}

fn list() -> Saved {
    let group = |id: &str, icon: Option<&str>| Group {
        id: id.into(),
        name: id.to_uppercase(),
        icon: icon.map(str::to_string),
        chats: vec![format!("chat-{id}")],
        ..Group::default()
    };
    Saved {
        version: VERSION,
        groups: vec![group("a", Some("🚀")), group("b", None)],
        hidden: ["h".to_string()].into(),
        notes: [("chat-a".to_string(), "a note".to_string())].into(),
        icons: [("chat-b".to_string(), "🎯".to_string())].into(),
        favorites_ready: true,
        ..Saved::default()
    }
}

const WINCRAFT_CONFIG: &str = r#"{"start_with_windows": true, "theme": "paper", "mode": "Dark",
    "palette_hotkey": "Win+Alt+P",
    "shortcuts": {"fleet.command-2": "Win+Alt+K", "wincraft.open-settings": "Win+Alt+J"}}"#;

fn fill_wincraft(pc: &Pc) {
    let dir = pc.wincraft();
    write(&dir, LIST, &store::text(&list()).unwrap());
    write(
        &dir,
        DECK,
        r#"{"enabled": false, "hotkeys": {"open": "Win+Alt+F9"},
            "settings": {"favorites": "chat-b|chat-a", "fade_when_away": false}}"#,
    );
    write(&dir, CONFIG, WINCRAFT_CONFIG);
}

#[test]
fn the_deck_is_copied_whole_and_wincrafts_files_stay_as_they_are() {
    let pc = Pc::new("whole");
    fill_wincraft(&pc);
    write(
        &pc.own(),
        CONFIG,
        r#"{"start_with_windows": false, "theme": "classic", "shortcuts": {"fleet.quit": "Win+Alt+F4"}}"#,
    );
    let before = files(&pc.wincraft());
    let (taken, words) = copy(&pc.own(), &pc.wincraft()).unwrap();
    assert_eq!(taken.list, list());
    assert_eq!(
        words,
        "2 groups, 2 favorites, 2 icons, 1 note, 1 hidden chat, the settings, the hotkeys and the theme"
    );
    assert_eq!(files(&pc.wincraft()), before, "WinCraft keeps its own");

    let loaded = store::load(&place(&pc.own(), LIST)).start();
    assert_eq!(loaded, (list(), true));
    let deck = json_of(&pc.own(), DECK);
    assert_eq!(deck["hotkeys"]["open"], "Win+Alt+F9");
    assert_eq!(deck["settings"]["fade_when_away"], false);
    assert_eq!(deck["settings"]["favorites"], "chat-b|chat-a");
    assert!(deck.get("enabled").is_none(), "the switch is not taken");
    let config = json_of(&pc.own(), CONFIG);
    assert_eq!(config["theme"], "paper");
    assert_eq!(config["mode"], "Dark");
    assert_eq!(config["start_with_windows"], false, "not of the deck");
    assert!(config.get("palette_hotkey").is_none());
    assert_eq!(config["shortcuts"]["fleet.command-2"], "Win+Alt+K");
    assert_eq!(config["shortcuts"]["fleet.quit"], "Win+Alt+F4", "its own");
    assert!(config["shortcuts"].get("wincraft.open-settings").is_none());
}

#[test]
fn a_later_copy_keeps_what_fleet_had() {
    let pc = Pc::new("later");
    fill_wincraft(&pc);
    note_choice(&pc.own(), "empty");
    write(&pc.own(), LIST, r#"{"version": 1, "groups": []}"#);
    let (_, words) = copy(&pc.own(), &pc.wincraft()).unwrap();
    assert!(words.contains("What was here before is in "), "{words}");
    let kept = json_of(&pc.own().join(BEFORE), LIST);
    assert_eq!(kept["groups"], json!([]));
    assert!(!asks(&pc.own(), &pc.wincraft()));
}

#[test]
fn a_file_that_cannot_be_used_stops_the_copy_before_anything_is_written() {
    let newer = r#"{"version": 99, "groups": []}"#;
    for (name, text, why) in [
        (LIST, "{ broken", "its list cannot be read"),
        (LIST, newer, "newer version"),
        (DECK, "[1]", "its Fleet settings cannot be read"),
        (CONFIG, "nothing", "its settings cannot be read"),
    ] {
        let pc = Pc::new("broken");
        fill_wincraft(&pc);
        write(&pc.wincraft(), name, text);
        write(&pc.own(), CONFIG, r#"{"theme": "fluent"}"#);
        let before = files(&pc.0);
        let err = copy(&pc.own(), &pc.wincraft()).unwrap_err();
        assert!(err.contains(why), "{name}: {err}");
        assert_eq!(files(&pc.0), before, "{name}");
    }
}

#[test]
fn an_older_wincraft_has_its_files_under_the_old_name() {
    let pc = Pc::new("older");
    let dir = pc.wincraft();
    let old = |part: &str, text: &str| {
        let name = format!("{}{part}.json", renamed::OLD);
        config::write_atomic(&dir.join("plugins").join(name), text).unwrap();
    };
    old(".list", &store::text(&list()).unwrap());
    old("", r#"{"settings": {"fade_when_away": true}}"#);
    let shortcut = format!(
        r#"{{"shortcuts": {{"{}.command-2": "Win+Alt+K"}}}}"#,
        renamed::OLD
    );
    write(&dir, CONFIG, &shortcut);
    assert!(asks(&pc.own(), &dir));
    copy(&pc.own(), &dir).unwrap();
    assert!(pc.own().join("plugins/fleet.list.json").exists());
    let deck = json_of(&pc.own(), DECK);
    assert_eq!(deck["settings"]["fade_when_away"], true);
    let config = json_of(&pc.own(), CONFIG);
    assert_eq!(config["shortcuts"]["fleet.command-2"], "Win+Alt+K");
    assert!(
        !dir.join("plugins/fleet.json").exists(),
        "WinCraft's folder is only read"
    );
}

#[test]
fn a_write_that_fails_puts_the_old_files_back() {
    let pc = Pc::new("half");
    fill_wincraft(&pc);
    write(&pc.own(), DECK, r#"{"settings": {"fade_when_away": true}}"#);
    let own = pc.own();
    let before = files(&own);
    let old = read_once(&own).unwrap();
    let taken = Taken::from(&read_once(&pc.wincraft()).unwrap()).unwrap();
    let new = new_texts(&old, &taken).unwrap();
    for fails_at in 0..3 {
        let calls = Cell::new(0);
        let result = write_all(&own, &old, &new, |path, text| {
            let call = calls.replace(calls.get() + 1);
            if call == fails_at {
                return Err("the disk is full".to_string());
            }
            config::write_atomic(path, text)
        });
        assert_eq!(result, Err("the disk is full".to_string()));
        assert_eq!(files(&own), before, "failed at file {fails_at}");
    }
}

#[test]
fn files_wincraft_writes_meanwhile_are_taken_from_one_moment() {
    let texts = |name: &str| -> Texts {
        let saved = Saved {
            notes: [("c".to_string(), name.to_string())].into(),
            ..list()
        };
        let deck = json!({"settings": {"favorites": name}}).to_string();
        [store::text(&saved), Some(deck), None]
    };
    let mixed = [texts("new")[0].clone(), texts("old")[1].clone(), None];
    // The old files, then a moment with one of two written, then the new.
    let mut reads = vec![texts("new"), texts("new"), mixed, texts("old")];
    let taken = read_whole(|| Ok(reads.pop().unwrap())).unwrap();
    assert_eq!(taken.list.notes["c"], "new");
    assert_eq!(taken.settings["favorites"], "new");

    let count = Cell::new(0);
    let never = read_whole(|| {
        count.set(count.get() + 1);
        Ok(texts(&count.get().to_string()))
    });
    assert_eq!(never.unwrap_err(), "its files change all the time");
}

#[test]
fn the_page_asks_until_the_user_chose_and_only_a_new_fleet() {
    let pc = Pc::new("asks");
    let (own, wincraft) = (pc.own(), pc.wincraft());
    assert!(!asks(&own, &wincraft), "nothing to copy");
    fill_wincraft(&pc);
    assert!(asks(&own, &wincraft));
    note_choice(&own, ASKED);
    // The window writes its list while the page shows.
    write(&own, LIST, r#"{"version": 1}"#);
    assert!(asks(&own, &wincraft), "not answered yet");
    note_choice(&own, "empty");
    assert!(!asks(&own, &wincraft));

    let used = Pc::new("asks-used");
    fill_wincraft(&used);
    write(&used.own(), LIST, r#"{"version": 1}"#);
    assert!(
        !asks(&used.own(), &used.wincraft()),
        "a Fleet with a list is never asked"
    );
}

#[test]
fn a_running_deck_goes_on_with_the_copied_list() {
    as_app(&crate::FLEET, || {
        let pc = Pc::new("running");
        fill_wincraft(&pc);
        let mut deck = Fleet::new();
        deck.shared.lock().unwrap().copy_asks = true;
        deck.copy_between(&pc.own(), &pc.wincraft()).unwrap();
        let state = deck.home.state.lock().unwrap();
        let ordered = Saved {
            own_order: true,
            ..list()
        };
        assert_eq!(state.saved, ordered, "the order the other app showed");
        assert_eq!(state.written.as_ref(), Some(&list()));
        assert!(state.writable);
        drop(state);
        assert!(!deck.shared.lock().unwrap().copy_asks);
        use crate::core::traits::WinCraftPlugin;
        assert!(deck.settings_replaced(), "the host reads the files again");
        assert!(!deck.settings_replaced(), "once");

        // Fleet's own list from a newer version is never written over.
        deck.home.state.lock().unwrap().writable = false;
        assert!(deck.copy_between(&pc.own(), &pc.wincraft()).is_err());
    });
}

#[test]
fn only_fleet_has_the_command_to_start_empty() {
    use crate::core::traits::WinCraftPlugin;
    let has = || {
        let commands = Fleet::new().palette_commands();
        commands.iter().any(|command| command.id == COMMAND_EMPTY)
    };
    assert!(!has());
    as_app(&crate::FLEET, || assert!(has()));
}
