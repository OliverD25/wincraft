//! `wincraft path add|remove|status` and the Settings button: whether the
//! install folder is on the user's PATH, and putting it there or taking it
//! out on request. Install and update never touch the PATH. It works on the
//! user's own environment only (`HKCU\Environment`), so the command runs in
//! the terminal's process and needs no running WinCraft.

use std::path::Path;

use serde_json::{json, Value};

use crate::core::agent_audit::{self, Entry};
use crate::core::agent_door::{self, Change, Verify};
use crate::core::app::app;
use crate::core::install_path::{self, PathStore};
use crate::core::{clock, config, install, instance};

/// What `wincraft path <word>` can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathAction {
    Add,
    Remove,
    Status,
}

impl PathAction {
    pub fn word(self) -> &'static str {
        match self {
            PathAction::Add => "add",
            PathAction::Remove => "remove",
            PathAction::Status => "status",
        }
    }
}

/// Whether the folder is on the PATH in `store`.
pub fn is_on(store: &dyn PathStore, dir: &Path) -> Result<bool, String> {
    let current = store.read()?;
    Ok(current
        .split(';')
        .any(|entry| install_path::same_entry(entry, &dir.to_string_lossy())))
}

/// Whether the install folder is on this user's PATH now.
pub fn install_folder_on_path() -> Result<bool, String> {
    is_on(&install_path::UserEnvironment, &install::dir())
}

/// Puts the install folder on the user's PATH, or takes it out; true when
/// that changed anything. Refused for a test copy and, when adding, before
/// WinCraft is installed.
pub fn set_install_folder(on: bool) -> Result<bool, String> {
    check_allowed(on, instance::is_test(), install::exe().exists())?;
    let store = &mut install_path::UserEnvironment;
    if on {
        install_path::add(store, &install::dir())
    } else {
        install_path::remove(store, &install::dir())
    }
}

fn check_allowed(adding: bool, test_copy: bool, installed: bool) -> Result<(), String> {
    if test_copy {
        return Err("a test copy never changes the real PATH".to_string());
    }
    if adding && !installed {
        return Err(
            app().words("WinCraft is not installed yet, so there is no folder to add: run wincraft.exe --install first")
                .into_owned(),
        );
    }
    Ok(())
}

/// Runs the command and returns the reply in the agent door's shape.
pub fn run(action: PathAction, dry_run: bool, actor: &str) -> Value {
    let name = format!("path.{}", action.word());
    let folder = install::dir().to_string_lossy().to_string();
    let before = match install_folder_on_path() {
        Ok(on) => on,
        Err(err) => return agent_door::failed(&name, &err, "your user PATH could not be read"),
    };
    if action == PathAction::Status {
        return agent_door::ok(&name, json!({"on_path": before, "folder": folder}));
    }
    let want = action == PathAction::Add;
    let change = Change {
        entity: "path".to_string(),
        id: app().id.to_string(),
        field: "install folder on the user PATH".to_string(),
        from: json!(before),
        to: json!(want),
    };
    if before == want {
        return agent_door::changed(&name, dry_run, &[], None);
    }
    if dry_run {
        return agent_door::changed(&name, true, &[change], None);
    }
    if let Err(err) = set_install_folder(want) {
        return agent_door::failed(
            &name,
            &err,
            "wincraft path status shows where the PATH stands",
        );
    }
    let after = install_folder_on_path().unwrap_or(before);
    let verify = Verify {
        passed: after == want,
        checks: 1,
    };
    let mut reply = agent_door::changed(&name, false, std::slice::from_ref(&change), Some(verify));
    let id = agent_audit::id_at(clock::now_ms());
    let line = agent_audit::line(&Entry {
        id: &id,
        time: &clock::local_iso(std::time::SystemTime::now()),
        actor,
        door: "cli",
        action: &name,
        inputs: json!({}),
        changes: &[change],
        verify: Some(verify),
        session: agent_door::own_session().as_deref(),
    });
    match agent_audit::append(&config::data_dir(), &line) {
        Ok(()) => reply["audit_id"] = json!(id),
        Err(reason) => log::warn!("agent door: {reason}"),
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Memory(String);

    impl PathStore for Memory {
        fn read(&self) -> Result<String, String> {
            Ok(self.0.clone())
        }
        fn write(&mut self, value: &str) -> Result<(), String> {
            self.0 = value.to_string();
            Ok(())
        }
        fn broadcast(&mut self) {}
    }

    #[test]
    fn the_folder_is_found_with_or_without_case_and_a_trailing_slash() {
        let dir = Path::new(r"C:\Apps\WinCraft");
        assert!(is_on(&Memory(r"C:\x;c:\apps\wincraft\".into()), dir).unwrap());
        assert!(!is_on(&Memory(r"C:\x;C:\Apps\WinCraft2".into()), dir).unwrap());
        assert!(!is_on(&Memory(String::new()), dir).unwrap());
    }

    #[test]
    fn a_test_copy_and_an_uninstalled_wincraft_are_refused_for_add() {
        assert!(check_allowed(true, true, true).is_err());
        assert!(check_allowed(false, true, true).is_err());
        assert!(check_allowed(true, false, false).is_err());
        assert!(
            check_allowed(false, false, false).is_ok(),
            "removing is fine"
        );
        assert!(check_allowed(true, false, true).is_ok());
    }

    #[test]
    fn a_status_read_names_the_folder_and_changes_nothing() {
        // The test process is a test copy, so only the read path is run.
        let reply = run(PathAction::Status, false, "parity");
        assert_eq!(reply["ok"], true, "{reply}");
        assert!(reply["data"]["folder"].is_string());
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_path_action: PathAction {
        PathAction::Add => to::row("settings.path-add"),
        PathAction::Remove => to::row("settings.path-remove"),
        PathAction::Status => to::row("settings.path-status"),
    }
}
