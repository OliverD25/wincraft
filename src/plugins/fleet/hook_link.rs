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
/// The row that makes the connection Fleet's own.
pub(super) const MOVE_KEY: &str = "/claude_code_connection";
const MOVE: &str = "Move to Fleet";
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

/// The row under it, only in the app that is the list alone, while the
/// connection is the other app's: when that program is gone, Fleet hears
/// nothing, and a fix in Fleet's own hook does not run.
pub(super) fn move_field() -> Option<DynamicField> {
    let path = settings::settings_path().filter(|_| !cfg!(test))?;
    let owner = settings::owner_of(&path)?;
    let works = settings::gone_program(&path).is_none();
    move_row(owner, works)
}

/// A connection whose program is gone has Connect in the row above.
fn move_row(owner: &App, works: bool) -> Option<DynamicField> {
    app().only_plugin()?;
    if owner.id == app().id || !works {
        return None;
    }
    let (this, other) = (app().name, owner.name);
    Some(DynamicField {
        key: MOVE_KEY.to_string(),
        label: "Connection through WinCraft".to_string(),
        help: format!("Claude Code starts {other}, and {other} tells {this}. Without {other}'s program {this} hears nothing. {MOVE} makes Claude Code start {this} itself: it changes your Claude Code settings.json and keeps a backup of the file next to it. {other} still gets the marks."),
        kind: FieldKind::Button(MOVE),
        value: Value::Null,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Connect,
    Disconnect,
    Move,
}

/// The button was clicked: connect, or disconnect when connected. An
/// outdated hook counts as not connected, so the click updates it.
pub(super) fn press(hold_s: u64) {
    change(hold_s, None);
}

/// "Move to Fleet" was clicked.
pub(super) fn press_move(hold_s: u64) {
    change(hold_s, Some(Change::Move));
}

/// "Repair" on the notice was clicked. Never disconnects: the program can
/// be back since the notice came.
pub(super) fn repair(hold_s: u64) {
    change(hold_s, Some(Change::Connect));
}

fn change(hold_s: u64, wanted: Option<Change>) {
    let Some(path) = settings::settings_path() else {
        host::notify(
            app().list_name,
            &app()
                .words("WinCraft did not find your Claude Code settings: USERPROFILE is not set."),
        );
        return;
    };
    let change = wanted.unwrap_or_else(|| {
        if settings::status_of(&path, hold_s).connected() {
            Change::Disconnect
        } else {
            Change::Connect
        }
    });
    let own = || {
        std::env::current_exe()
            .map_err(|err| format!("{} cannot find its own program ({err})", app().name))
    };
    let result = match change {
        Change::Connect => own().and_then(|exe| settings::connect_file(&path, &exe, hold_s)),
        Change::Move => own().and_then(|exe| settings::take_over_file(&path, &exe, hold_s)),
        Change::Disconnect => settings::disconnect_file(&path),
    };
    match &result {
        Ok(changed) => log::info!(
            "deck: Claude Code hook {} ({}changed {})",
            match change {
                Change::Connect => "connected",
                Change::Move => "moved to this app",
                Change::Disconnect => "disconnected",
            },
            if *changed { "" } else { "un" },
            path.display()
        ),
        Err(err) => log::warn!(
            "deck: Claude Code hook not changed in {}: {err}",
            path.display()
        ),
    }
    let text = match (&result, change) {
        (Ok(_), Change::Move) => moved(),
        _ => settings::balloon(change != Change::Disconnect, &result, &path, other_here()),
    };
    host::notify(app().list_name, &text);
    host::plugin_changed();
}

/// Claude Code reads its hooks when a chat starts.
fn moved() -> String {
    format!(
        "Claude Code starts {} itself now. A chat that is open can go on with the old connection until it starts again.",
        app().name
    )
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
    fn only_fleet_offers_to_take_a_working_connection_of_wincraft() {
        assert!(move_row(&FLEET, true).is_none(), "not in WinCraft");
        as_app(&FLEET, || {
            assert!(move_row(&FLEET, true).is_none(), "it is Fleet's already");
            assert!(move_row(&WINCRAFT, false).is_none(), "Connect repairs it");
            let row = move_row(&WINCRAFT, true).unwrap();
            assert_eq!(row.kind, FieldKind::Button("Move to Fleet"));
            assert!(row
                .help
                .starts_with("Claude Code starts WinCraft, and WinCraft tells Fleet. "));
            assert!(moved().starts_with("Claude Code starts Fleet itself now. "));
        });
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
