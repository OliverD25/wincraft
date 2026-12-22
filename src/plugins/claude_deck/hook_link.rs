//! The "Claude Code hook" row on ClaudeDeck's settings page. Its button
//! adds WinCraft's own hook (`wincraft.exe --claude-hook`) to the user's
//! Claude Code settings, or takes it out, and only on that click
//! (Principle 1). Without the hook ClaudeDeck cannot know that a chat asks
//! the user something or needs approval.

use serde_json::Value;

use crate::core::app::app;
use crate::core::claude_hook::settings::{self, Status};
use crate::core::host;
use crate::core::traits::{DynamicField, FieldKind};

use super::is_the_app;

pub(super) const KEY: &str = "/claude_code_hook";
pub(super) const GROUP: &str = "Claude Code";
const CONNECT: &str = "Connect to Claude Code";
const DISCONNECT: &str = "Disconnect from Claude Code";
const HELP: &str = "Fleet shows Asks you and Needs approval only when Claude Code tells WinCraft. Connect adds WinCraft's hook to your Claude Code settings.json and keeps a backup of the file next to it. Disconnect takes the hook out again. A chat shows the mark from its next question on.";

/// Fleet writes no hook yet: with WinCraft's hook in the same file every
/// question would be held twice. The button works once the two apps share
/// one hook (stage D4, step 4).
const HELP_ALONE: &str =
    "Fleet shows Asks you and Needs approval only when Claude Code tells it. This version cannot connect yet and changes nothing.";

fn status(hold_s: u64) -> Status {
    settings::settings_path().map_or(Status::NotConnected, |path| {
        settings::status_of(&path, hold_s)
    })
}

/// The row, for the hold time set now ("Hold a question on the card").
pub(super) fn field(hold_s: u64) -> DynamicField {
    let status = status(hold_s);
    let help = if is_the_app() {
        HELP_ALONE.into()
    } else {
        app().words(HELP)
    };
    DynamicField {
        key: KEY.to_string(),
        label: "Claude Code hook".to_string(),
        help: format!("{}. {help}", status.line()),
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
    if is_the_app() {
        log::info!("deck: Connect to Claude Code writes nothing in this version");
        host::notify(app().name, HELP_ALONE);
        return;
    }
    let Some(path) = settings::settings_path() else {
        host::notify(
            "Fleet",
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
    host::notify("Fleet", &settings::balloon(connect, &result, &path));
    host::plugin_changed();
}
