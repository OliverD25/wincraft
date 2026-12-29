//! The door's `hotkey remove` and `hotkey reset`: what Remove hotkey, Reset
//! to default and Reset all do on the Hotkeys page. A default that something
//! else holds now is refused, by the rules of `hotkey set`.

use super::hotkey::hotkey_refusal;
use super::*;
use crate::core::shortcuts::{parse, same_text};

/// `wincraft hotkey reset --all`, in place of a name.
pub(super) const ALL: &str = "--all";

/// One hotkey by its name on the Hotkeys page, and the keys it gets.
pub(super) type Keys = (String, String);

fn missing(action: &str, name: &str) -> Outcome {
    Outcome::reply(agent_door::failed(
        action,
        &format!("no hotkey named \"{name}\""),
        &format!("wincraft hotkey get {} lists its hotkeys", owner_of(name)),
    ))
}

fn change(row: &HotkeyRow, to: &str) -> Change {
    Change::new("hotkey", &row.action, "keys", json!(row.keys), json!(to))
}

pub(super) fn hotkey_remove(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "hotkey.remove";
    let name = request.target.as_str();
    let mut page = target.hotkeys_page().into_iter();
    let Some(row) = page.find(|row| row.action == name) else {
        return missing(action, name);
    };
    if name == app().key("palette") {
        return Outcome::reply(agent_door::refused(
            action,
            "refused: the palette always has a hotkey",
            "wincraft hotkey set wincraft.palette <keys> gives it others",
        ));
    }
    if row.keys.is_empty() {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let changes = vec![change(&row, "")];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let what = format!("removed the hotkey {} of {}", row.keys, row.label);
    put(target, &[(row.action.clone(), String::new())]);
    let verify = verified(target, &changes);
    finish(
        action,
        changes,
        verify,
        what,
        Some(Undo::Hotkeys(vec![(row.action, row.keys)])),
    )
}

pub(super) fn hotkey_reset(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "hotkey.reset";
    let name = request.target.as_str();
    let page = target.hotkeys_page();
    if name != ALL && !page.iter().any(|row| row.action == name) {
        return missing(action, name);
    }
    let rows: Vec<&HotkeyRow> = page
        .iter()
        .filter(|row| (name == ALL || row.action == name) && !same_text(&row.keys, &row.default))
        .collect();
    for row in &rows {
        let others = page
            .iter()
            .filter(|other| !rows.iter().any(|row| row.action == other.action));
        let refusal = default_refusal(target, row, others, request);
        if let Some((message, hint)) = refusal {
            return Outcome::reply(agent_door::refused(action, &message, &hint));
        }
    }
    let changes: Vec<Change> = rows.iter().map(|row| change(row, &row.default)).collect();
    if changes.is_empty() || request.dry_run {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &changes, None));
    }
    let what = match rows.as_slice() {
        [row] if row.default.is_empty() => {
            format!("removed the hotkey {} of {}", row.keys, row.label)
        }
        [row] => format!(
            "set the {} hotkey back to its default, {}",
            row.label, row.default
        ),
        rows => format!("set {} hotkeys back to their defaults", rows.len()),
    };
    let wanted: Vec<Keys> = rows
        .iter()
        .map(|row| (row.action.clone(), row.default.clone()))
        .collect();
    let was: Vec<Keys> = rows
        .iter()
        .map(|row| (row.action.clone(), row.keys.clone()))
        .collect();
    put(target, &wanted);
    let verify = verified(target, &changes);
    finish(action, changes, verify, what, Some(Undo::Hotkeys(was)))
}

/// Why the default keys of `row` cannot be given back: a command that keeps
/// its keys (one of `others`), Windows or another app holds them.
pub(super) fn default_refusal<'a>(
    target: &dyn Target,
    row: &HotkeyRow,
    mut others: impl Iterator<Item = &'a HotkeyRow>,
    request: &Request,
) -> Option<(String, String)> {
    let wanted = parse(&row.default)?;
    let taker = others.find(|other| {
        // A chord holds its first press.
        parse(&other.keys).is_some_and(|keys| hotkeys::same(keys.first, wanted.first))
    });
    let holder = target.hotkey_holder(&row.default);
    let refusal = match (&holder, taker) {
        (Some(_), Some(other)) => {
            hotkey_refusal(&row.action, &row.default, None, Some(&other.action))
        }
        // Held by one that lets go of it in the same change.
        (Some(_), None) => None,
        (None, _) => {
            let verdict = request.verdicts.get(&row.default);
            hotkey_refusal(&row.action, &row.default, verdict, None)
        }
    };
    refusal.map(|(message, _)| {
        let name = &row.action;
        (
            format!("{message}, and {name} has them as its default"),
            format!("nothing was changed; change what holds them first, or give {name} other keys: wincraft hotkey set {name} <keys>"),
        )
    })
}

/// Gives each hotkey its keys. Where one gets the keys that another of them
/// still has, that one lets go first: Windows gives keys to one owner only.
pub(super) fn put(target: &mut dyn Target, wanted: &[Keys]) {
    let palette = app().key("palette");
    let page = target.hotkeys_page();
    let first = |keys: &str| parse(keys).map(|keys| keys.first);
    let let_go: Vec<ShortcutChange> = page
        .iter()
        .filter(|row| {
            row.action != palette
                && wanted.iter().any(|(name, _)| *name == row.action)
                && first(&row.keys).is_some_and(|held| {
                    wanted.iter().any(|(name, keys)| {
                        *name != row.action
                            && first(keys).is_some_and(|keys| hotkeys::same(keys, held))
                    })
                })
        })
        .map(|row| key_change(&row.action, ""))
        .collect();
    if !let_go.is_empty() {
        target.set_hotkeys(let_go);
    }
    // The palette is never without keys, so it moves off its old ones first.
    let (palette, rest): (Vec<&Keys>, Vec<&Keys>) =
        wanted.iter().partition(|(name, _)| *name == palette);
    for part in [palette, rest] {
        if !part.is_empty() {
            let changes = part.iter().map(|(name, keys)| key_change(name, keys));
            target.set_hotkeys(changes.collect());
        }
    }
}

fn key_change(name: &str, keys: &str) -> ShortcutChange {
    ShortcutChange {
        id: name.to_string(),
        binding: Some(keys.to_string()),
    }
}

/// Each hotkey reads back as the change says, and Windows gave the keys.
fn verified(target: &dyn Target, changes: &[Change]) -> Verify {
    let page = target.hotkeys_page();
    let passed = changes.iter().all(|change| {
        let wanted = change.to.as_str().unwrap_or_default();
        page.iter()
            .find(|row| row.action == change.id)
            .is_some_and(|row| same_text(&row.keys, wanted) && row.registered)
    });
    Verify {
        passed,
        checks: 2 * changes.len() as u32,
    }
}

#[cfg(test)]
#[path = "hotkey_reset_tests.rs"]
mod tests;
