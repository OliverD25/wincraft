//! The "Claude Code hook" row on Fleet's settings page. Its button
//! adds WinCraft's own hook (`wincraft.exe --claude-hook`) to the user's
//! Claude Code settings, or takes it out, and only on that click
//! (Principle 1). Without the hook Fleet cannot know that a chat asks
//! the user something or needs approval. WinCraft and Fleet share the hook,
//! so the row also says when it is the other app's.

use serde_json::Value;

use crate::core::app::{app, App};
use crate::core::claude_hook::settings::{self, Status};
use crate::core::traits::{DynamicField, FieldKind};
use crate::core::{host, other_app};

pub(super) const KEY: &str = "/claude_code_hook";
pub(super) const GROUP: &str = "Claude Code";
const CONNECT: &str = "Connect to Claude Code";
const DISCONNECT: &str = "Disconnect from Claude Code";
const HELP: &str = "Fleet shows Asks you and Needs approval only when Claude Code tells WinCraft. Connect adds WinCraft's hook to your Claude Code settings.json and keeps a backup of the file next to it. Disconnect takes the hook out again. A chat shows the mark from its next question on.";

/// The other app that the connection serves too, when it is on this PC.
fn other_here() -> Option<&'static App> {
    other_app::others().find(|other| other_app::is_here(other))
}

/// What the row says: the status, whose hook it is when it is not this
/// app's, and what the button does.
fn help(status: Status, owner: Option<&App>, other: Option<&App>) -> String {
    let mut text = status.line().to_string();
    if let Some(owner) = owner.filter(|owner| status == Status::Connected && owner.id != app().id) {
        text += &format!(" by {}", owner.name);
    }
    text += ". ";
    if let Some(other) = other {
        text += &format!(
            "One connection serves {} and {}, and Disconnect stops it for both. ",
            app().name,
            other.name
        );
    }
    text + &app().list_words(HELP)
}

/// The row, for the hold time set now ("Hold a question on the card").
pub(super) fn field(hold_s: u64) -> DynamicField {
    // A test never reads the user's own settings.
    let path = settings::settings_path().filter(|_| !cfg!(test));
    let status = path.as_ref().map_or(Status::NotConnected, |path| {
        settings::status_of(path, hold_s)
    });
    let owner = path.as_ref().and_then(|path| settings::owner_of(path));
    DynamicField {
        key: KEY.to_string(),
        label: "Claude Code hook".to_string(),
        help: help(status, owner, other_here()),
        kind: FieldKind::Button(if status.connected() {
            DISCONNECT
        } else {
            CONNECT
        }),
        value: Value::Null,
    }
}

/// The button was clicked: connect, or disconnect when connected. An
/// outdated hook counts as not connected, so the click updates it.
pub(super) fn press(hold_s: u64) {
    let Some(path) = settings::settings_path() else {
        host::notify(
            app().list_name,
            &app()
                .words("WinCraft did not find your Claude Code settings: USERPROFILE is not set."),
        );
        return;
    };
    let connect = !settings::status_of(&path, hold_s).connected();
    let result = if connect {
        std::env::current_exe()
            .map_err(|err| format!("{} cannot find its own program ({err})", app().name))
            .and_then(|exe| settings::connect_file(&path, &exe, hold_s))
    } else {
        settings::disconnect_file(&path)
    };
    match &result {
        Ok(changed) => log::info!(
            "deck: Claude Code hook {} ({}changed {})",
            if connect { "connected" } else { "disconnected" },
            if *changed { "" } else { "un" },
            path.display()
        ),
        Err(err) => log::warn!(
            "deck: Claude Code hook not changed in {}: {err}",
            path.display()
        ),
    }
    host::notify(
        app().list_name,
        &settings::balloon(connect, &result, &path, other_here()),
    );
    host::plugin_changed();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::tests::as_app;
    use crate::{FLEET, WINCRAFT};

    #[test]
    fn the_row_says_whose_connection_it_is_and_who_it_serves() {
        let alone = help(Status::Connected, Some(&WINCRAFT), None);
        assert!(
            alone.starts_with("Connected to Claude Code. WinCraft Chats shows"),
            "{alone}"
        );
        let by_fleet = help(Status::Connected, Some(&FLEET), Some(&FLEET));
        assert!(
            by_fleet.starts_with("Connected to Claude Code by Fleet. One connection serves WinCraft and Fleet, and Disconnect stops it for both. "),
            "{by_fleet}"
        );
        let broken = help(Status::Broken, Some(&FLEET), None);
        assert!(broken.starts_with("The connection is broken: ") && !broken.contains("by Fleet"));
    }

    #[test]
    fn in_fleet_the_row_speaks_of_fleet_alone() {
        as_app(&FLEET, || {
            let text = help(Status::NotConnected, None, None);
            assert!(!text.contains("WinCraft"), "{text}");
            assert!(text.contains("Connect adds Fleet's hook"), "{text}");
        });
    }
}
