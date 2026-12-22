use super::*;

const EXE: &str = r"C:\Apps\WinCraft\wincraft.exe";
const USERS: &str = "# my settings\r\nmodel = \"some-model\"   # keep\r\n\r\n[tui]\r\nx=1\r\n";

fn command() -> String {
    command_for(Path::new(EXE))
}

fn connected(text: &str) -> String {
    connect(text, &command()).unwrap().unwrap()
}

#[test]
fn the_command_runs_the_hooks_flag() {
    assert!(TAIL.starts_with(FLAG));
}

#[test]
fn every_byte_of_the_users_file_stays_and_undo_gives_it_back() {
    for text in [
        "",
        "\n",
        "a = 1",
        "a = 1\n",
        "a = 1\n\n\n",
        USERS,
        USERS.trim_end(),
        "\u{feff}[hooks]\n\n[[hooks.Stop]]\nhooks = [{ type = \"command\", command = \"mine\" }]\n",
        "a = '''\n[[hooks]]\nhooks = 1\n'''\n",
    ] {
        let new = connected(text);
        assert!(new.starts_with(text), "{new}");
        assert_eq!(new.contains("\r\n"), text.contains("\r\n"), "{text:?}");
        assert_eq!(status(Some(&new), |_| true), Status::Connected);
        assert_eq!(connect(&new, &command()), Ok(None), "once is enough");
        assert_eq!(disconnect(&new).unwrap().as_deref(), Some(text));
        assert_eq!(disconnect(text), Ok(None));
    }
}

#[test]
fn the_entries_are_what_codex_reads() {
    let new = connected("");
    assert!(new.contains(
        "[[hooks.PermissionRequest]]\nhooks = [{ type = \"command\", command = 'C:\\Apps\\WinCraft\\wincraft.exe --codex-hook | Write-Output', timeout = 630 }]\n"
    ), "{new}");
    assert_eq!(ours(&new).len(), EVENTS.len());
}

/// What Codex or the user writes after the hook stays, on lines of its own.
#[test]
fn lines_after_the_hook_stay() {
    let state = "[hooks.state.\"x:stop:0:0\"]\ntrusted_hash = \"sha256:1\"\n";
    for text in ["a = 1", "a = 1\n"] {
        let new = connected(text) + state;
        assert_eq!(status(Some(&new), |_| true), Status::Connected);
        let rest = disconnect(&new).unwrap().unwrap();
        assert_eq!(rest, format!("a = 1\n{state}"));
        let again = connected(&rest);
        assert_eq!(disconnect(&again).unwrap().unwrap(), rest);
    }
}

#[test]
fn a_command_never_starts_with_a_quote() {
    assert_eq!(
        command(),
        r"C:\Apps\WinCraft\wincraft.exe --codex-hook | Write-Output"
    );
    for (path, command) in [
        (r"C:\Дім\w.exe", r"C:\Дім\w.exe --codex-hook | Write-Output"),
        (
            r"C:\a b\w.exe",
            r#"& "C:\a b\w.exe" --codex-hook | Write-Output"#,
        ),
        (
            r"C:\O'Neil $x`\w.exe",
            r#"& "C:\O'Neil `$x``\w.exe" --codex-hook | Write-Output"#,
        ),
    ] {
        let path = Path::new(path);
        assert_eq!(command_for(path), command);
        assert_eq!(exe_of(command), path);
        let new = connect("", command).unwrap().unwrap();
        assert!(ours(&new).iter().all(|entry| entry.command == command));
    }
}

#[test]
fn hooks_nothing_can_be_added_to_are_left_alone() {
    for text in [
        "hooks = { Stop = [] }\n",
        "hooks.Stop = []\n",
        "\u{feff}\"hooks\" = {}\n",
        "[hooks]\nStop = [\n]\n",
        "[hooks.Stop]\n",
        "[[hooks]] # odd\n",
    ] {
        assert!(connect(text, &command()).is_err(), "{text}");
    }
    for text in [
        "[hooks]\nother = 1\n",
        "[tui]\nhooks = 1\nStop = 2\n",
        "[hooks.state]\n",
        "# hooks = 1\n",
    ] {
        assert!(connect(text, &command()).is_ok(), "{text}");
    }
}

#[test]
fn the_status_follows_the_entries() {
    let new = connected(USERS);
    assert_eq!(status(None, |_| true), Status::NotConnected);
    assert_eq!(status(Some(USERS), |_| true), Status::NotConnected);
    assert_eq!(status(Some(&new), |_| false), Status::Broken);

    // An older entry: updated in place of the old ones, never added twice.
    let short = new.replace("timeout = 630", "timeout = 60");
    assert_eq!(status(Some(&short), |_| true), Status::Outdated);
    assert_eq!(connected(&short), new);
    let fewer = new.replace("[[hooks.Interrupt]]", "[[hooks.Other]]");
    assert_eq!(status(Some(&fewer), |_| true), Status::Outdated);
    assert_eq!(connected(&fewer), new);

    // The other app's hook counts, and connecting puts this one in its place.
    let other = command_for(Path::new(r"C:\Apps\Fleet\fleet.exe"));
    let others = connect(USERS, &other).unwrap().unwrap();
    assert_eq!(status(Some(&others), |_| true), Status::Connected);
    assert_eq!(connected(&others), new);

    let by_hand = new.replace(", timeout = 5 }]", " }]");
    assert_eq!(status(Some(&by_hand), |_| true), Status::ByHand);
    assert!(connect(&by_hand, &command()).is_err());
    assert!(disconnect(&by_hand).is_err());
    let only_a_note = "# wincraft.exe --codex-hook\n";
    assert_eq!(status(Some(only_a_note), |_| true), Status::NotConnected);
}

#[test]
fn a_file_is_backed_up_changed_and_given_back() {
    let dir = std::env::temp_dir().join(format!("wincraft-codex-hook-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.toml");
    let exe = Path::new(EXE);

    // No file: Connect makes one, Disconnect takes it away again.
    assert_eq!(connect_file(&path, exe), Ok(true));
    assert_eq!(connect_file(&path, exe), Ok(false));
    assert_eq!(disconnect_file(&path), Ok(true));
    assert!(!path.exists());
    assert_eq!(disconnect_file(&path), Ok(false));

    std::fs::write(&path, USERS).unwrap();
    assert_eq!(connect_file(&path, exe), Ok(true));
    assert_eq!(status_of(&path), Status::Broken, "that exe is not there");
    let backup = || std::fs::read_to_string(backup_path(&path)).unwrap();
    assert_eq!(backup(), USERS);
    // An update of the hook keeps the backup without it.
    let moved = Path::new(r"D:\wincraft.exe");
    assert_eq!(connect_file(&path, moved), Ok(true));
    assert_eq!(backup(), USERS);
    assert_eq!(disconnect_file(&path), Ok(true));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), USERS);
    assert!(std::fs::read_dir(&dir).unwrap().count() == 2, "no rest");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_balloon_names_the_app_and_the_next_step() {
    let path = Path::new("config.toml");
    assert!(balloon(true, &Ok(true), path).contains("type /hooks in Codex"));
    let failed = balloon(true, &Err("no".into()), path);
    assert_eq!(failed, "WinCraft did not change config.toml: no.");
}
