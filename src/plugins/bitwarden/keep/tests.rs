use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::WPARAM;
use windows_sys::Win32::UI::WindowsAndMessaging::{WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK};

use super::*;
use crate::core::traits::WinCraftPlugin;
use crate::plugins::bitwarden::vault::{Handle, Vault};
use crate::plugins::bitwarden::work::lock;
use crate::plugins::bitwarden::{jobs, Bitwarden};

const KEY_TEXT: &str = "S3SSI0NKEY==";
const NOW: u64 = 1_800_000_000;

/// A stand-in for DPAPI: flips every byte, and refuses what it did not seal.
struct Flip;

impl Seal for Flip {
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        let mut out = vec![0xA5];
        out.extend(plain.iter().map(|byte| !byte));
        Some(out)
    }

    fn open(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        let (first, rest) = sealed.split_first()?;
        (*first == 0xA5).then(|| rest.iter().map(|byte| !byte).collect())
    }
}

/// A file of this test alone, deleted first.
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "wincraft-bw-keep-{}-{name}.session",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn settings(mode: &str) -> serde_json::Value {
    serde_json::json!({ KEY: mode })
}

/// A vault unlocked at `at` under `mode`, with its session file at `path`.
fn unlocked(path: &Path, mode: LockAfter, at: u64) -> Handle {
    let handle = Vault::new_handle();
    {
        let mut vault = lock(&handle);
        vault.keep_file = Some(path.to_path_buf());
        vault.lock_after = mode;
        let generation = vault.generation();
        assert!(vault.keep_restored(Secret::new(KEY_TEXT.to_string()), at, generation));
    }
    handle
}

fn plugin(handle: &Handle) -> Bitwarden {
    Bitwarden {
        handle: handle.clone(),
        hwnd: std::ptr::null_mut(),
    }
}

#[test]
fn the_setting_reads_its_three_choices_and_defaults_to_a_day() {
    assert_eq!(
        LockAfter::from_settings(&settings(WINDOWS_LOCKS)),
        LockAfter::WindowsLocks
    );
    assert_eq!(LockAfter::from_settings(&settings(DAY)), LockAfter::Day);
    assert_eq!(LockAfter::from_settings(&settings(WEEK)), LockAfter::Week);
    assert_eq!(
        LockAfter::from_settings(&serde_json::json!({})),
        LockAfter::Day
    );
    assert_eq!(LockAfter::from_settings(&settings("Never")), LockAfter::Day);
    let defaults = Bitwarden::new().default_settings();
    assert_eq!(LockAfter::from_settings(&defaults), LockAfter::Day);
    assert_eq!(defaults[KEY], DAY);
}

#[test]
fn the_time_left_counts_from_the_unlock() {
    let day = 24 * 60 * 60;
    assert_eq!(left(LockAfter::Day, Some(NOW), NOW), Some(day));
    assert_eq!(left(LockAfter::Day, Some(NOW), NOW + 100), Some(day - 100));
    assert!(!due(LockAfter::Day, Some(NOW), NOW + day - 1));
    assert!(due(LockAfter::Day, Some(NOW), NOW + day));
    assert!(!due(LockAfter::Week, Some(NOW), NOW + 6 * day));
    assert!(due(LockAfter::Week, Some(NOW), NOW + 7 * day));
    assert_eq!(left(LockAfter::WindowsLocks, Some(NOW), NOW), None);
    assert!(!due(LockAfter::WindowsLocks, Some(0), NOW));
    assert_eq!(left(LockAfter::Day, None, NOW), None);
}

#[test]
fn a_saved_key_comes_back_and_a_bad_or_old_file_is_deleted() {
    let path = scratch("round");
    let key = Secret::new(KEY_TEXT.to_string());
    assert!(save(&path, &Flip, &key, NOW, LockAfter::Week));
    let on_disk = std::fs::read(&path).unwrap();
    assert!(!String::from_utf8_lossy(&on_disk).contains(KEY_TEXT));
    let (back, at) = load(&path, &Flip, LockAfter::Week, NOW + 60).unwrap();
    assert_eq!((back.expose(), at), (KEY_TEXT, NOW));
    assert!(path.exists());

    // Run out under the mode set now, even if it was saved under a week.
    assert!(load(&path, &Flip, LockAfter::Day, NOW + 24 * 60 * 60).is_none());
    assert!(!path.exists());

    std::fs::write(&path, b"not sealed").unwrap();
    assert!(load(&path, &Flip, LockAfter::Day, NOW).is_none());
    assert!(!path.exists(), "a corrupt file is deleted");

    std::fs::write(
        &path,
        Flip.seal(b"wincraft-bw 1\nAfter a day\nsoon\nKEY").unwrap(),
    )
    .unwrap();
    assert!(load(&path, &Flip, LockAfter::Day, NOW).is_none());
    assert!(!path.exists(), "a file with a bad time is deleted");

    assert!(save(&path, &Flip, &key, NOW, LockAfter::WindowsLocks));
    assert!(load(&path, &Flip, LockAfter::Day, NOW).is_none());
    assert!(!path.exists(), "a file saved under the old way is deleted");

    assert!(load(&path, &Flip, LockAfter::Day, NOW).is_none(), "no file");
}

#[test]
fn dpapi_opens_what_it_sealed() {
    let sealed = Dpapi.seal(b"wincraft test").unwrap();
    assert!(!sealed.windows(8).any(|part| part == b"wincraft"));
    assert_eq!(Dpapi.open(&sealed).unwrap(), b"wincraft test");
    assert!(Dpapi.open(b"not sealed").is_none());
}

#[test]
fn a_start_takes_the_key_back_only_under_a_time_limit() {
    let path = scratch("restore");
    let key = Secret::new(KEY_TEXT.to_string());
    assert!(save(&path, &Flip, &key, NOW, LockAfter::Day));
    let mut vault = Vault::default();
    vault.keep_file = Some(path.to_path_buf());
    vault.lock_after = LockAfter::Day;
    assert!(restore(&mut vault, &Flip, NOW + 10));
    assert!(vault.unlocked());
    assert_eq!(vault.unlocked_at(), Some(NOW));
    assert_eq!(vault.session().unwrap().expose(), KEY_TEXT);

    let mut old_way = Vault::default();
    old_way.keep_file = Some(path.clone());
    old_way.lock_after = LockAfter::WindowsLocks;
    assert!(!restore(&mut old_way, &Flip, NOW + 10));
    assert!(!old_way.unlocked());
    assert!(!path.exists(), "the old way keeps nothing on disk");

    let mut tests = Vault::default();
    assert!(!restore(&mut tests, &Flip, NOW), "no file without a path");
}

#[test]
fn a_windows_lock_locks_only_under_the_old_way() {
    let lock_msg = |plugin: &mut Bitwarden| {
        plugin.on_windows_message(WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as WPARAM, 0)
    };
    for mode in [LockAfter::Day, LockAfter::Week] {
        let handle = unlocked(&scratch("screen"), mode, now());
        lock_msg(&mut plugin(&handle));
        assert!(lock(&handle).unlocked(), "{mode:?}");
    }
    let handle = unlocked(&scratch("screen-old"), LockAfter::WindowsLocks, now());
    lock_msg(&mut plugin(&handle));
    assert!(!lock(&handle).unlocked());
}

#[test]
fn the_vault_locks_once_its_time_ran_out() {
    let path = scratch("due");
    let day = 24 * 60 * 60;
    let handle = unlocked(&path, LockAfter::Day, NOW);
    assert!(save(
        &path,
        &Flip,
        &Secret::new(KEY_TEXT.to_string()),
        NOW,
        LockAfter::Day
    ));
    assert_eq!(lock(&handle).left(NOW + 60), Some(day - 60));
    assert!(!jobs::lock_if_due(&handle, NOW + day - 1));
    assert!(lock(&handle).unlocked());
    assert!(jobs::lock_if_due(&handle, NOW + day));
    let vault = lock(&handle);
    assert!(!vault.unlocked() && vault.unlocked_at().is_none());
    assert_eq!(
        vault.notices,
        vec![LockAfter::Day.expired_line().to_string()]
    );
    assert!(!path.exists(), "the session file goes with the lock");
    assert_eq!(vault.left(NOW + day), None);
}

#[test]
fn quitting_keeps_the_file_and_switching_off_deletes_it() {
    let path = scratch("stop");
    let handle = unlocked(&path, LockAfter::Week, NOW);
    assert!(save(
        &path,
        &Flip,
        &Secret::new(KEY_TEXT.to_string()),
        NOW,
        LockAfter::Week
    ));
    plugin(&handle).stop(true);
    assert!(!lock(&handle).unlocked(), "the key leaves memory");
    assert!(path.exists(), "the next start takes it back");

    let handle = unlocked(&path, LockAfter::Week, NOW);
    plugin(&handle).stop(false);
    assert!(!lock(&handle).unlocked());
    assert!(!path.exists());

    let handle = unlocked(&path, LockAfter::WindowsLocks, NOW);
    std::fs::write(&path, b"left over").unwrap();
    plugin(&handle).stop(true);
    assert!(!lock(&handle).unlocked() && !path.exists(), "the old way");
}

#[test]
fn switching_the_setting_saves_or_deletes_the_file() {
    let path = scratch("switch");
    let handle = unlocked(&path, LockAfter::WindowsLocks, now());
    let mut plugin = plugin(&handle);
    plugin.on_settings_changed(&settings(WEEK));
    assert_eq!(lock(&handle).lock_after, LockAfter::Week);
    assert!(
        path.exists(),
        "an unlocked vault is saved for the next start"
    );
    let (key, _) = load(&path, &Dpapi, LockAfter::Week, now()).unwrap();
    assert_eq!(key.expose(), KEY_TEXT);

    plugin.on_settings_changed(&settings(WINDOWS_LOCKS));
    assert!(!path.exists());
    assert!(
        lock(&handle).unlocked(),
        "switching does not lock by itself"
    );

    lock(&handle).forget();
    plugin.on_settings_changed(&settings(DAY));
    assert!(!path.exists(), "a locked vault saves nothing");
}

#[test]
fn the_lock_command_deletes_the_file_even_when_already_locked() {
    let path = scratch("command");
    std::fs::write(&path, b"left over").unwrap();
    let handle = Vault::new_handle();
    lock(&handle).keep_file = Some(path.clone());
    jobs::lock_now(&handle, "a test");
    assert!(!path.exists());
}
