//! "Update Fleet" in WinCraft's palette: what WinCraft knows of the
//! installed Fleet, and how it asks Fleet to update itself. WinCraft reads
//! what Fleet's own check found and never asks GitHub for it; the update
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
fn other() -> Option<&'static App> {
    if app().only_plugin().is_some() {
        return None;
    }
    other_app::others().find(|other| other.only_plugin().is_some())
}

/// None when it is not installed. In a unit test nothing is, or it would
/// read the user's own.
pub fn read() -> Option<OtherUpdate> {
    if cfg!(test) {
        return None;
    }
    let other = other()?;
    read_in(other, &install::exe_of(other), &other_app::data_dir(other))
}

fn read_in(other: &App, exe: &Path, data: &Path) -> Option<OtherUpdate> {
    if !exe.is_file() {
        return None;
    }
    let installed = version_info::string(&exe.to_string_lossy(), "FileVersion")?;
    let config = std::fs::read_to_string(data.join("config.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(config::strip_bom(&text)).ok());
    let updates = config.as_ref().and_then(|config| config.get("updates"));
    let staged = exe
        .parent()
        .and_then(|dir| update_stage::staged_tag_of(dir, other));
    Some(OtherUpdate {
        name: other.name,
        newer: updates.and_then(|updates| newer(other, &installed, updates, staged.as_deref())),
        installed,
    })
}

fn newer(other: &App, installed: &str, updates: &Value, staged: Option<&str>) -> Option<Newer> {
    let tag = updates.get("latest")?.as_str()?;
    github::is_newer(tag, installed).then(|| Newer {
        tag: tag.to_string(),
        page: other.repo_page(&format!("releases/tag/{tag}")),
        downloaded: staged == Some(tag),
        found: updates
            .get("last_check")
            .and_then(Value::as_u64)
            .unwrap_or(0),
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

/// Asks the installed app to check now and to update itself; it shows its
/// own progress. It is started for that when it does not run. The error is
/// for the user to read.
pub fn start() -> Result<(), String> {
    let (Some(other), Some(known)) = (other(), read()) else {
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
        let updates = json!({ "latest": "v0.6.1", "last_check": 7 });
        let found = newer(&FLEET, "0.6.0", &updates, None).unwrap();
        assert_eq!((found.tag.as_str(), found.found), ("v0.6.1", 7));
        assert_eq!(
            found.page,
            "https://github.com/OliverD25/fleet/releases/tag/v0.6.1"
        );
        assert!(!found.downloaded);
        assert!(
            newer(&FLEET, "0.6.0", &updates, Some("v0.6.1"))
                .unwrap()
                .downloaded
        );
        assert_eq!(newer(&FLEET, "0.6.1", &updates, None), None, "up to date");
        assert_eq!(newer(&FLEET, "0.6.0", &json!({}), None), None);
    }

    #[test]
    fn without_an_installed_exe_there_is_nothing_to_update() {
        let nowhere = std::env::temp_dir().join("wincraft-no-such-folder");
        assert_eq!(read_in(&FLEET, &nowhere.join("fleet.exe"), &nowhere), None);
    }

    #[test]
    fn an_app_from_before_the_flag_is_told_only_while_it_runs() {
        let flag = Ask::Start(vec!["--update".to_string()]);
        assert_eq!(ask(&FLEET, "0.6.0", true), flag);
        assert_eq!(ask(&FLEET, "0.7.3", false), flag);
        let command = ["cmd", "run", "fleet.update"].map(String::from).to_vec();
        assert_eq!(ask(&FLEET, "0.5.0", true), Ask::Start(command));
        assert_eq!(ask(&FLEET, "0.5.0", false), Ask::StartItFirst);
    }
}
