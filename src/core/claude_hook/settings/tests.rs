//! Editing a made-up Claude Code settings.json. The user's real file is
//! never read or written: every file test uses its own scratch folder.

use super::*;
use crate::core::app::tests::as_app;

/// `connect` and `status` where every exe is there.
fn connect(text: Option<&str>, command: &str, hold_s: u64) -> Result<Option<String>, String> {
    super::connect(text, command, hold_s, &|_| true)
}

fn status(text: Option<&str>, hold_s: u64) -> Status {
    super::status(text, hold_s, &|_| true)
}

/// The hold time the tests connect for, in seconds.
const HOLD: u64 = 120;

const EXE: &str = r"C:\Users\Someone\AppData\Local\Programs\WinCraft\wincraft.exe";

/// A settings file as Claude Code writes it, with keys out of alphabetical
/// order and a hook of the user's own.
const ORIGINAL: &str = r#"{
  "model": "opus",
  "env": {
    "Z_LAST": "1",
    "A_FIRST": "2"
  },
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "python my-stop.py"
          }
        ]
      }
    ]
  },
  "alwaysThinkingEnabled": true
}
"#;

fn command() -> String {
    command_for(Path::new(EXE))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "wincraft-hook-settings-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn made_exe(dir: &Path, name: &str) -> PathBuf {
    let exe = dir.join(name);
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    std::fs::write(&exe, "exe").unwrap();
    exe
}

const FLEET_EXE: &str = r"C:\Users\Someone\AppData\Local\Programs\Fleet\fleet.exe";

fn fleet_command() -> String {
    command_for(Path::new(FLEET_EXE))
}

#[test]
fn the_exe_says_whose_hook_a_command_is() {
    let owner = |command: &str| owner(command).map(|app| app.id);
    assert_eq!(owner(&command()), Some("wincraft"));
    assert_eq!(owner(&fleet_command()), Some("fleet"));
    // The folder of a build has the other app's name in it.
    assert_eq!(
        owner(r#""E:/code/wincraft/target/release/fleet.exe" --claude-hook"#),
        Some("fleet")
    );
    assert_eq!(
        owner(r#""D:/WinCraft/old.exe" --claude-hook"#),
        Some("wincraft"),
        "as every version of WinCraft took it"
    );
    assert_eq!(owner("C:/x/fleet.exe --claude-hook"), Some("fleet"));
    assert_eq!(owner(r#""C:/fleet/other.exe" --claude-hook"#), None);
    assert_eq!(owner(r#""C:/x/fleet.exe" --quit"#), None);
}

/// Connects one app with the other app's hook in, both ways round.
#[test]
fn a_working_hook_of_the_other_app_counts_and_none_is_added() {
    let fleets = as_app(&crate::FLEET, || {
        connect(Some(ORIGINAL), &fleet_command(), HOLD)
    })
    .unwrap()
    .unwrap();
    assert_eq!(status(Some(&fleets), HOLD), Status::Connected);
    assert_eq!(connect(Some(&fleets), &command(), HOLD).unwrap(), None);
    assert_eq!(owner_in(&fleets).map(|app| app.id), Some("fleet"));
    let ours = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    as_app(&crate::FLEET, || {
        assert_eq!(status(Some(&ours), HOLD), Status::Connected);
        assert_eq!(connect(Some(&ours), &fleet_command(), HOLD).unwrap(), None);
        // A longer hold raises the timeouts and keeps the owner.
        let longer = connect(Some(&ours), &fleet_command(), 600)
            .unwrap()
            .unwrap();
        assert_eq!(status(Some(&longer), 600), Status::Connected);
        assert!(!longer.contains("fleet.exe"));
        // Taken out by either app, the file is as before.
        assert_eq!(disconnect(&ours).unwrap().as_deref(), Some(ORIGINAL));
    });
}

#[test]
fn a_hook_whose_exe_is_gone_is_broken_and_connect_puts_this_apps_in_its_place() {
    let fleets = connect(Some(ORIGINAL), &fleet_command(), HOLD)
        .unwrap()
        .unwrap();
    let no_fleet = |exe: &Path| !exe.ends_with("fleet.exe");
    let seen = super::status(Some(&fleets), HOLD, &no_fleet);
    assert_eq!(seen, Status::Broken);
    assert!(!seen.connected(), "the button says Connect");
    assert!(seen.line().starts_with("The connection is broken"));
    let new = super::connect(Some(&fleets), &command(), HOLD, &no_fleet)
        .unwrap()
        .unwrap();
    assert!(!new.contains("fleet.exe"));
    assert_eq!(
        super::status(Some(&new), HOLD, &no_fleet),
        Status::Connected
    );
    let events = EVENTS.len() + MORE_EVENTS.len();
    assert_eq!(new.matches(FLAG).count(), events, "one each");
    assert_eq!(disconnect(&new).unwrap().as_deref(), Some(ORIGINAL));
}

#[test]
fn fleet_takes_over_a_working_connection_and_nothing_else_changes() {
    let ours = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    as_app(&crate::FLEET, || {
        let new = take_over(Some(&ours), &fleet_command(), 600)
            .unwrap()
            .unwrap();
        assert_eq!(new, {
            let long = connect(Some(&ours), &fleet_command(), 600);
            long.unwrap()
                .unwrap()
                .replace(&json(&command()), &json(&fleet_command()))
        });
        assert_eq!(status(Some(&new), 600), Status::Connected);
        assert_eq!(owner_in(&new).map(|app| app.id), Some("fleet"));
        assert_eq!(take_over(Some(&new), &fleet_command(), 600).unwrap(), None);
        assert_eq!(disconnect(&new).unwrap().as_deref(), Some(ORIGINAL));
        assert!(take_over(Some("not json"), &fleet_command(), HOLD).is_err());
    });
}

/// A command as it stands in the file.
fn json(command: &str) -> String {
    serde_json::to_string(command).unwrap()
}

#[test]
fn a_taken_over_file_keeps_its_backup_and_names_a_program_that_is_gone() {
    let dir = scratch("over");
    let path = dir.join("settings.json");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&path, ORIGINAL).unwrap();
    assert_eq!(gone_program(&path), None, "no connection");
    let wincraft = made_exe(&dir, "WinCraft/wincraft.exe");
    assert_eq!(connect_file(&path, &wincraft, HOLD), Ok(true));
    assert_eq!(gone_program(&path), None);
    let before = std::fs::read_to_string(&path).unwrap();
    let fleet = made_exe(&dir, "Fleet/fleet.exe");
    as_app(&crate::FLEET, || {
        assert_eq!(
            connect_file(&path, &fleet, HOLD),
            Ok(false),
            "Connect keeps it"
        );
        assert_eq!(take_over_file(&path, &fleet, HOLD), Ok(true));
        assert_eq!(std::fs::read_to_string(backup_path(&path)).unwrap(), before);
    });
    assert_eq!(owner_of(&path).map(|app| app.id), Some("fleet"));
    std::fs::remove_file(&fleet).unwrap();
    let gone = gone_program(&path).unwrap();
    assert!(gone.ends_with("/Fleet/fleet.exe"), "{gone}");
    // Repair in the other app.
    assert_eq!(connect_file(&path, &wincraft, HOLD), Ok(true));
    assert_eq!(gone_program(&path), None);
    std::fs::write(&path, "not json").unwrap();
    assert_eq!(gone_program(&path), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A WinCraft from before Fleet did not see Fleet's hook and added its own.
#[test]
fn two_connections_are_told_and_connect_keeps_one() {
    let ours = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    let mut both: Value = serde_json::from_str(&ours).unwrap();
    for event in EVENTS {
        let mut more = our_group(event, &fleet_command(), HOLD);
        if let Some(matcher) = more.get_mut("matcher") {
            *matcher = Json::text("AskUserQuestion");
        }
        let more = serde_json::to_value(&more).unwrap();
        both["hooks"][event].as_array_mut().unwrap().push(more);
    }
    let both = both.to_string();
    assert_eq!(status(Some(&both), HOLD), Status::Twice);
    assert!(!Status::Twice.connected());
    let new = connect(Some(&both), &command(), HOLD).unwrap().unwrap();
    assert_eq!(status(Some(&new), HOLD), Status::Connected);
    assert!(!new.contains("fleet.exe"));
    // Disconnect takes both out.
    let none: Value = serde_json::from_str(&disconnect(&both).unwrap().unwrap()).unwrap();
    assert_eq!(none, serde_json::from_str::<Value>(ORIGINAL).unwrap());
}

#[test]
fn a_file_whose_hook_program_was_deleted_says_so() {
    let dir = scratch("gone");
    let path = dir.join("settings.json");
    let exe = made_exe(&dir, "Fleet/fleet.exe");
    assert_eq!(connect_file(&path, &exe, HOLD), Ok(true));
    assert_eq!(status_of(&path, HOLD), Status::Connected);
    assert_eq!(owner_of(&path).map(|app| app.id), Some("fleet"));
    std::fs::remove_file(&exe).unwrap();
    assert_eq!(status_of(&path, HOLD), Status::Broken);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_command_names_the_exe_with_forward_slashes() {
    assert_eq!(
        command(),
        "\"C:/Users/Someone/AppData/Local/Programs/WinCraft/wincraft.exe\" --claude-hook"
    );
    assert!(is_ours(&command()));
    assert!(is_ours(r#""D:\Tools\WinCraft.exe" --claude-hook"#));
    assert!(!is_ours("python claude-attention.py"));
    assert!(!is_ours(r#""wincraft.exe" --waiting x"#));
}

#[test]
fn connect_adds_one_group_per_event_and_keeps_everything_else() {
    let text = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    for event in EVENTS {
        let groups = value["hooks"][event].as_array().unwrap();
        let ours: Vec<&Value> = groups
            .iter()
            .filter(|g| g["hooks"][0]["command"] == command().as_str())
            .collect();
        assert_eq!(ours.len(), 1, "{event}");
        assert_eq!(ours[0]["hooks"][0]["timeout"], timeout_for(event, HOLD));
        assert_eq!(ours[0]["hooks"][0]["type"], "command");
        let matcher = ours[0].get("matcher").and_then(Value::as_str);
        let wanted = (event == "PreToolUse").then_some("AskUserQuestion");
        assert_eq!(matcher, wanted, "{event}");
    }
    // The user's own Stop hook stays first.
    assert_eq!(
        value["hooks"]["Stop"][0]["hooks"][0]["command"],
        "python my-stop.py"
    );
    assert_eq!(value["model"], "opus");
    assert_eq!(value["alwaysThinkingEnabled"], true);
    // The keys keep their order.
    let at = |key: &str| text.find(key).unwrap();
    assert!(at("\"model\"") < at("\"env\""));
    assert!(at("\"Z_LAST\"") < at("\"A_FIRST\""));
    assert!(at("\"hooks\"") < at("\"alwaysThinkingEnabled\""));
    assert!(text.ends_with("}\n"));
}

#[test]
fn a_connection_without_the_session_events_works_and_connect_adds_them() {
    let new = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    let mut old: Value = serde_json::from_str(&new).unwrap();
    for event in MORE_EVENTS {
        assert!(old["hooks"][event].is_array(), "{event}");
        old["hooks"].as_object_mut().unwrap().remove(event);
    }
    let old = old.to_string();
    assert_eq!(status(Some(&old), HOLD), Status::Connected);
    let again = connect(Some(&old), &command(), HOLD).unwrap().unwrap();
    for event in MORE_EVENTS {
        assert!(again.contains(event), "{event}");
    }
}

#[test]
fn connecting_twice_adds_nothing() {
    let once = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    assert_eq!(connect(Some(&once), &command(), HOLD).unwrap(), None);
}

#[test]
fn connect_points_an_old_entry_at_the_exe_running_now() {
    let once = connect(
        Some(ORIGINAL),
        r#""C:/Old/wincraft.exe" --claude-hook"#,
        HOLD,
    )
    .unwrap()
    .unwrap();
    let again = connect(Some(&once), &command(), HOLD).unwrap().unwrap();
    assert!(!again.contains("C:/Old/"));
    assert_eq!(
        again.matches("--claude-hook").count(),
        EVENTS.len() + MORE_EVENTS.len()
    );
}

#[test]
fn disconnect_gives_back_the_file_it_was_connected_from() {
    let connected = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    assert_eq!(disconnect(&connected).unwrap().as_deref(), Some(ORIGINAL));
    assert_eq!(disconnect(ORIGINAL).unwrap(), None);
    // A file with only WinCraft's hook loses its "hooks" key.
    let alone = connect(Some("{\n  \"model\": \"opus\"\n}"), &command(), HOLD)
        .unwrap()
        .unwrap();
    assert_eq!(
        disconnect(&alone).unwrap().as_deref(),
        Some("{\n  \"model\": \"opus\"\n}")
    );
}

#[test]
fn disconnect_keeps_other_hooks_in_a_shared_group() {
    let shared = format!(
        r#"{{"hooks":{{"Stop":[{{"hooks":[{{"type":"command","command":"x.py"}},{{"type":"command","command":{}}}]}}]}}}}"#,
        serde_json::to_string(&command()).unwrap()
    );
    let text = disconnect(&shared).unwrap().unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        value["hooks"]["Stop"][0]["hooks"].as_array().unwrap().len(),
        1
    );
    assert_eq!(value["hooks"]["Stop"][0]["hooks"][0]["command"], "x.py");
}

#[test]
fn a_file_that_is_not_settings_is_never_changed() {
    assert!(connect(Some("{ not json"), &command(), HOLD).is_err());
    assert!(connect(Some("[1, 2]"), &command(), HOLD).is_err());
    assert!(connect(Some(r#"{"hooks": 3}"#), &command(), HOLD).is_err());
    assert!(connect(Some(r#"{"hooks": {"Stop": {}}}"#), &command(), HOLD).is_err());
    assert!(disconnect("{ not json").is_err());
}

#[test]
fn the_status_line() {
    assert_eq!(status(None, HOLD), Status::NotConnected);
    assert_eq!(status(Some(ORIGINAL), HOLD), Status::NotConnected);
    assert_eq!(status(Some("{ broken"), HOLD), Status::Unreadable);
    let connected = connect(Some(ORIGINAL), &command(), HOLD).unwrap().unwrap();
    assert_eq!(status(Some(&connected), HOLD), Status::Connected);
    assert!(Status::Connected.connected());
    let other = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"python \"C:/x/claude-attention.py\""}]}]}}"#;
    assert_eq!(status(Some(other), HOLD), Status::Other);
    assert!(!Status::Other.connected());
    let both = connect(Some(other), &command(), HOLD).unwrap().unwrap();
    assert_eq!(status(Some(&both), HOLD), Status::ConnectedAndOther);
    // One event missing is not connected.
    let partial = connected.replacen("\"UserPromptSubmit\"", "\"SomethingElse\"", 1);
    assert_eq!(status(Some(&partial), HOLD), Status::NotConnected);
    assert_eq!(Status::Connected.line(), "Connected to Claude Code");
    assert_eq!(Status::NotConnected.line(), "Not connected");
    assert_eq!(
        Status::Other.line(),
        "Another hook already marks chats (claude-attention.py)"
    );
}

#[test]
fn files_are_created_backed_up_once_and_restored() {
    let dir = scratch("files");
    let path = dir.join(".claude").join("settings.json");
    let exe = made_exe(&dir, "WinCraft/wincraft.exe");
    let exe = exe.as_path();
    // No file and no folder yet: both are made, with no backup.
    assert_eq!(connect_file(&path, exe, HOLD), Ok(true));
    assert!(!backup_path(&path).exists());
    assert_eq!(status_of(&path, HOLD), Status::Connected);
    assert_eq!(connect_file(&path, exe, HOLD), Ok(false));
    assert_eq!(disconnect_file(&path), Ok(true));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}\n");

    // The user's own file: backed up before the first change.
    let path = dir.join("other").join("settings.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, ORIGINAL).unwrap();
    assert_eq!(connect_file(&path, exe, HOLD), Ok(true));
    assert_eq!(
        std::fs::read_to_string(backup_path(&path)).unwrap(),
        ORIGINAL
    );
    assert_eq!(disconnect_file(&path), Ok(true));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), ORIGINAL);
    // The first backup is kept.
    std::fs::write(&path, "{\"x\": 1}\n").unwrap();
    assert_eq!(connect_file(&path, exe, HOLD), Ok(true));
    assert_eq!(
        std::fs::read_to_string(backup_path(&path)).unwrap(),
        ORIGINAL
    );

    std::fs::write(&path, "{ broken").unwrap();
    assert!(connect_file(&path, exe, HOLD).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken");
    assert_eq!(disconnect_file(&dir.join("none.json")), Ok(false));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_balloons() {
    let path = Path::new(r"C:\x\settings.json");
    assert_eq!(
        balloon(true, &Ok(true), path, None),
        "WinCraft connected to Claude Code. New chats show when they ask you."
    );
    assert_eq!(
        balloon(false, &Ok(false), path, None),
        "WinCraft disconnected from Claude Code."
    );
    assert_eq!(
        balloon(false, &Ok(true), path, Some(&crate::FLEET)),
        "WinCraft disconnected from Claude Code, for Fleet too."
    );
    let error = balloon(true, &Err("it is not valid JSON".into()), path, None);
    assert!(error.contains(r"C:\x\settings.json") && error.contains("not valid JSON"));
}

#[test]
fn an_older_entry_with_5_s_is_outdated_and_connect_raises_only_its_timeouts() {
    assert_eq!(timeout_for("PreToolUse", HOLD), HOLD + 30);
    assert_eq!(timeout_for("PermissionRequest", 60), 90);
    assert_eq!(timeout_for("Stop", HOLD), 5);
    // What WinCraft 0.20.163 and older wrote: 5 s everywhere.
    let old = connect(Some(ORIGINAL), &command(), 0)
        .unwrap()
        .unwrap()
        .replace("\"timeout\": 30", "\"timeout\": 5");
    assert!(!old.contains("\"timeout\": 30"));
    assert_eq!(status(Some(&old), HOLD), Status::Outdated);
    assert!(!Status::Outdated.connected(), "the button says Connect");
    assert!(Status::Outdated.line().contains("needs an update"));
    let new = connect(Some(&old), &command(), HOLD).unwrap().unwrap();
    assert_eq!(status(Some(&new), HOLD), Status::Connected);
    let value: Value = serde_json::from_str(&new).unwrap();
    for event in EVENTS {
        let groups = value["hooks"][event].as_array().unwrap();
        let ours = groups
            .iter()
            .find(|g| g["hooks"][0]["command"] == command().as_str())
            .unwrap();
        assert_eq!(
            ours["hooks"][0]["timeout"],
            timeout_for(event, HOLD),
            "{event}"
        );
    }
    // A shorter hold later needs no change; a longer one does.
    assert_eq!(connect(Some(&new), &command(), 30).unwrap(), None);
    assert_eq!(status(Some(&new), 600), Status::Outdated);
}
