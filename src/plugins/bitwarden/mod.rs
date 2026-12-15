//! Bitwarden: search the vault in the palette behind `bw `, and copy a
//! password, a username, a 2FA code, notes or a card's fields, through the
//! official Bitwarden CLI.
//! The items stay in memory and go at every lock. The session key does
//! too, unless "Lock the vault" keeps it for a day or a week (see `keep`).

mod card;
mod jobs;
mod keep;
mod notes_card;
mod parse;
mod password_box;
mod provider;
mod rows;
mod runner;
mod search_words;
mod secret;
mod show_box;
mod vault;
mod work;

use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_NOREPEAT, MOD_WIN};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    KillTimer, SetTimer, WM_TIMER, WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK,
};

use crate::core::host;
use crate::core::traits::{
    FieldKind, HostContext, Hotkey, HotkeyAction, PaletteCommand, PluginMetadata, PluginWindow,
    Risk, SettingField, WinCraftPlugin,
};
use crate::search::SearchProvider;
use jobs::Job;
use keep::LockAfter;
use vault::{Handle, Phase, Vault, DEFAULT_CLEAR_SECONDS};
use work::lock;

pub const ID: &str = "bitwarden";
const ACTION_SEARCH: u32 = 1;
const COMMAND_LOCK: u32 = 1;
const COMMAND_SYNC: u32 = 2;
/// Win+Alt+V was the first choice, but PowerToys Advanced Paste holds it
/// with a keyboard hook, which the verdict cannot see (2026-12-15). Checked
/// with `wincraft --hotkey-verdict=Win+Alt+Q`: "Free · no app or Windows
/// shortcut uses it".
const VK_Q: u32 = b'Q' as u32;
const LOCKED_LINE: &str = "WinCraft locked your Bitwarden vault.";
const MIN_CLEAR: f64 = 5.0;
const MAX_CLEAR: f64 = 600.0;
/// Checks whether the vault's time ran out; "BW" and a number, like
/// `jobs::POST_ID`, so it does not clash with other plugins' timers.
const EXPIRY_TIMER: usize = 0x4257_0002;
/// The longest wait between two checks, so a clock change or a sleep
/// cannot keep the vault open much longer than its time.
const MAX_WAIT_SECS: u64 = 60 * 60;

/// What makes WinCraft lock the vault besides its own command, quitting
/// and switching the plugin off: a Windows lock, only under "When Windows
/// locks".
pub fn locks_on(msg: u32, wparam: WPARAM, mode: LockAfter) -> bool {
    mode == LockAfter::WindowsLocks
        && msg == WM_WTSSESSION_CHANGE
        && wparam == WTS_SESSION_LOCK as WPARAM
}

/// The "Clear the clipboard after (seconds)" setting, kept in its range.
pub fn clear_seconds(settings: &serde_json::Value) -> u64 {
    settings["clear_seconds"]
        .as_f64()
        .unwrap_or(DEFAULT_CLEAR_SECONDS as f64)
        .clamp(MIN_CLEAR, MAX_CLEAR) as u64
}

pub struct Bitwarden {
    handle: Handle,
    hwnd: HWND,
}

impl Bitwarden {
    pub fn new() -> Self {
        Self {
            handle: Vault::new_handle(),
            hwnd: std::ptr::null_mut(),
        }
    }

    fn apply(&mut self, settings: &serde_json::Value) {
        let mut vault = lock(&self.handle);
        let path = settings["bw_path"].as_str().unwrap_or_default().to_string();
        if path != vault.bw_path && !vault.unlocked() {
            vault.phase = Phase::Unknown;
        }
        vault.bw_path = path;
        vault.clear_seconds = clear_seconds(settings);
        let mode = LockAfter::from_settings(settings);
        if mode != vault.lock_after {
            vault.lock_after = mode;
            if mode.limit().is_none() {
                keep::drop_file(&vault);
            } else {
                keep::store(&vault, &keep::Dpapi);
            }
        }
    }

    fn lock_vault(&mut self, why: &str) {
        jobs::lock_now(&self.handle, why);
        host::plugin_changed();
    }

    /// Locks the vault if its time ran out, else sets the timer for the
    /// next check, or stops it when nothing can run out.
    fn watch(&mut self) {
        let now = keep::now();
        if jobs::lock_if_due(&self.handle, now) {
            host::plugin_changed();
        }
        let left = lock(&self.handle).left(now);
        if self.hwnd.is_null() {
            return;
        }
        match left {
            Some(secs) => {
                let wait = secs.clamp(1, MAX_WAIT_SECS) * 1000;
                unsafe { SetTimer(self.hwnd, EXPIRY_TIMER, wait as u32, None) };
            }
            None => unsafe {
                KillTimer(self.hwnd, EXPIRY_TIMER);
            },
        }
    }

    /// The plugin stops. Quitting under a day or a week keeps the session
    /// file and skips `bw lock`, which would make the saved key useless;
    /// switching the plugin off locks as before.
    fn stop(&mut self, quitting: bool) {
        if !self.hwnd.is_null() {
            unsafe { KillTimer(self.hwnd, EXPIRY_TIMER) };
        }
        let keeps = lock(&self.handle).lock_after.limit().is_some();
        if keeps && quitting {
            lock(&self.handle).forget();
            log::info!("bitwarden: session kept for the next start");
        } else {
            self.lock_vault("the plugin stopped");
        }
    }
}

impl Default for Bitwarden {
    fn default() -> Self {
        Self::new()
    }
}

impl WinCraftPlugin for Bitwarden {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            id: ID,
            name: "Bitwarden",
            description: "Search your Bitwarden vault in the palette and copy a password, username, 2FA code, notes or card, through the official Bitwarden CLI.",
            author: "community",
            version: "1.0.0",
            readme: include_str!("README.md"),
            category: "Security",
            icon: None,
            thumbnail: None,
        }
    }

    fn default_settings(&self) -> serde_json::Value {
        serde_json::json!({
            "bw_path": "",
            "clear_seconds": DEFAULT_CLEAR_SECONDS,
            keep::KEY: keep::DAY,
        })
    }

    fn settings_fields(&self) -> Vec<SettingField> {
        vec![
            SettingField {
                key: "bw_path",
                label: "Path to bw.exe",
                help: "Empty: WinCraft looks in PATH and where npm, winget, Scoop and Chocolatey put the Bitwarden CLI.",
                kind: FieldKind::Path,
            },
            SettingField {
                key: "clear_seconds",
                label: "Clear the clipboard after (seconds)",
                help: "Anything WinCraft copies from the vault, except a username, is cleared after this time, if it is still on the clipboard.",
                kind: FieldKind::Number {
                    min: MIN_CLEAR,
                    max: MAX_CLEAR,
                },
            },
            SettingField {
                key: keep::KEY,
                label: keep::LABEL,
                help: keep::HELP,
                kind: FieldKind::Choice(keep::CHOICES),
            },
        ]
    }

    fn init(&mut self, ctx: &HostContext) -> Result<(), String> {
        self.hwnd = ctx.hwnd;
        lock(&self.handle).keep_file = keep::home();
        self.apply(ctx.settings);
        let restored = {
            let mut vault = lock(&self.handle);
            let restored = keep::restore(&mut vault, &keep::Dpapi, keep::now());
            if restored {
                // Not trusted until `bw status` says this key unlocks it.
                vault.phase = Phase::Checking;
            }
            restored
        };
        if restored {
            jobs::start(self.handle.clone(), Job::Check);
        }
        self.watch();
        Ok(())
    }

    fn on_settings_changed(&mut self, settings: &serde_json::Value) -> bool {
        self.apply(settings);
        self.watch();
        true
    }

    fn hotkey_actions(&self) -> Vec<HotkeyAction> {
        vec![HotkeyAction {
            id: ACTION_SEARCH,
            name: "search",
            label: "Bitwarden: Search",
            default: Hotkey {
                modifiers: MOD_NOREPEAT | MOD_WIN | MOD_ALT,
                vk: VK_Q,
            },
        }]
    }

    fn on_hotkey(&mut self, action_id: u32) {
        if action_id == ACTION_SEARCH {
            host::open_palette_with(&format!("{} ", provider::SCOPE));
        }
    }

    fn palette_commands(&self) -> Vec<PaletteCommand> {
        let command = |id, name, risk, label, words| PaletteCommand {
            id,
            name,
            risk,
            label,
            hint: "",
            words,
            confirm: "",
            list: false,
            toggle: None,
        };
        vec![
            command(
                COMMAND_LOCK,
                "lock",
                Risk::Medium,
                "Bitwarden: Lock",
                "vault password",
            ),
            command(
                COMMAND_SYNC,
                "sync-vault",
                Risk::Low,
                "Bitwarden: Sync vault",
                "password refresh",
            ),
        ]
    }

    fn on_palette_command(&mut self, id: u32) {
        match id {
            COMMAND_LOCK => {
                let had = lock(&self.handle).unlocked();
                self.lock_vault("the Lock command");
                let line = if had {
                    LOCKED_LINE
                } else {
                    "Bitwarden is already locked in WinCraft."
                };
                host::notify(jobs::NOTICE_TITLE, line);
            }
            COMMAND_SYNC => {
                if lock(&self.handle).unlocked() {
                    jobs::start(self.handle.clone(), Job::Sync);
                } else {
                    host::notify(jobs::NOTICE_TITLE, work::UNLOCK_FIRST);
                }
            }
            _ => {}
        }
    }

    fn status(&self) -> Option<String> {
        let vault = lock(&self.handle);
        Some(match &vault.phase {
            Phase::Ready => format!("Unlocked in WinCraft \u{b7} {} items", vault.items.len()),
            Phase::Loading => "Unlocked in WinCraft \u{b7} reading the vault".to_string(),
            Phase::NotInstalled => "The Bitwarden CLI is not installed".to_string(),
            Phase::SignedOut => "Not signed in: run bw login in a terminal".to_string(),
            _ => "Locked \u{b7} type bw and a space in the palette".to_string(),
        })
    }

    fn search_providers(&self) -> Vec<Box<dyn SearchProvider>> {
        vec![Box::new(provider::VaultSearch::new(self.handle.clone()))]
    }

    fn windows(&self) -> Vec<Box<dyn PluginWindow>> {
        vec![
            Box::new(password_box::UnlockBox::new(self.handle.clone())),
            Box::new(show_box::ShowBox::new(self.handle.clone())),
        ]
    }

    fn on_windows_message(&mut self, msg: u32, wparam: WPARAM, _lparam: LPARAM) {
        if msg == WM_TIMER && wparam == EXPIRY_TIMER {
            self.watch();
            return;
        }
        if locks_on(msg, wparam, lock(&self.handle).lock_after) {
            self.lock_vault("Windows locked");
            return;
        }
        if msg == host::PLUGIN_POST && wparam == jobs::POST_ID {
            jobs::deliver(&self.handle, self.hwnd);
            let reopen = std::mem::take(&mut lock(&self.handle).open_palette);
            if reopen && lock(&self.handle).unlocked() {
                host::open_palette_with(&format!("{} ", provider::SCOPE));
            }
            self.watch();
            host::plugin_changed();
        }
    }

    fn teardown(&mut self) {
        self.stop(host::quitting());
    }
}

#[cfg(test)]
mod tests;
