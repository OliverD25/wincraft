//! The runs of `bw`, each on a thread of its own (see `jobs`), written
//! against the `Bw` seam so tests drive them with a fake. Errors come back
//! as short lines with every secret blanked.

use std::sync::MutexGuard;
use std::time::Duration;

use super::parse::{self, Status};
use super::runner::{short_error, Bw, RunError};
use super::secret::{wipe, wipe_bytes, Secret};
use super::vault::{Handle, Phase, Vault};

pub const STATUS_WAIT: Duration = Duration::from_secs(20);
pub const UNLOCK_WAIT: Duration = Duration::from_secs(60);
pub const LIST_WAIT: Duration = Duration::from_secs(90);
pub const GET_WAIT: Duration = Duration::from_secs(30);
pub const SYNC_WAIT: Duration = Duration::from_secs(120);

/// The child's variable for the master password; WinCraft's own
/// environment never holds it.
pub const PASSWORD_ENV: &str = "BW_WINCRAFT_PW";
/// The variable `bw` reads the session key from.
pub const SESSION_ENV: &str = "BW_SESSION";

pub const WRONG_PASSWORD: &str = "Wrong master password.";
pub const NO_ANSWER: &str = "Bitwarden did not answer in time.";
pub const NOT_INSTALLED: &str = "WinCraft cannot find the Bitwarden CLI.";
pub const UNLOCK_FIRST: &str = "Unlock Bitwarden first: type bw and a space in the palette.";
pub const SYNCED: &str = "WinCraft synced your Bitwarden vault.";

pub fn lock(handle: &Handle) -> MutexGuard<'_, Vault> {
    handle
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn session_env(session: &Option<Secret>) -> Vec<(&'static str, &str)> {
    session
        .iter()
        .map(|key| (SESSION_ENV, key.expose()))
        .collect()
}

/// A failed run as a short line.
fn run_error(error: RunError, secrets: &[&str]) -> String {
    match error {
        RunError::NotFound => NOT_INSTALLED.to_string(),
        RunError::TimedOut => NO_ANSWER.to_string(),
        RunError::Failed(text) => short_error(&text, secrets),
    }
}

/// Asks `bw status` where the vault stands. With a key and an unlocked
/// vault, reads the items when there are none yet.
pub fn check(handle: &Handle, bw: &dyn Bw) {
    let (session, generation) = {
        let vault = lock(handle);
        (vault.session(), vault.generation())
    };
    let secret = session.as_ref().map_or("", Secret::expose);
    let phase = match bw.run(&["status"], &session_env(&session), STATUS_WAIT) {
        Err(RunError::NotFound) => Phase::NotInstalled,
        Err(error) => Phase::Failed(run_error(error, &[secret])),
        Ok(out) => match parse::status(&out.stdout) {
            Some(Status::SignedOut) => Phase::SignedOut,
            Some(Status::Unlocked) if session.is_some() => {
                let empty = lock(handle).items.is_empty();
                if empty {
                    load(handle, bw, generation);
                } else {
                    lock(handle).set_phase(Phase::Ready, generation);
                }
                return;
            }
            Some(_) => {
                // A key that `bw lock` elsewhere made useless is dropped.
                let mut vault = lock(handle);
                if session.is_some() && vault.generation() == generation {
                    vault.forget();
                }
                let generation = vault.generation();
                vault.set_phase(Phase::Locked, generation);
                return;
            }
            None => Phase::Failed(short_error(&out.stderr, &[secret])),
        },
    };
    lock(handle).set_phase(phase, generation);
}

/// Whether `bw` said the master password was wrong.
fn wrong_password(printed: &str) -> bool {
    printed.to_lowercase().contains("invalid master password")
}

/// Shows `error` under the password box, which stays open.
fn box_error(handle: &Handle, error: String) {
    let mut vault = lock(handle);
    if let Some(open) = vault.password_box.as_mut() {
        open.error = Some(error);
        open.busy = false;
    }
    vault.news = true;
}

/// `bw unlock` with the password in the child's environment. On success
/// the key is kept, the items are read and the box closes; on failure the
/// box stays open and says why.
pub fn unlock(handle: &Handle, bw: &dyn Bw, password: Secret) {
    let generation = lock(handle).generation();
    let result = bw.run(
        &["unlock", "--raw", "--passwordenv", PASSWORD_ENV],
        &[(PASSWORD_ENV, password.expose())],
        UNLOCK_WAIT,
    );
    drop(password);
    let mut out = match result {
        Ok(out) => out,
        Err(error) => return box_error(handle, run_error(error, &[])),
    };
    let key = Secret::new(String::from_utf8_lossy(&out.stdout).trim().to_string());
    let usable = out.ok && !key.is_empty() && !key.expose().contains(char::is_whitespace);
    if !usable {
        let mut printed = format!("{}\n{}", out.stderr, key.expose());
        wipe_bytes(&mut out.stdout);
        let error = if wrong_password(&printed) {
            WRONG_PASSWORD.to_string()
        } else {
            short_error(&out.stderr, &[key.expose()])
        };
        wipe(&mut printed);
        return box_error(handle, error);
    }
    wipe_bytes(&mut out.stdout);
    if !lock(handle).keep_session(key, generation) {
        return;
    }
    {
        let mut vault = lock(handle);
        vault.password_box = None;
        vault.open_palette = true;
    }
    load(handle, bw, generation);
}

/// `bw list items`, keeping only what the palette shows.
pub fn load(handle: &Handle, bw: &dyn Bw, generation: u64) {
    let Some(session) = lock(handle).session() else {
        return;
    };
    lock(handle).set_phase(Phase::Loading, generation);
    let result = bw.run(
        &["list", "items"],
        &session_env(&Some(session.clone())),
        LIST_WAIT,
    );
    let phase = match result {
        Ok(mut out) if out.ok => {
            let items = parse::items(&out.stdout);
            wipe_bytes(&mut out.stdout);
            match items {
                Some(items) => {
                    lock(handle).keep_items(items, generation);
                    return;
                }
                None => Phase::Failed("WinCraft could not read the vault list.".to_string()),
            }
        }
        Ok(out) => Phase::Failed(short_error(&out.stderr, &[session.expose()])),
        Err(error) => Phase::Failed(run_error(error, &[session.expose()])),
    };
    lock(handle).set_phase(phase, generation);
}

/// What `bw get` reads for one item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fetch {
    Password,
    Totp,
}

impl Fetch {
    pub fn arg(self) -> &'static str {
        match self {
            Fetch::Password => "password",
            Fetch::Totp => "totp",
        }
    }

    /// For notices: "Password copied", "2FA code copied".
    pub fn noun(self) -> &'static str {
        match self {
            Fetch::Password => "Password",
            Fetch::Totp => "2FA code",
        }
    }
}

/// `bw get password <id>` or `bw get totp <id>`, the key in the child's
/// environment.
pub fn fetch(handle: &Handle, bw: &dyn Bw, what: Fetch, id: &str) -> Result<Secret, String> {
    if !parse::valid_id(id) {
        return Err("WinCraft did not run Bitwarden: the item id looks wrong.".to_string());
    }
    let session = lock(handle).session().ok_or(UNLOCK_FIRST.to_string())?;
    let result = bw.run(
        &["get", what.arg(), id],
        &session_env(&Some(session.clone())),
        GET_WAIT,
    );
    let mut out = result.map_err(|error| run_error(error, &[session.expose()]))?;
    let text = String::from_utf8_lossy(&out.stdout)
        .trim_end_matches(['\r', '\n'])
        .to_string();
    wipe_bytes(&mut out.stdout);
    let text = Secret::new(text);
    if !out.ok {
        return Err(short_error(&out.stderr, &[session.expose(), text.expose()]));
    }
    if text.is_empty() {
        return Err(format!("Bitwarden has no {} for this item.", what.arg()));
    }
    Ok(text)
}

/// `bw sync`, then the items again.
pub fn sync(handle: &Handle, bw: &dyn Bw) -> Result<(), String> {
    let (session, generation) = {
        let vault = lock(handle);
        (vault.session(), vault.generation())
    };
    let session = session.ok_or(UNLOCK_FIRST.to_string())?;
    let out = bw
        .run(&["sync"], &session_env(&Some(session.clone())), SYNC_WAIT)
        .map_err(|error| run_error(error, &[session.expose()]))?;
    if !out.ok {
        return Err(short_error(&out.stderr, &[session.expose()]));
    }
    load(handle, bw, generation);
    Ok(())
}
