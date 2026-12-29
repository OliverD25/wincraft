//! Whether this copy of the app is older than the newest one that ran with
//! the same data folder. On 2026-12-29 Defender removed the installed Fleet,
//! an old fleet.exe from the Downloads folder was started in its place, and
//! nothing on screen told the two apart. Now an old copy says so in a red
//! strip at the top of its windows (`ui::old_strip`).
//!
//! It only warns: the old copy works as before (Principle 1). An older
//! version the user installed, or one a failed update put back, is the
//! right one and says nothing.
//!
//! `watch` holds the rules by which WinCraft sees an old Fleet, also one
//! that knows nothing of this; `renew` puts the newest one in place.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::core::app::app;
use crate::core::{config, install, instance, version_info};
use crate::store::github::is_newer;

pub mod renew;
pub mod watch;

/// What the app keeps in its data folder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    /// The newest version that ran with this folder: "0.25.0".
    pub newest: String,
    /// An older version that is there on purpose.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub chosen: String,
    /// The user ran `--uninstall`, and the app did not start since.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub uninstalled: bool,
    /// The files of the newest version were copied before an older one
    /// wrote its own.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub copied: bool,
}

/// How this start came to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Plain,
    /// An update started this version, and it may still be put back.
    OnTrial,
    /// The new version did not work, and this one was put back.
    PutBack,
}

impl Record {
    /// `version` starts. The newest version it is older than, unless it is
    /// there on purpose.
    fn start(&mut self, version: &str, start: Start) -> Option<String> {
        if !is_newer(&self.newest, version) {
            if start != Start::OnTrial {
                self.ran(version);
            }
            return None;
        }
        self.uninstalled = false;
        if start == Start::PutBack {
            self.chosen = version.to_string();
        }
        (self.chosen != version).then(|| self.newest.clone())
    }

    /// `version`, which nothing here is newer than, works.
    fn ran(&mut self, version: &str) {
        if is_newer(&self.newest, version) {
            return;
        }
        *self = Self {
            newest: version.to_string(),
            ..Self::default()
        };
    }

    /// The user installed `version` by its own `--install`.
    fn installed(&mut self, version: &str) {
        self.uninstalled = false;
        if is_newer(&self.newest, version) {
            self.chosen = version.to_string();
        }
    }
}

fn path_in(data: &Path) -> PathBuf {
    data.join(format!("{}.json", instance::name("newest_version")))
}

/// What `data`, the folder of any app of ours, says.
pub fn read(data: &Path) -> Record {
    std::fs::read_to_string(path_in(data))
        .ok()
        .and_then(|text| serde_json::from_str(config::strip_bom(&text)).ok())
        .unwrap_or_default()
}

fn change(data: &Path, change: impl FnOnce(&mut Record)) {
    let before = read(data);
    let mut record = before.clone();
    change(&mut record);
    if record == before {
        return;
    }
    let text = serde_json::to_string(&record).unwrap_or_default();
    if let Err(err) = config::write_atomic(&path_in(data), &text) {
        log::warn!("old copy: could not note the version: {err}");
    }
}

/// This copy, when it is an old one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mine {
    pub version: String,
    pub newest: String,
    /// The installed copy is newer than this one.
    pub installed_is_newer: bool,
}

impl Mine {
    pub fn title(&self) -> String {
        format!("This is an old {}: {}.", app().name, self.version)
    }

    pub fn used(&self) -> String {
        format!("You used {} before.", self.newest)
    }

    pub fn line(&self) -> String {
        format!("{} {}", self.title(), self.used())
    }

    /// For a narrow window.
    pub fn short(&self) -> String {
        format!("Old {} {}", app().name, self.version)
    }

    pub fn button(&self) -> &'static str {
        if self.installed_is_newer {
            OPEN_INSTALLED
        } else {
            INSTALL_NEWEST
        }
    }
}

pub const INSTALL_NEWEST: &str = "Install the newest";
pub const OPEN_INSTALLED: &str = "Open the installed one";

static MINE: OnceLock<Option<Mine>> = OnceLock::new();

/// None while this copy is as new as any that ran here.
pub fn mine() -> Option<Mine> {
    #[cfg(test)]
    return tests::PRETENDED.with_borrow(Clone::clone);
    #[cfg(not(test))]
    MINE.get().cloned().flatten()
}

/// Once at the start, before anything reads or writes a file of the user's.
pub fn at_start(start: Start) {
    let exe = install::exe();
    let installed = exe
        .is_file()
        .then(|| version_info::string(&exe.to_string_lossy(), "FileVersion"))
        .flatten();
    let found = start_in(
        &config::data_dir(),
        app().version,
        installed.as_deref(),
        start,
    );
    if let Some(mine) = &found {
        log::warn!("old copy: {}", mine.line());
    }
    let _ = MINE.set(found);
}

fn start_in(data: &Path, version: &str, installed: Option<&str>, start: Start) -> Option<Mine> {
    let mut newest = None;
    let mut copied = false;
    change(data, |record| {
        newest = record.start(version, start);
        if is_newer(&record.newest, version) && !record.copied {
            copied = copy_files(data);
            record.copied = copied;
        }
    });
    if copied {
        log::info!("old copy: the files of the newer version are kept in {KEPT}");
    }
    newest.map(|newest| Mine {
        version: version.to_string(),
        newest,
        installed_is_newer: installed.is_some_and(|installed| is_newer(installed, version)),
    })
}

/// The version an update started works, so it counts from now on.
pub fn healthy() {
    if !cfg!(test) {
        change(&config::data_dir(), |record| record.ran(app().version));
    }
}

/// `--install` or `--uninstall` of this copy runs.
pub fn installed() {
    change(&config::data_dir(), |record| {
        record.installed(app().version)
    });
}

pub fn uninstalled() {
    change(&config::data_dir(), |record| record.uninstalled = true);
}

/// The folder with the files of the newer version.
const KEPT: &str = "before-old-version";
/// Settings are far smaller. A bigger file is not one of them.
const BIGGEST: u64 = 8 * 1024 * 1024;

/// Copies config.json and `plugins\*.json` aside. An older version writes
/// back only the fields it knows, so what the newer one added would be lost.
/// The copy of an earlier time goes once the new one is whole.
fn copy_files(data: &Path) -> bool {
    let (kept, fresh) = (data.join(KEPT), data.join(format!("{KEPT}.new")));
    let _ = std::fs::remove_dir_all(&fresh);
    let result = copy_into(data, &fresh).and_then(|()| {
        if kept.exists() {
            std::fs::remove_dir_all(&kept)?;
        }
        std::fs::rename(&fresh, &kept)
    });
    if let Err(err) = &result {
        log::warn!("old copy: the files of the newer version were not copied: {err}");
    }
    result.is_ok()
}

fn copy_into(data: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to.join("plugins"))?;
    let config = data.join("config.json");
    if config.is_file() {
        std::fs::copy(&config, to.join("config.json"))?;
    }
    let Ok(entries) = std::fs::read_dir(data.join("plugins")) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let json = path.extension().is_some_and(|end| end == "json");
        if !json || !path.is_file() {
            continue;
        }
        if entry.metadata()?.len() > BIGGEST {
            log::info!("old copy: {} is too big to copy", path.display());
            continue;
        }
        std::fs::copy(&path, to.join("plugins").join(entry.file_name()))?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
