//! Starting the runs of `work` on threads of their own, finding `bw` first,
//! and waking the palette, the password box and the plugin when one ends.

use super::keep;
use super::runner::{self, Bw, Cli};
use super::secret::Secret;
use super::vault::{Clip, Handle, Phase};
use super::work::{self, lock, Fetch, NOT_INSTALLED};
use crate::core::{clipboard, host};
use windows_sys::Win32::Foundation::HWND;

pub const NOTICE_TITLE: &str = "Bitwarden";
pub const USERNAME_COPIED: &str = "Username copied by WinCraft.";
const CLIPBOARD_BUSY: &str = "WinCraft could not use the clipboard. Try again.";

/// The `host::post_to_plugins` id: "BW" and a number, unlikely to clash.
pub const POST_ID: usize = 0x4257_0001;

pub enum Job {
    Check,
    Unlock(Secret),
    /// Copies a password or a 2FA code of the item with this id.
    Copy(Fetch, String),
    /// Opens the Show window on the item with this id.
    Show(String),
    Sync,
}

/// The `bw` to run, from the setting or the usual places.
fn cli(handle: &Handle) -> Option<Cli> {
    let setting = lock(handle).bw_path.clone();
    let found = runner::find(&setting);
    lock(handle).found.clone_from(&found);
    found.map(|path| Cli { path })
}

/// Runs `job` on a new thread.
pub fn start(handle: Handle, job: Job) {
    let started = std::thread::Builder::new()
        .name("bitwarden".to_string())
        .spawn(move || {
            run(&handle, job);
            wake(&handle);
        });
    if started.is_err() {
        log::warn!("bitwarden: could not start a thread for bw");
    }
}

fn run(handle: &Handle, job: Job) {
    let Some(cli) = cli(handle) else {
        let mut vault = lock(handle);
        let generation = vault.generation();
        vault.set_phase(Phase::NotInstalled, generation);
        if let Some(open) = vault.password_box.as_mut() {
            open.busy = false;
            open.error = Some(NOT_INSTALLED.to_string());
        }
        if matches!(job, Job::Copy(..) | Job::Show(_) | Job::Sync) {
            vault.notices.push(NOT_INSTALLED.to_string());
        }
        return;
    };
    match job {
        Job::Check => work::check(handle, &cli),
        Job::Unlock(password) => {
            work::unlock(handle, &cli, password);
            let vault = lock(handle);
            if vault.unlocked() {
                log::info!("bitwarden: vault unlocked");
                keep::store(&vault, &keep::Dpapi);
            }
        }
        Job::Copy(what, id) => copy(handle, &cli, what, &id),
        Job::Show(id) => show(handle, &cli, &id),
        Job::Sync => {
            let line = match work::sync(handle, &cli) {
                Ok(()) => work::SYNCED.to_string(),
                Err(error) => format!("WinCraft could not sync Bitwarden: {error}"),
            };
            lock(handle).notices.push(line);
        }
    }
}

/// The notice after a secret was copied.
pub fn copied_line(what: Fetch, seconds: u64) -> String {
    format!(
        "{} copied. WinCraft clears it in {seconds} seconds.",
        what.noun()
    )
}

fn copy(handle: &Handle, bw: &dyn Bw, what: Fetch, id: &str) {
    match work::fetch(handle, bw, what, id) {
        Ok(secret) => lock(handle).copies.push(Clip::Secret(what, secret)),
        Err(error) => {
            let line = format!("WinCraft could not copy the {}: {error}", what.arg());
            lock(handle).notices.push(line);
        }
    }
}

fn show(handle: &Handle, bw: &dyn Bw, id: &str) {
    let generation = lock(handle).generation();
    match work::shown(handle, bw, id) {
        Ok(shown) => {
            lock(handle).keep_shown(shown, generation);
        }
        Err(error) => {
            let line = format!("WinCraft could not show this item: {error}");
            lock(handle).notices.push(line);
        }
    }
}

/// Puts what the runs fetched on the clipboard and shows the notices. Host
/// thread only: `owner` is the host window, which the clipboard needs.
pub fn deliver(handle: &Handle, owner: HWND) {
    let (copies, notices, seconds) = {
        let mut vault = lock(handle);
        (
            std::mem::take(&mut vault.copies),
            std::mem::take(&mut vault.notices),
            vault.clear_seconds,
        )
    };
    for copy in copies {
        let line = match copy {
            Clip::Secret(what, secret) => match clipboard::put_secret(owner, secret.expose()) {
                Some(sequence) => {
                    clipboard::clear_later(sequence, seconds);
                    copied_line(what, seconds)
                }
                None => CLIPBOARD_BUSY.to_string(),
            },
            Clip::Plain(text) => {
                if clipboard::put_text(owner, &text) {
                    USERNAME_COPIED.to_string()
                } else {
                    CLIPBOARD_BUSY.to_string()
                }
            }
        };
        host::notify(NOTICE_TITLE, &line);
    }
    for line in notices {
        host::notify(NOTICE_TITLE, &line);
    }
}

/// Locks the vault in memory at once, deletes the session file, then runs
/// `bw lock` without waiting, so it also works while WinCraft quits.
pub fn lock_now(handle: &Handle, why: &str) {
    let (had, found) = {
        let mut vault = lock(handle);
        keep::drop_file(&vault);
        (vault.forget(), vault.found.clone())
    };
    if !had {
        return;
    }
    log::info!("bitwarden: vault locked ({why})");
    if let Some(path) = found {
        if let Err(error) = (Cli { path }).start(&["lock"]) {
            log::warn!("bitwarden: bw lock did not start: {error:?}");
        }
    }
    wake(handle);
}

/// Locks the vault when its time under "Lock the vault" ran out, and says
/// so. True when it locked.
pub fn lock_if_due(handle: &Handle, now: u64) -> bool {
    {
        let mut vault = lock(handle);
        if !vault.due(now) {
            return false;
        }
        let line = vault.lock_after.expired_line().to_string();
        vault.notices.push(line);
    }
    lock_now(handle, "its time ran out");
    true
}

/// Tells the plugin (notices, the palette to open) and the UI (the password
/// box, the palette's rows) that something changed.
pub fn wake(handle: &Handle) {
    host::post_to_plugins(POST_ID);
    if let Some(ctx) = lock(handle).repaint.clone() {
        ctx.request_repaint_of(super::password_box::viewport_id());
        ctx.request_repaint_of(super::show_box::viewport_id());
        ctx.request_repaint();
    }
}
