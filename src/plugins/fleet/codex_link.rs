//! The "Codex hook" row on the deck's settings page, like the Claude Code
//! one (`hook_link`). Its button adds the hook (`--codex-hook`) to the
//! user's Codex settings, or takes it out, and only on that click
//! (Principle 1). The row is there only when Codex was used on this PC.

use serde_json::Value;

use crate::core::app::app;
use crate::core::codex_hook::settings::{self, Status};
use crate::core::host;
use crate::core::traits::{DynamicField, FieldKind};

pub(super) const KEY: &str = "/codex_hook";
pub(super) const GROUP: &str = "Codex";
const CONNECT: &str = "Connect to Codex";
const DISCONNECT: &str = "Disconnect from Codex";
const HELP: &str = "Fleet shows Asks you and Needs approval for Codex, and the terminal of a session, only when Codex tells WinCraft. Connect adds WinCraft's hook to the end of your Codex config.toml and keeps a backup of the file next to it. Codex asks you once to trust the hook: type /hooks in Codex. Disconnect takes the hook out again.";

pub(super) fn field() -> Option<DynamicField> {
    let status = settings::status_of(&settings::settings_path()?);
    Some(row(status))
}

fn row(status: Status) -> DynamicField {
    DynamicField {
        key: KEY.to_string(),
        label: "Codex hook".to_string(),
        help: format!("{}. {}", status.line(), app().list_words(HELP)),
        kind: FieldKind::Button(if status.connected() {
            DISCONNECT
        } else {
            CONNECT
        }),
        value: Value::Null,
    }
}

/// The button was clicked: connect, or disconnect when connected.
pub(super) fn press() {
    let Some(path) = settings::settings_path() else {
        host::notify(
            app().list_name,
            &app().words("WinCraft did not find Codex on this PC."),
        );
        return;
    };
    let connect = !settings::status_of(&path).connected();
    let result = if connect {
        std::env::current_exe()
            .map_err(|err| format!("{} cannot find its own program ({err})", app().name))
            .and_then(|exe| settings::connect_file(&path, &exe))
    } else {
        settings::disconnect_file(&path)
    };
    match &result {
        Ok(changed) => log::info!(
            "deck: Codex hook {} ({}changed {})",
            if connect { "connected" } else { "disconnected" },
            if *changed { "" } else { "un" },
            path.display()
        ),
        Err(err) => log::warn!("deck: Codex hook not changed in {}: {err}", path.display()),
    }
    host::notify(app().list_name, &settings::balloon(connect, &result, &path));
    host::plugin_changed();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_says_the_state_and_how_to_trust_the_hook() {
        let row = row(Status::NotConnected);
        assert_eq!(row.kind, FieldKind::Button(CONNECT));
        assert!(row.help.starts_with("Not connected. "), "{}", row.help);
        assert!(row.help.contains("type /hooks in Codex"));
        let connected = super::row(Status::Connected);
        assert_eq!(connected.kind, FieldKind::Button(DISCONNECT));
    }

    #[test]
    fn codex_waits_longer_than_any_hold() {
        const { assert!(super::super::answer::MAX_HOLD_S <= settings::LONGEST_HOLD_S) };
    }

    /// The tests never look at the user's own Codex folder.
    #[test]
    fn without_codex_there_is_no_row() {
        assert!(field().is_none());
    }
}
