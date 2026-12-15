//! The "Lock the vault" setting, and keeping the session key across a
//! WinCraft restart or update for "After a day" and "After a week". The key
//! is saved with the unlock time in one file, encrypted with Windows DPAPI
//! for the current Windows user, so only that user on this PC can read it.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

use super::secret::{wipe, wipe_bytes, Secret};
use super::vault::Vault;

pub const KEY: &str = "lock_after";
pub const LABEL: &str = "Lock the vault";
pub const HELP: &str = "When WinCraft locks Bitwarden again. A day or a week keeps it unlocked through screen locks and WinCraft updates.";
pub const WINDOWS_LOCKS: &str = "When Windows locks";
pub const DAY: &str = "After a day";
pub const WEEK: &str = "After a week";
pub const CHOICES: &[&str] = &[WINDOWS_LOCKS, DAY, WEEK];

const FILE_NAME: &str = "bitwarden.session";
const HEADER: &str = "wincraft-bw 1";
const DAY_SECS: u64 = 24 * 60 * 60;

/// When the vault locks by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockAfter {
    /// The old way: at every Windows lock and stop, with nothing on disk.
    WindowsLocks,
    Day,
    Week,
}

impl LockAfter {
    pub fn label(self) -> &'static str {
        match self {
            LockAfter::WindowsLocks => WINDOWS_LOCKS,
            LockAfter::Day => DAY,
            LockAfter::Week => WEEK,
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        [LockAfter::WindowsLocks, LockAfter::Day, LockAfter::Week]
            .into_iter()
            .find(|mode| mode.label() == label)
    }

    /// The setting; a missing or unknown value is the default, a day.
    pub fn from_settings(settings: &serde_json::Value) -> Self {
        settings[KEY]
            .as_str()
            .and_then(Self::from_label)
            .unwrap_or(LockAfter::Day)
    }

    /// How long the vault stays unlocked, or None for the old way.
    pub fn limit(self) -> Option<u64> {
        match self {
            LockAfter::WindowsLocks => None,
            LockAfter::Day => Some(DAY_SECS),
            LockAfter::Week => Some(7 * DAY_SECS),
        }
    }

    /// The notice when the time ran out.
    pub fn expired_line(self) -> &'static str {
        match self {
            LockAfter::Week => {
                "WinCraft locked your Bitwarden vault: a week passed since you unlocked it."
            }
            _ => "WinCraft locked your Bitwarden vault: a day passed since you unlocked it.",
        }
    }
}

/// The time now, in seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Seconds left before a vault unlocked at `at` must lock, or None when
/// `mode` has no time limit or the vault is not unlocked.
pub fn left(mode: LockAfter, at: Option<u64>, now: u64) -> Option<u64> {
    let limit = mode.limit()?;
    Some(at?.saturating_add(limit).saturating_sub(now))
}

/// The vault unlocked at `at` must lock now.
pub fn due(mode: LockAfter, at: Option<u64>, now: u64) -> bool {
    left(mode, at, now) == Some(0)
}

/// Where the session file lives. None in tests, so no test can touch the
/// file of the WinCraft that runs on the same PC.
pub fn home() -> Option<PathBuf> {
    if cfg!(test) {
        None
    } else {
        Some(crate::core::config::plugins_dir().join(FILE_NAME))
    }
}

/// Encrypts and decrypts the file's bytes: DPAPI, or a fake in tests.
pub trait Seal {
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>>;
    fn open(&self, sealed: &[u8]) -> Option<Vec<u8>>;
}

/// Windows DPAPI for the current user, never with a prompt.
pub struct Dpapi;

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    }
}

/// Copies DPAPI's output and frees it; plain text is wiped first.
fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    let bytes = unsafe { std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize) };
    let copy = bytes.to_vec();
    bytes.iter_mut().for_each(|byte| *byte = 0);
    unsafe { LocalFree(out.pbData as HLOCAL) };
    copy
}

impl Seal for Dpapi {
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        let input = blob(plain);
        let mut out = blob(&[]);
        let ok = unsafe {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        (ok != 0).then(|| take(out))
    }

    fn open(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        let input = blob(sealed);
        let mut out = blob(&[]);
        let ok = unsafe {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        (ok != 0).then(|| take(out))
    }
}

/// Writes the key, its unlock time and the mode, encrypted.
pub fn save(path: &Path, seal: &dyn Seal, key: &Secret, at: u64, mode: LockAfter) -> bool {
    let mut plain = format!("{HEADER}\n{}\n{at}\n{}", mode.label(), key.expose());
    let sealed = seal.seal(plain.as_bytes());
    wipe(&mut plain);
    let Some(sealed) = sealed else {
        log::warn!("bitwarden: could not encrypt the session file");
        return false;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    match std::fs::write(path, sealed) {
        Ok(()) => true,
        Err(error) => {
            log::warn!("bitwarden: could not save the session file: {error}");
            false
        }
    }
}

/// Reads the saved key and its unlock time, if the file is there, can be
/// read and has not run out under `mode`. A file that cannot be used is
/// deleted.
pub fn load(path: &Path, seal: &dyn Seal, mode: LockAfter, now: u64) -> Option<(Secret, u64)> {
    let sealed = std::fs::read(path).ok()?;
    let found = seal.open(&sealed).and_then(|mut plain| {
        let found = parse(&plain);
        wipe_bytes(&mut plain);
        found
    });
    match found {
        Some((key, at, saved)) if saved != LockAfter::WindowsLocks && !due(mode, Some(at), now) => {
            Some((key, at))
        }
        _ => {
            delete(path);
            None
        }
    }
}

fn parse(plain: &[u8]) -> Option<(Secret, u64, LockAfter)> {
    let text = std::str::from_utf8(plain).ok()?;
    let mut lines = text.splitn(4, '\n');
    if lines.next()? != HEADER {
        return None;
    }
    let mode = LockAfter::from_label(lines.next()?)?;
    let at = lines.next()?.parse().ok()?;
    let key = lines.next()?;
    if key.is_empty() || key.contains(char::is_whitespace) {
        return None;
    }
    Some((Secret::new(key.to_string()), at, mode))
}

pub fn delete(path: &Path) {
    match std::fs::remove_file(path) {
        Ok(()) => log::info!("bitwarden: session file deleted"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => log::warn!("bitwarden: could not delete the session file: {error}"),
    }
}

/// Saves the vault's key when its mode keeps it across restarts.
pub fn store(vault: &Vault, seal: &dyn Seal) -> bool {
    let (Some(path), Some(key), Some(at)) =
        (&vault.keep_file, vault.session(), vault.unlocked_at())
    else {
        return false;
    };
    vault.lock_after.limit().is_some() && save(path, seal, &key, at, vault.lock_after)
}

/// Deletes the vault's session file, if it has one.
pub fn drop_file(vault: &Vault) {
    if let Some(path) = &vault.keep_file {
        delete(path);
    }
}

/// Takes the saved key back at start. True when there was a usable one;
/// it still has to pass `bw status` before the items are read.
pub fn restore(vault: &mut Vault, seal: &dyn Seal, now: u64) -> bool {
    let Some(path) = vault.keep_file.clone() else {
        return false;
    };
    if vault.lock_after.limit().is_none() {
        delete(&path);
        return false;
    }
    let Some((key, at)) = load(&path, seal, vault.lock_after, now) else {
        return false;
    };
    let generation = vault.generation();
    vault.keep_restored(key, at, generation)
}

#[cfg(test)]
mod tests;
