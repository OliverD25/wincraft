//! "Update all" in WinCraft: Fleet first, WinCraft last, one notice at the
//! end. This is the plan of it: what comes next, when Fleet is done and
//! what the notice says. The host does the steps (`core::host::update_all`).
//!
//! WinCraft restarts for its own update, so the run would be forgotten. It
//! writes a job file first, and the WinCraft that runs afterwards, the new
//! one or the old one after a rollback, reads it and says the notice.
//!
//! Fleet's update is Fleet's own (`fleet.exe --update`): it swaps its exe,
//! restarts, and puts the old version back when the new one does not say
//! within a minute that it is healthy. From here only its exe and its
//! process are seen, so the run goes on when the new version runs, and the
//! notice waits until Fleet can no longer go back.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::core::config;
use crate::store::github::is_newer;

/// Fleet's file is downloaded already, so a Fleet that did nothing for this
/// long will not. In seconds, as every time here.
pub const INSTALLS_WITHIN: u64 = 90;
/// Fleet says that it is healthy 30 seconds after its start; one that ran a
/// little longer stays.
pub const SETTLES_AFTER: u64 = 35;
/// The notice does not wait longer than this for Fleet: its old version
/// gives the new one 60 seconds.
pub const ENDS_WITHIN: u64 = 120;
/// A job file older than this is of a run that nobody waits for any more.
const JOB_LASTS: u64 = 15 * 60;

/// Fleet, as one look finds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// Of the installed exe; None while there is none, as for a moment in a
    /// swap.
    pub version: Option<String>,
    /// The process that has its host window; 0 while Fleet does not run.
    pub process: u32,
    /// The old exe of an update is still there: it can still go back.
    pub old_exe: bool,
}

/// What GitHub said about one app.
#[derive(Clone, Debug, PartialEq)]
pub enum Newest {
    Newer(String),
    UpToDate,
    Failed(String),
}

/// How the run ended for one app, with the version that runs now.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    UpToDate(String),
    Updated(String),
    /// The user stopped the download.
    Cancelled,
    /// Why, as the rest of a sentence, with its full stop.
    Failed(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FleetState {
    #[default]
    UpToDate,
    /// The new version was put in place.
    InPlace,
    Failed,
}

/// What the WinCraft after the restart has to know. Every field has a
/// default, so another version of WinCraft can read the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Job {
    /// When the file was written, in unix seconds.
    pub started: u64,
    pub fleet: FleetPart,
    pub wincraft: OwnPart,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FleetPart {
    pub from: String,
    /// The version that was put in place, which can be newer than the one
    /// that was planned.
    pub to: String,
    /// It ran before "Update all".
    pub ran: bool,
    /// It was asked to update itself, and started for that when it did not
    /// run.
    pub asked: bool,
    pub state: FleetState,
    pub reason: String,
    /// When its new version was first seen running; 0 for not yet.
    pub up: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OwnPart {
    pub from: String,
    pub to: String,
}

impl Job {
    /// None for no file and for one that cannot be read.
    pub fn load(path: &Path) -> Option<Job> {
        let text = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(config::strip_bom(&text))
            .inspect_err(|err| log::warn!("update all: {} is broken: {err}", path.display()))
            .ok()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|err| err.to_string())?;
        config::write_atomic(path, &text)
    }

    /// A clock that went back a lot counts as old too.
    fn is_old(&self, now: u64) -> bool {
        now.abs_diff(self.started) > JOB_LASTS
    }

    /// Fleet was started for its update alone, so it closes again.
    pub fn closes_fleet(&self) -> bool {
        self.fleet.asked && !self.fleet.ran
    }
}

/// What the host does next.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Nothing,
    /// Download Fleet's new version into its folder.
    Stage,
    /// Start `fleet.exe --update`.
    AskFleet,
    /// Write the job file, then update WinCraft.
    UpdateOwn,
    /// WinCraft does not restart: only Fleet may still have to settle.
    End(End),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Looking,
    Staging,
    /// Fleet was asked at this time.
    Installing(u64),
    Own,
}

/// "Update all" from Enter to WinCraft's own update.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub job: Job,
    step: Step,
    /// WinCraft's end when it has nothing to install.
    own: Option<End>,
    /// Fleet's process while its old version was in place.
    old_process: u32,
    /// The new version was seen in place, and which.
    swapped: Option<String>,
}

impl Run {
    pub fn new(now: u64, version: &str, fleet: &Seen) -> Run {
        Run {
            job: Job {
                started: now,
                fleet: FleetPart {
                    from: fleet.version.clone().unwrap_or_default(),
                    ran: fleet.process != 0,
                    ..FleetPart::default()
                },
                wincraft: OwnPart {
                    from: version.to_string(),
                    to: String::new(),
                },
            },
            step: Step::Looking,
            own: None,
            old_process: fleet.process,
            swapped: None,
        }
    }

    /// WinCraft's own update is under way.
    pub fn own_turn(&self) -> bool {
        self.step == Step::Own
    }

    pub fn looks_at_fleet(&self) -> bool {
        matches!(self.step, Step::Installing(_))
    }

    /// GitHub answered for both. `cannot` is why this Fleet cannot be asked
    /// to update itself.
    pub fn looked(&mut self, own: Newest, fleet: Newest, cannot: Option<String>) -> Act {
        self.own = match own {
            Newest::Newer(version) => {
                self.job.wincraft.to = version;
                None
            }
            Newest::UpToDate => Some(End::UpToDate(self.job.wincraft.from.clone())),
            Newest::Failed(reason) => Some(End::Failed(reason)),
        };
        match (fleet, cannot) {
            (Newest::Newer(_), Some(reason)) | (Newest::Failed(reason), _) => {
                self.fleet_failed(reason)
            }
            (Newest::Newer(version), None) => {
                self.job.fleet.to = version;
                self.step = Step::Staging;
                Act::Stage
            }
            (Newest::UpToDate, _) => self.go_on(),
        }
    }

    /// Fleet's new version is in its folder, or could not be downloaded.
    pub fn staged(&mut self, result: Result<(), String>) -> Act {
        match result {
            Ok(()) => Act::AskFleet,
            Err(reason) => self.fleet_failed(reason),
        }
    }

    /// `fleet.exe --update` was started, or could not be.
    pub fn asked(&mut self, result: Result<(), String>, fleet: &Seen, now: u64) -> Act {
        if let Err(reason) = result {
            return self.fleet_failed(reason);
        }
        self.job.fleet.asked = true;
        self.old_process = fleet.process;
        self.step = Step::Installing(now);
        Act::Nothing
    }

    /// One look at Fleet while it installs.
    pub fn tick(&mut self, fleet: &Seen, now: u64) -> Act {
        let Step::Installing(asked) = self.step else {
            return Act::Nothing;
        };
        let late = now.saturating_sub(asked) >= INSTALLS_WITHIN;
        match &fleet.version {
            Some(version) if is_newer(version, &self.job.fleet.from) => {
                self.job.fleet.to = version.clone();
                self.swapped = Some(version.clone());
                // The old process runs on for a moment after the swap.
                let up = fleet.process != 0 && fleet.process != self.old_process;
                if up {
                    self.job.fleet.up = now;
                }
                if up || late {
                    self.job.fleet.state = FleetState::InPlace;
                    return self.go_on();
                }
            }
            Some(_) if self.swapped.is_some() => {
                let reason = went_back(&self.job.fleet.to, &self.job.fleet.from);
                return self.fleet_failed(reason);
            }
            _ if late => {
                let reason = format!("it did not install {} in time.", self.job.fleet.to);
                return self.fleet_failed(reason);
            }
            Some(_) if fleet.process != 0 => self.old_process = fleet.process,
            _ => {}
        }
        Act::Nothing
    }

    fn fleet_failed(&mut self, reason: String) -> Act {
        log::warn!("update all: Fleet was not updated: {reason}");
        self.job.fleet.state = FleetState::Failed;
        self.job.fleet.reason = reason;
        self.go_on()
    }

    /// Fleet's part is over: WinCraft's turn, if there is something to do.
    fn go_on(&mut self) -> Act {
        self.step = Step::Own;
        self.own.clone().map_or(Act::UpdateOwn, Act::End)
    }
}

/// The version that is back after a new one did not start.
fn went_back(to: &str, from: &str) -> String {
    format!("{to} did not start properly, so {from} is back.")
}

/// How this WinCraft was started.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Started<'a> {
    /// `--updated-from`: it is the new version.
    Updated,
    /// `--update-failed <tag>`: it is the old one, back after that one.
    WentBack(&'a str),
    Plain,
}

/// The run after WinCraft's own part: it waits until Fleet stays as it is,
/// then the notice is said.
#[derive(Clone, Debug, PartialEq)]
pub struct Ending {
    pub job: Job,
    pub own: End,
    since: u64,
}

impl Ending {
    pub fn new(job: Job, own: End, now: u64) -> Ending {
        Ending {
            job,
            own,
            since: now,
        }
    }

    /// What this start of WinCraft, `version`, has to end; None when no run
    /// restarted it a moment ago.
    pub fn after_a_start(
        job: Option<Job>,
        started: Started,
        version: &str,
        now: u64,
    ) -> Option<Ending> {
        let job = job.filter(|job| !job.is_old(now))?;
        let own = match started {
            Started::Updated => End::Updated(version.to_string()),
            Started::WentBack(to) => {
                End::Failed(went_back(to.trim_start_matches(['v', 'V']), version))
            }
            Started::Plain => return None,
        };
        Some(Ending::new(job, own, now))
    }

    /// Fleet's end, once it is known for good.
    pub fn fleet(&mut self, seen: &Seen, now: u64) -> Option<End> {
        let part = &mut self.job.fleet;
        match part.state {
            FleetState::UpToDate => return Some(End::UpToDate(part.from.clone())),
            FleetState::Failed => return Some(End::Failed(part.reason.clone())),
            FleetState::InPlace => {}
        }
        let late = now.saturating_sub(self.since) >= ENDS_WITHIN;
        match &seen.version {
            Some(version) if is_newer(version, &part.from) => {
                if part.up == 0 && seen.process != 0 {
                    part.up = now;
                }
                let steady = seen.process != 0 && now.saturating_sub(part.up) >= SETTLES_AFTER;
                (!seen.old_exe || steady || late).then(|| End::Updated(version.clone()))
            }
            Some(_) => Some(End::Failed(went_back(&part.to, &part.from))),
            None => late.then(|| End::Failed("its program file is gone.".to_string())),
        }
    }
}

/// The one notice at the end.
pub fn end_words(wincraft: &End, fleet: &End) -> String {
    let failed = |name: &str, reason: &str| format!("{name} could not be updated: {reason}");
    let one = |name: &str, end: &End| match end {
        End::UpToDate(_) => format!("{name} is up to date."),
        End::Updated(version) => format!("{name} is updated to {version}."),
        End::Cancelled => format!("The update of {name} was cancelled."),
        End::Failed(reason) => failed(name, reason),
    };
    const APPS: [&str; 2] = ["WinCraft", "Fleet"];
    match (wincraft, fleet) {
        (End::Updated(own), End::Updated(other)) => {
            format!("Updated: {} {own}, {} {other}", APPS[0], APPS[1])
        }
        (End::Updated(version), rest @ End::UpToDate(_)) => {
            format!("Updated: {} {version}. {}", APPS[0], one(APPS[1], rest))
        }
        (rest @ End::UpToDate(_), End::Updated(version)) => {
            format!("Updated: {} {version}. {}", APPS[1], one(APPS[0], rest))
        }
        (End::UpToDate(own), End::UpToDate(other)) => {
            format!("WinCraft and Fleet are up to date ({own} and {other})")
        }
        (End::Failed(own), End::Failed(other)) if own == other => failed("WinCraft and Fleet", own),
        // The good news comes first.
        (End::Failed(_) | End::Cancelled, _) => {
            format!("{} {}", one(APPS[1], fleet), one(APPS[0], wincraft))
        }
        _ => format!("{} {}", one(APPS[0], wincraft), one(APPS[1], fleet)),
    }
}

/// A reason of the update panel, as the rest of a sentence: "The download
/// stopped." is "the download stopped."
pub fn in_sentence(reason: &str) -> String {
    for word in ["The ", "This "] {
        if let Some(rest) = reason.strip_prefix(word) {
            return format!("{}{rest}", word.to_lowercase());
        }
    }
    reason.to_string()
}

#[cfg(test)]
mod tests;
