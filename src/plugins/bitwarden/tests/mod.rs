//! Every test here uses a fake `bw`; none runs the real one. The vault data
//! is made up ("Example login").

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use super::jobs::{copied_line, Job};
use super::parse::{self, Item, Kind, Status};
use super::provider::{rows_for, VaultSearch, SCOPE};
use super::rows::{self, Command};
use super::runner::{candidates, short_error, Bw, Homes, Output, RunError};
use super::secret::{wipe, Secret};
use super::vault::{Clip, Handle, PasswordBox, Phase, Vault};
use super::work::{self, lock, Fetch, PASSWORD_ENV, SESSION_ENV, WRONG_PASSWORD};
use super::*;
use crate::search::{Action, Query, Reply};

const ITEMS: &str = r#"[
  {"id":"1111-aaaa","type":1,"name":"Example login","notes":"secret note",
   "login":{"username":"ann@example.com","password":"hunter2","totp":"otpauth://x",
            "uris":[{"match":null,"uri":"https://www.example.com/login"},{"uri":"https://b.example"}]}},
  {"id":"2222-bbbb","type":1,"name":"Bank","login":{"username":null,"password":"p","totp":null,"uris":[]}},
  {"id":"3333-cccc","type":2,"name":"A secure note","notes":"text"},
  {"id":"bad id!","type":1,"name":"Odd","login":{"username":"x"}}
]"#;

/// One run: its arguments and the variables set on the child.
type Run = (Vec<String>, Vec<(String, String)>);

/// A `bw` that answers from a script and records each run.
struct Fake {
    answer: fn(&[&str]) -> Result<Output, RunError>,
    runs: Mutex<Vec<Run>>,
}

impl Fake {
    fn new(answer: fn(&[&str]) -> Result<Output, RunError>) -> Self {
        Self {
            answer,
            runs: Mutex::new(Vec::new()),
        }
    }

    fn runs(&self) -> Vec<Run> {
        self.runs.lock().unwrap().clone()
    }
}

impl Bw for Fake {
    fn run(&self, args: &[&str], env: &[(&str, &str)], _: Duration) -> Result<Output, RunError> {
        let env = env.iter().map(|(k, v)| (k.to_string(), v.to_string()));
        let owned = args.iter().map(|arg| arg.to_string()).collect();
        self.runs.lock().unwrap().push((owned, env.collect()));
        (self.answer)(args)
    }

    fn start(&self, _: &[&str]) -> Result<(), RunError> {
        Ok(())
    }
}

fn out(ok: bool, stdout: &str, stderr: &str) -> Result<Output, RunError> {
    Ok(Output {
        ok,
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.to_string(),
    })
}

/// A CLI that is signed in, locked, takes the password "right" (read from
/// nowhere: the fake only sees the run) and has the items above.
fn happy(args: &[&str]) -> Result<Output, RunError> {
    match args {
        ["status"] => out(true, r#"{"serverUrl":null,"status":"locked"}"#, ""),
        ["unlock", ..] => out(true, "S3SSI0NKEY==\n", ""),
        ["list", "items"] => out(true, ITEMS, ""),
        ["get", "password", "1111-aaaa"] => out(true, "hunter2", ""),
        ["get", "totp", "1111-aaaa"] => out(true, "123456\n", ""),
        ["sync"] => out(true, "Syncing complete.", ""),
        _ => out(false, "", "Not found."),
    }
}

fn unlocked() -> (Handle, Fake) {
    let handle = Vault::new_handle();
    let bw = Fake::new(happy);
    lock(&handle).password_box = Some(PasswordBox::default());
    work::unlock(&handle, &bw, Secret::new("right".to_string()));
    (handle, bw)
}

#[test]
fn status_json_gives_each_state() {
    let status = |text: &str| parse::status(text.as_bytes());
    assert_eq!(
        status(r#"{"status":"unauthenticated"}"#),
        Some(Status::SignedOut)
    );
    assert_eq!(
        status("? A new version is out\n{\"status\":\"locked\"}"),
        Some(Status::Locked)
    );
    assert_eq!(status(r#"{"status":"unlocked"}"#), Some(Status::Unlocked));
    assert_eq!(status(r#"{"status":"odd"}"#), None);
    assert_eq!(status("not json"), None);
}

#[test]
fn only_the_shown_fields_of_logins_are_kept() {
    let items = parse::items(ITEMS.as_bytes(), &HashMap::new()).unwrap();
    assert_eq!(
        items,
        vec![
            Item {
                id: "3333-cccc".to_string(),
                name: "A secure note".to_string(),
                kind: Kind::Note,
                notes: Secret::new("text".to_string()),
                ..Item::default()
            },
            Item {
                id: "2222-bbbb".to_string(),
                name: "Bank".to_string(),
                password: true,
                ..Item::default()
            },
            Item {
                id: "1111-aaaa".to_string(),
                name: "Example login".to_string(),
                username: "ann@example.com".to_string(),
                uri: Some("https://www.example.com/login".to_string()),
                totp: true,
                password: true,
                notes: Secret::new("secret note".to_string()),
                ..Item::default()
            },
        ]
    );
    let kept = format!("{items:?}");
    for secret in ["hunter2", "otpauth", "secret note"] {
        assert!(!kept.contains(secret), "{secret} was printed");
    }
    assert!(parse::items(b"{}", &HashMap::new()).is_none());
}

#[test]
fn hosts_and_web_addresses_are_read_from_a_uri() {
    assert_eq!(
        parse::host_of("https://user@www.Example.com:8443/a?b#c").as_deref(),
        Some("example.com")
    );
    assert_eq!(
        parse::host_of("example.org").as_deref(),
        Some("example.org")
    );
    assert_eq!(parse::host_of("  ").as_deref(), None);
    assert_eq!(
        parse::web_address("https://example.com"),
        Some("https://example.com")
    );
    assert_eq!(
        parse::web_address("HTTP://example.com/x"),
        Some("HTTP://example.com/x")
    );
    assert_eq!(parse::web_address("androidapp://com.example"), None);
    assert_eq!(parse::web_address("javascript:alert(1)"), None);
    assert!(parse::valid_id("1111-aaaa") && !parse::valid_id("a b") && !parse::valid_id(""));
}

#[test]
fn each_state_shows_its_one_row() {
    let row = |phase: Phase| rows::state_row(&phase).unwrap();
    let missing = row(Phase::NotInstalled);
    assert_eq!(missing.title, "Bitwarden CLI is not installed");
    assert_eq!(missing.subtitle, "Run: winget install Bitwarden.CLI");
    assert_eq!(
        missing.enter.unwrap().action,
        Action::Copy("winget install Bitwarden.CLI".to_string())
    );
    let signed_out = row(Phase::SignedOut);
    assert_eq!(signed_out.title, "Sign in to Bitwarden first");
    assert_eq!(signed_out.subtitle, "Run: bw login in a terminal");
    assert_eq!(
        signed_out.enter.unwrap().action,
        Action::Copy("bw login".to_string())
    );
    let locked = row(Phase::Locked);
    assert_eq!(locked.title, "Unlock Bitwarden");
    assert_eq!(
        locked.enter.unwrap().action,
        Action::Provider {
            provider: ID.to_string(),
            command: "unlock".to_string()
        }
    );
    assert!(row(Phase::Checking).enter.is_none());
    assert!(row(Phase::Loading).enter.is_none());
    let failed = row(Phase::Failed("No answer".to_string()));
    assert_eq!(failed.subtitle, "No answer");
    assert!(rows::state_row(&Phase::Ready).is_none());
}

fn example() -> Item {
    Item {
        id: "1111-aaaa".to_string(),
        name: "Example login".to_string(),
        username: "ann@example.com".to_string(),
        uri: Some("https://www.example.com/login".to_string()),
        totp: true,
        password: true,
        ..Item::default()
    }
}

#[test]
fn an_item_row_has_its_keys() {
    let row = rows::item_row(&example(), 7);
    assert_eq!(row.title, "Example login");
    assert_eq!(row.subtitle, "ann@example.com \u{b7} example.com");
    assert_eq!(row.enter.as_ref().unwrap().label, "Copy password");
    let command = |choice: &Option<crate::search::Choice>| match &choice.as_ref().unwrap().action {
        Action::Provider { command, .. } => Command::parse(command),
        _ => None,
    };
    assert_eq!(
        command(&row.enter),
        Some(Command::Password("1111-aaaa".into()))
    );
    assert_eq!(
        command(&row.shift_enter),
        Some(Command::Username("1111-aaaa".into()))
    );
    assert_eq!(
        command(&row.ctrl_enter),
        Some(Command::Totp("1111-aaaa".into()))
    );
    assert_eq!(
        row.tab_action.unwrap().action,
        Action::OpenUrl("https://www.example.com/login".to_string())
    );
    assert!(row.usage_key.is_none(), "picks would be saved to disk");

    let bare = rows::item_row(
        &Item {
            username: String::new(),
            uri: Some("androidapp://x".to_string()),
            totp: false,
            ..example()
        },
        0,
    );
    assert_eq!(bare.subtitle, "x");
    assert!(bare.shift_enter.is_none() && bare.ctrl_enter.is_none() && bare.tab_action.is_none());
}

#[test]
fn matching_reads_the_name_username_and_host() {
    let bank = Item {
        id: "2".to_string(),
        name: "Bank".to_string(),
        ..Item::default()
    };
    let items = vec![bank, example()];
    let titles = |text: &str| -> Vec<String> {
        rows::item_rows(&items, text, 8)
            .into_iter()
            .map(|row| row.title)
            .collect()
    };
    assert_eq!(titles(""), ["Bank", "Example login"]);
    assert_eq!(titles("bank"), ["Bank"]);
    assert_eq!(titles("ann@"), ["Example login"]);
    assert_eq!(titles("example.com"), ["Example login"]);
    assert!(titles("zzzz").is_empty());
    assert!(rows::score(&example(), "example") > rows::score(&example(), "ann"));
}

#[test]
fn commands_read_back_what_they_write() {
    for command in [
        Command::Unlock,
        Command::Retry,
        Command::Password("a-1".into()),
        Command::Username("a-1".into()),
        Command::Totp("a-1".into()),
    ] {
        assert_eq!(Command::parse(&command.text()), Some(command));
    }
    assert_eq!(Command::parse("other:1"), None);
}

#[test]
fn a_locked_cli_is_found_locked() {
    let handle = Vault::new_handle();
    let bw = Fake::new(happy);
    work::check(&handle, &bw);
    assert_eq!(lock(&handle).phase, Phase::Locked);
    let signed_out = Fake::new(|_| out(true, r#"{"status":"unauthenticated"}"#, ""));
    work::check(&handle, &signed_out);
    assert_eq!(lock(&handle).phase, Phase::SignedOut);
    let missing = Fake::new(|_| Err(RunError::NotFound));
    work::check(&handle, &missing);
    assert_eq!(lock(&handle).phase, Phase::NotInstalled);
    let slow = Fake::new(|_| Err(RunError::TimedOut));
    work::check(&handle, &slow);
    assert_eq!(
        lock(&handle).phase,
        Phase::Failed(work::NO_ANSWER.to_string())
    );
}

#[test]
fn unlocking_passes_the_password_only_in_the_childs_environment() {
    let (handle, bw) = unlocked();
    let runs = bw.runs();
    let (args, env) = &runs[0];
    assert_eq!(args, &["unlock", "--raw", "--passwordenv", PASSWORD_ENV]);
    assert_eq!(env, &[(PASSWORD_ENV.to_string(), "right".to_string())]);
    assert!(
        std::env::var(PASSWORD_ENV).is_err(),
        "WinCraft's own environment"
    );
    let (args, env) = &runs[1];
    assert_eq!(args, &["list", "items"]);
    assert_eq!(
        env,
        &[(SESSION_ENV.to_string(), "S3SSI0NKEY==".to_string())]
    );
    assert!(runs
        .iter()
        .all(|(args, _)| !args.iter().any(|arg| arg.contains("S3SSI0N"))));
    let vault = lock(&handle);
    assert_eq!(vault.phase, Phase::Ready);
    assert_eq!(vault.items.len(), 3);
    assert!(vault.password_box.is_none() && vault.open_palette && vault.unlocked());
}

#[test]
fn a_wrong_password_keeps_the_box_open_and_says_so() {
    let handle = Vault::new_handle();
    lock(&handle).password_box = Some(PasswordBox {
        error: None,
        busy: true,
    });
    let bw = Fake::new(|_| out(false, "", "Invalid master password."));
    work::unlock(&handle, &bw, Secret::new("wrong".to_string()));
    let vault = lock(&handle);
    assert_eq!(
        vault.password_box,
        Some(PasswordBox {
            error: Some(WRONG_PASSWORD.to_string()),
            busy: false
        })
    );
    assert!(!vault.unlocked());
}

#[test]
fn fetching_copies_go_to_the_host_thread_and_never_to_an_argument() {
    let (handle, bw) = unlocked();
    let password = work::fetch(&handle, &bw, Fetch::Password, "1111-aaaa").unwrap();
    assert_eq!(password.expose(), "hunter2");
    let totp = work::fetch(&handle, &bw, Fetch::Totp, "1111-aaaa").unwrap();
    assert_eq!(totp.expose(), "123456");
    let (args, env) = bw.runs().pop().unwrap();
    assert_eq!(args, ["get", "totp", "1111-aaaa"]);
    assert_eq!(env[0].0, SESSION_ENV);
    assert!(work::fetch(&handle, &bw, Fetch::Password, "a b; del").is_err());
    let error = work::fetch(&handle, &bw, Fetch::Password, "9999").unwrap_err();
    assert_eq!(error, "Not found.");
    assert_eq!(
        copied_line(Fetch::Password, 30),
        "Password copied. WinCraft clears it in 30 seconds."
    );
}

#[test]
fn a_lock_drops_the_key_and_items_and_beats_a_run_still_going() {
    let (handle, bw) = unlocked();
    let before = lock(&handle).generation();
    assert!(lock(&handle).forget());
    let vault = lock(&handle);
    assert!(!vault.unlocked() && vault.items.is_empty());
    assert_eq!(vault.phase, Phase::Unknown);
    drop(vault);
    let late = Secret::new("LATEKEY".to_string());
    assert!(
        !lock(&handle).keep_session(late, before),
        "a run from before the lock"
    );
    assert!(!lock(&handle).keep_items(vec![example()], before));
    assert!(!lock(&handle).forget(), "nothing left to lock");
    assert_eq!(
        work::fetch(&handle, &bw, Fetch::Password, "1111-aaaa").unwrap_err(),
        work::UNLOCK_FIRST
    );
}

#[test]
fn windows_locking_locks_the_vault() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{WTS_SESSION_LOCK, WTS_SESSION_UNLOCK};
    let old = keep::LockAfter::WindowsLocks;
    assert!(locks_on(
        WM_WTSSESSION_CHANGE,
        WTS_SESSION_LOCK as WPARAM,
        old
    ));
    assert!(!locks_on(
        WM_WTSSESSION_CHANGE,
        WTS_SESSION_UNLOCK as WPARAM,
        old
    ));
    assert!(!locks_on(
        host::PLUGIN_POST,
        WTS_SESSION_LOCK as WPARAM,
        old
    ));

    let (handle, _) = unlocked();
    let mut plugin = Bitwarden {
        handle: handle.clone(),
        hwnd: std::ptr::null_mut(),
    };
    plugin.on_windows_message(WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as WPARAM, 0);
    assert!(!lock(&handle).unlocked());
}

#[test]
fn syncing_reads_the_items_again() {
    let (handle, bw) = unlocked();
    lock(&handle).items.clear();
    work::sync(&handle, &bw).unwrap();
    assert_eq!(lock(&handle).items.len(), 3);
    lock(&handle).forget();
    assert_eq!(work::sync(&handle, &bw).unwrap_err(), work::UNLOCK_FIRST);
}

fn no_start(_: Handle, _: Job) {}

#[test]
fn the_provider_answers_only_behind_its_scope_word() {
    let handle = Vault::new_handle();
    let provider = VaultSearch {
        handle: handle.clone(),
        start: no_start,
    };
    assert_eq!(provider.scope(), Some("bw"));
    assert_eq!(SCOPE, "bw");
    assert!(!provider.blended() && provider.private());
    let router = crate::search::Router::new(
        vec![(Some(ID.to_string()), Box::new(provider))],
        &Default::default(),
    );
    assert_eq!(
        router
            .split("bw github")
            .map(|(scope, rest)| (scope, rest.to_string())),
        Some(("bw".to_string(), "github".to_string()))
    );
    assert!(router.split("bwgithub").is_none());
    assert!(router.is_private(Some("bw")) && !router.is_private(None));
}

#[test]
fn the_provider_checks_first_then_shows_items() {
    let handle = Vault::new_handle();
    let mut provider = VaultSearch {
        handle: handle.clone(),
        start: no_start,
    };
    let context = crate::search::test_context();
    let query = |text: &str| Query {
        text: text.to_string(),
        prefix: Some("bw".to_string()),
        limit: 8,
    };
    let rows = provider.query(&query(""), &context);
    assert_eq!(rows[0].title, rows::CHECKING);
    assert!(provider.waiting());
    lock(&handle).phase = Phase::Ready;
    lock(&handle).items = vec![example()];
    assert_eq!(
        provider.query(&query("exa"), &context)[0].title,
        "Example login"
    );
    assert_eq!(provider.act("unlock", &context), Reply::Hide);
    assert!(lock(&handle).password_box.is_some());
    assert_eq!(provider.act("username:1111-aaaa", &context), Reply::Hide);
    assert!(matches!(
        lock(&handle).copies.as_slice(),
        [Clip::Plain(name)] if name == "ann@example.com"
    ));
    assert_eq!(
        rows_for(&Phase::Locked, &[example()], "", 8)[0].title,
        rows::UNLOCK
    );
}

#[test]
fn a_palette_opening_asks_again_unless_unlocked() {
    let mut vault = Vault::default();
    vault.phase = Phase::NotInstalled;
    vault.palette_opened();
    assert_eq!(vault.phase, Phase::Unknown);
    vault.phase = Phase::Ready;
    vault.palette_opened();
    assert_eq!(vault.phase, Phase::Ready);
}

#[test]
fn bw_is_looked_for_in_the_setting_then_path_then_install_places() {
    let homes = Homes {
        appdata: Some(PathBuf::from(r"C:\A")),
        local_appdata: Some(PathBuf::from(r"C:\L")),
        user_profile: None,
        program_data: None,
    };
    assert_eq!(
        candidates(r#" "D:\tools\bw.exe" "#, Some(r"C:\x"), &homes),
        [PathBuf::from(r"D:\tools\bw.exe")]
    );
    let found = candidates("", Some(r"C:\x;;C:\y"), &homes);
    assert_eq!(found[0], PathBuf::from(r"C:\x\bw.exe"));
    assert_eq!(found[1], PathBuf::from(r"C:\x\bw.cmd"));
    assert!(found.contains(&PathBuf::from(r"C:\A\npm\bw.cmd")));
    assert!(found.contains(&PathBuf::from(r"C:\L\Microsoft\WinGet\Links\bw.exe")));
    assert_eq!(found.len(), 8);
}

#[test]
fn errors_are_short_and_hide_secrets() {
    assert_eq!(short_error("\n  Not found.\nmore", &[]), "Not found.");
    assert_eq!(
        short_error("bad key S3SSI0NKEY== here", &["S3SSI0NKEY=="]),
        "bad key (hidden) here"
    );
    assert_eq!(short_error(&"x".repeat(300), &[]).chars().count(), 120);
    assert_eq!(short_error("", &[]), "no answer");
}

#[test]
fn secrets_are_wiped_and_never_printed() {
    let secret = Secret::new("hunter2".to_string());
    assert_eq!(format!("{secret:?}"), "Secret(hidden)");
    let mut text = "hunter2".to_string();
    wipe(&mut text);
    assert!(text.is_empty());
}

#[test]
fn the_clear_setting_stays_in_range() {
    assert_eq!(clear_seconds(&serde_json::json!({})), 30);
    assert_eq!(clear_seconds(&serde_json::json!({"clear_seconds": 1})), 5);
    assert_eq!(
        clear_seconds(&serde_json::json!({"clear_seconds": 9999})),
        600
    );
    assert_eq!(clear_seconds(&serde_json::json!({"clear_seconds": 45})), 45);
}

mod kinds;
mod notes_card;
mod search;
