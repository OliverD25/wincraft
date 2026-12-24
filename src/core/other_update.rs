//! "Update Fleet" in WinCraft's palette: what WinCraft knows of the
//! installed Fleet, and how it asks Fleet to update itself. WinCraft reads
//! what Fleet's own check found; it asks GitHub for Fleet's newest version
//! only for "Update all" and for the notice about both apps. The update
//! itself is Fleet's (`fleet.exe --update`).

use std::path::Path;

use serde_json::Value;

use crate::core::app::{app, App};
use crate::core::{config, install, instance, other_app, update, update_stage, version_info};
use crate::store::github;

/// The first version of an app that knows `--update`.
const KNOWS_THE_FLAG: &str = "0.6.0";

/// The other app as it is on this PC.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OtherUpdate {
    /// "Fleet".
    pub name: &'static str,
    /// The version of the installed exe, "0.5.0".
    pub installed: String,
    /// What its own check found, when that is newer.
    pub newer: Option<Newer>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Newer {
    /// "v0.6.0".
    pub tag: String,
    pub page: String,
    /// Downloaded and checked ahead already.
    pub downloaded: bool,
    /// Unix seconds of the check that found it; 0 for unknown.
    pub found: u64,
}

/// The app that is one plugin alone, for the app that has it among others.
pub(crate) fn other() -> Option<&'static App> {
    if app().only_plugin().is_some() {
        return None;
    }
    other_app::others().find(|other| other.only_plugin().is_some())
}

/// None when it is not installed. In a unit test nothing is, or it would
/// read the user's own. `known` are release tags this app heard of, with
/// when, for a Fleet whose own check did not find them yet.
pub fn read(known: &[(String, u64)]) -> Option<OtherUpdate> {
    if cfg!(test) {
        return None;
    }
    let other = other()?;
    let (exe, data) = (install::exe_of(other), other_app::data_dir(other));
    read_in(other, &exe, &data, known)
}

fn read_in(other: &App, exe: &Path, data: &Path, known: &[(String, u64)]) -> Option<OtherUpdate> {
    if !exe.is_file() {
        return None;
    }
    let installed = version_info::string(&exe.to_string_lossy(), "FileVersion")?;
    let config = std::fs::read_to_string(data.join("config.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(config::strip_bom(&text)).ok());
    let updates = config.as_ref().and_then(|config| config.get("updates"));
    let found = updates.and_then(own_check);
    let staged = exe
        .parent()
        .and_then(|dir| update_stage::staged_tag_of(dir, other));
    Some(OtherUpdate {
        name: other.name,
        newer: newer(
            other,
            &installed,
            found.into_iter().chain(known.iter().cloned()),
            staged.as_deref(),
        ),
        installed,
    })
}

/// The tag the other app's own check found last, and when.
fn own_check(updates: &Value) -> Option<(String, u64)> {
    let tag = updates.get("latest")?.as_str()?.to_string();
    let at = updates.get("last_check").and_then(Value::as_u64);
    Some((tag, at.unwrap_or(0)))
}

/// The highest version of `found`, when it is newer than the installed one.
fn newer(
    other: &App,
    installed: &str,
    found: impl Iterator<Item = (String, u64)>,
    staged: Option<&str>,
) -> Option<Newer> {
    let (tag, at) = found
        .filter(|(tag, _)| github::is_newer(tag, installed))
        .reduce(|best, one| {
            if github::is_newer(&one.0, &best.0) {
                one
            } else {
                best
            }
        })?;
    Some(Newer {
        page: other.repo_page(&format!("releases/tag/{tag}")),
        downloaded: staged == Some(&tag),
        found: at,
        tag,
    })
}

/// How the installed version is asked.
#[derive(Debug, PartialEq)]
enum Ask {
    Start(Vec<String>),
    /// Too old for the flag, and it does not run to be told another way.
    StartItFirst,
}

fn ask(other: &App, installed: &str, runs: bool) -> Ask {
    if !github::is_newer(KNOWS_THE_FLAG, installed) {
        Ask::Start(vec![update::UPDATE.to_string()])
    } else if runs {
        Ask::Start(
            ["cmd", "run", &other.key("update")]
                .map(String::from)
                .to_vec(),
        )
    } else {
        Ask::StartItFirst
    }
}

/// Why "Update all" cannot ask a Fleet of this version, as the rest of a
/// sentence; None when it can.
pub fn runs_first(installed: &str, runs: bool) -> Option<String> {
    (ask(other()?, installed, runs) == Ask::StartItFirst).then(|| {
        format!(
            "version {installed} can be updated only while it runs. Start Fleet, then try again."
        )
    })
}

/// Asks the installed app to check now and to update itself; it shows its
/// own progress. It is started for that when it does not run. The error is
/// for the user to read.
pub fn start() -> Result<(), String> {
    let (Some(other), Some(known)) = (other(), read(&[])) else {
        return Err("Fleet is not installed on this PC".to_string());
    };
    // Only the fake release page of an update test may answer a test copy.
    if instance::is_test() && std::env::var_os(other.env("RELEASES_URL")).is_none() {
        log::info!("test instance: asking {} to update skipped", other.name);
        return Ok(());
    }
    match ask(other, &known.installed, other_app::runs(other)) {
        Ask::Start(args) => {
            log::info!("asks {} {} to update itself", other.name, known.installed);
            install::start_detached(&install::exe_of(other), &args)
                .map(drop)
                .map_err(|err| format!("{} could not be started: {err}", other.name))
        }
        Ask::StartItFirst => Err(format!(
            "{name} {} can be updated from here only while it runs. Start {name}, then try again.",
            known.installed,
            name = other.name
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::tests::as_app;
    use crate::FLEET;
    use serde_json::json;

    #[test]
    fn only_wincraft_updates_the_other_app() {
        assert_eq!(other().map(|app| app.id), Some("fleet"));
        as_app(&FLEET, || assert!(other().is_none()));
    }

    #[test]
    fn a_newer_version_is_what_the_other_apps_own_check_found() {
        let own = || own_check(&json!({ "latest": "v0.6.1", "last_check": 7 })).into_iter();
        let found = newer(&FLEET, "0.6.0", own(), None).unwrap();
        assert_eq!((found.tag.as_str(), found.found), ("v0.6.1", 7));
        assert_eq!(
            found.page,
            "https://github.com/OliverD25/fleet/releases/tag/v0.6.1"
        );
        assert!(!found.downloaded);
        assert!(
            newer(&FLEET, "0.6.0", own(), Some("v0.6.1"))
                .unwrap()
                .downloaded
        );
        assert_eq!(newer(&FLEET, "0.6.1", own(), None), None, "up to date");
        assert_eq!(own_check(&json!({})), None);

        // What this app heard counts too, and the highest version wins.
        for (heard, wanted) in [("v0.7.0", "v0.7.0"), ("v0.5.0", "v0.6.1"), ("", "v0.6.1")] {
            let heard = std::iter::once((heard.to_string(), 9));
            let found = newer(&FLEET, "0.6.0", own().chain(heard), None).unwrap();
            assert_eq!(found.tag, wanted);
        }
    }

    #[test]
    fn without_an_installed_exe_there_is_nothing_to_update() {
        let nowhere = std::env::temp_dir().join("wincraft-no-such-folder");
        assert_eq!(
            read_in(&FLEET, &nowhere.join("fleet.exe"), &nowhere, &[]),
            None
        );
    }

    #[test]
    fn an_app_from_before_the_flag_is_told_only_while_it_runs() {
        let flag = Ask::Start(vec!["--update".to_string()]);
        assert_eq!(ask(&FLEET, "0.6.0", true), flag);
        assert_eq!(ask(&FLEET, "0.7.3", false), flag);
        let command = ["cmd", "run", "fleet.update"].map(String::from).to_vec();
        assert_eq!(ask(&FLEET, "0.5.0", true), Ask::Start(command));
        assert_eq!(ask(&FLEET, "0.5.0", false), Ask::StartItFirst);
        assert_eq!(runs_first("0.5.0", true), None);
        assert_eq!(runs_first("0.17.0", false), None);
        assert_eq!(
            runs_first("0.5.0", false).as_deref(),
            Some("version 0.5.0 can be updated only while it runs. Start Fleet, then try again.")
        );
    }
}
