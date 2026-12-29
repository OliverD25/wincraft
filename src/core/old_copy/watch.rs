//! How WinCraft sees that the installed Fleet went away, and that an old
//! Fleet runs. It works for any Fleet file, because it reads only where
//! the running process has its exe and the version in that file. Nothing is
//! looked for on a timer: the host looks when Fleet starts or ends, when
//! the palette opens and at the hourly check (`core::host::old_copy`).

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::Record;
use crate::store::github::is_newer;

/// An update that fails puts the old version back within this time.
const STEP_BACK_SECS: u64 = 3 * 60;
/// An update takes the exe away for a moment.
pub const GONE_AFTER_SECS: u64 = 10;

/// What WinCraft keeps about the installed Fleet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    /// The newest version that was installed.
    pub newest: String,
    /// When that one was first seen, in unix seconds, and what was the
    /// newest until then.
    since: u64,
    before: String,
    /// The exe was in its folder at the last look.
    pub present: bool,
    /// Since when it is missing; 0 while it is not.
    #[serde(skip)]
    missing: u64,
}

/// The Fleet that runs now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub process: u32,
    pub version: String,
    /// The name of the exe's folder: "Downloads".
    pub folder: String,
    /// It is the installed copy.
    pub installed: bool,
}

/// What a look finds on the PC.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The exe is in its folder.
    pub present: bool,
    /// Its version.
    pub installed: Option<String>,
    pub running: Option<Running>,
    /// What Fleet says itself; empty from an old one.
    pub record: Record,
}

/// What puts it right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    Install,
    OpenInstalled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Old {
    pub running: Running,
    pub newest: String,
    pub fix: Fix,
}

/// What a look comes to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The installed Fleet went away; true once for each time.
    pub gone: bool,
    /// Its exe is missing for the first time: look again soon.
    pub look_again: bool,
    /// An old Fleet runs now.
    pub old: Option<Old>,
}

impl Known {
    pub fn look(&mut self, facts: &Facts, now: u64) -> Found {
        if let Some(installed) = &facts.installed {
            self.note_installed(installed, now);
        }
        let mut found = Found::default();
        if facts.present {
            self.present = true;
            self.missing = 0;
        } else if self.present {
            if facts.record.uninstalled {
                self.present = false;
            } else if self.missing == 0 {
                self.missing = now;
                found.look_again = true;
            } else if now.saturating_sub(self.missing) >= GONE_AFTER_SECS {
                self.present = false;
                self.missing = 0;
                found.gone = true;
            } else {
                found.look_again = true;
            }
        }
        found.old = self.old(facts);
        found
    }

    fn note_installed(&mut self, installed: &str, now: u64) {
        if self.newest.is_empty() || is_newer(installed, &self.newest) {
            self.before = std::mem::replace(&mut self.newest, installed.to_string());
            self.since = now;
        } else if self.before == installed && now.saturating_sub(self.since) < STEP_BACK_SECS {
            self.newest = std::mem::take(&mut self.before);
        }
    }

    fn old(&self, facts: &Facts) -> Option<Old> {
        let running = facts.running.clone()?;
        if facts.record.chosen == running.version {
            return None;
        }
        let newest = if is_newer(&facts.record.newest, &self.newest) || self.newest.is_empty() {
            &facts.record.newest
        } else {
            &self.newest
        };
        let better = facts.installed.as_deref();
        is_newer(newest, &running.version).then(|| Old {
            newest: newest.clone(),
            fix: if better.is_some_and(|installed| is_newer(installed, &running.version)) {
                Fix::OpenInstalled
            } else {
                Fix::Install
            },
            running,
        })
    }
}

/// The name of the folder an exe is in.
pub fn folder_of(exe: &Path) -> String {
    exe.parent()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(version: &str, folder: &str) -> Option<Running> {
        Some(Running {
            process: 7,
            version: version.to_string(),
            folder: folder.to_string(),
            installed: folder == "Fleet",
        })
    }

    fn here(version: &str) -> Facts {
        Facts {
            present: true,
            installed: Some(version.to_string()),
            ..Facts::default()
        }
    }

    /// The 29th of December: Defender takes 0.23.0 away while it runs, and
    /// the user starts 0.5.0 from the Downloads folder.
    #[test]
    fn a_removed_fleet_and_the_old_one_after_it_are_both_seen() {
        let mut known = Known::default();
        let mut facts = here("0.23.0");
        facts.running = running("0.23.0", "Fleet");
        assert_eq!(known.look(&facts, 1_000), Found::default());

        let gone = Facts::default();
        let first = known.look(&gone, 2_000);
        assert!(first.look_again && !first.gone);
        let mut facts = gone.clone();
        facts.running = running("0.5.0", "Downloads");
        let found = known.look(&facts, 2_005);
        assert!(found.look_again && !found.gone, "still too soon");
        let old = found.old.unwrap();
        assert_eq!((old.newest.as_str(), old.fix), ("0.23.0", Fix::Install));
        assert_eq!(old.running.folder, "Downloads");

        assert!(known.look(&facts, 2_010).gone);
        let later = known.look(&facts, 9_000);
        assert!(!later.gone && !later.look_again, "once for each removal");

        assert_eq!(known.look(&here("0.23.0"), 9_100), Found::default());
        known.look(&gone, 9_200);
        assert!(known.look(&gone, 9_210).gone, "removed a second time");
    }

    #[test]
    fn an_update_and_an_uninstall_are_no_removal() {
        let mut known = Known::default();
        known.look(&here("0.23.0"), 1_000);
        assert!(known.look(&Facts::default(), 2_000).look_again);
        assert_eq!(known.look(&here("0.24.0"), 2_001), Found::default());
        assert_eq!(known.newest, "0.24.0");

        let uninstalled = Facts {
            record: Record {
                uninstalled: true,
                ..Record::default()
            },
            ..Facts::default()
        };
        assert_eq!(known.look(&uninstalled, 3_000), Found::default());
        assert_eq!(known.look(&Facts::default(), 4_000), Found::default());
        assert_eq!(
            Known::default().look(&Facts::default(), 1),
            Found::default()
        );
    }

    #[test]
    fn a_step_back_after_a_failed_update_is_not_old() {
        let mut known = Known::default();
        known.look(&here("0.23.0"), 1_000);
        known.look(&here("0.24.0"), 2_000);
        let mut back = here("0.23.0");
        back.running = running("0.23.0", "Fleet");
        assert_eq!(known.look(&back, 2_070).old, None);
        assert_eq!(known.newest, "0.23.0");

        // Long after, somebody put the old file there.
        known.look(&here("0.24.0"), 3_000);
        let old = known.look(&back, 9_000).old.unwrap();
        assert_eq!((old.newest.as_str(), old.fix), ("0.24.0", Fix::Install));
        // Unless Fleet itself says that it is there on purpose.
        back.record.chosen = "0.23.0".to_string();
        assert_eq!(known.look(&back, 9_001).old, None);
    }

    #[test]
    fn a_copy_from_another_folder_is_old_only_when_its_version_is() {
        let mut known = Known::default();
        let mut facts = here("0.23.0");
        facts.running = running("0.23.0", "Downloads");
        assert_eq!(known.look(&facts, 1).old, None);
        facts.running = running("0.24.0", "target");
        assert_eq!(known.look(&facts, 2).old, None);
        assert_eq!(known.newest, "0.23.0", "only the installed one counts");
        facts.running = running("0.5.0", "Downloads");
        assert_eq!(known.look(&facts, 3).old.unwrap().fix, Fix::OpenInstalled);
        // WinCraft never saw it installed, and Fleet's own file tells.
        let mut own = facts.clone();
        (own.present, own.installed) = (false, None);
        own.record.newest = "0.22.0".to_string();
        assert_eq!(Known::default().look(&own, 1).old.unwrap().newest, "0.22.0");
    }

    #[test]
    fn the_folder_is_named_by_its_last_part() {
        assert_eq!(
            folder_of(Path::new(r"C:\Users\x\Downloads\fleet.exe")),
            "Downloads"
        );
        assert_eq!(folder_of(Path::new("fleet.exe")), "");
    }
}
