//! The door's hotkeys: get and set, and when keys may not be given.

use super::*;
use crate::core::app::app;

pub(super) fn hotkey_json(plugin: &str, row: &HotkeyRow) -> Value {
    json!({
        "name": format!("{plugin}.{}", row.action),
        "label": row.label,
        "keys": row.keys,
        "default": row.default,
        "registered": row.registered,
    })
}

pub(super) fn hotkey_get(target: &dyn Target, name: &str) -> Outcome {
    let action = "hotkey.get";
    let (plugin, wanted) = name.split_once('.').unwrap_or((name, ""));
    let Some(rows) = target.hotkeys(plugin) else {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("no {} \"{plugin}\"", app().either("plugin", "group")),
            &app().either(
                "wincraft plugin list shows the plugin ids",
                "wincraft describe lists the groups",
            ),
        ));
    };
    if wanted.is_empty() {
        let all: Vec<Value> = rows.iter().map(|row| hotkey_json(plugin, row)).collect();
        return Outcome::reply(agent_door::ok(action, json!({ "hotkeys": all })));
    }
    match rows.iter().find(|row| row.action == wanted) {
        Some(row) => Outcome::reply(agent_door::ok(action, hotkey_json(plugin, row))),
        None => Outcome::reply(agent_door::failed(
            action,
            &format!("{plugin} has no hotkey \"{wanted}\""),
            &format!("wincraft hotkey get {plugin} lists its hotkeys"),
        )),
    }
}

/// Why the keys may not be given to `target`, if they may not: Windows
/// or another app holds them, or another WinCraft command does. Keys the
/// same binding holds already are fine.
pub(super) fn hotkey_refusal(
    target: &str,
    keys: &str,
    verdict: Option<&Verdict>,
    holder: Option<&str>,
) -> Option<(String, String)> {
    let check = format!(
        "wincraft --hotkey-verdict={keys} checks a combination; Win+Alt and a letter is often free"
    );
    match holder {
        Some(holder) if holder == target => return None,
        Some(holder) => {
            return Some((
                format!(
                    "refused: {keys} is used by {holder} in {app}",
                    app = app().name
                ),
                format!(
                "wincraft hotkey get {holder} shows it; change that one first, or pick other keys"
            ),
            ))
        }
        None => {}
    }
    let verdict = verdict?;
    match verdict.status.as_str() {
        "windows" => Some((
            format!("refused: Windows uses {keys}"),
            format!("{}; {check}", verdict.text),
        )),
        "app" | "wincraft" => {
            let owner = if verdict.owner.is_empty() {
                "another app"
            } else {
                verdict.owner.as_str()
            };
            Some((
                format!("refused: {keys} is used by {owner}"),
                format!("pick other keys; {check}"),
            ))
        }
        _ => None,
    }
}

pub(super) fn hotkey_set(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "hotkey.set";
    let name = request.target.as_str();
    let (plugin, wanted_action) = name.split_once('.').unwrap_or((name, ""));
    let typed = request
        .value
        .as_ref()
        .and_then(Value::as_str)
        .unwrap_or_default();
    let keys = match hotkeys::parse(typed) {
        Ok(hotkey) => hotkeys::format(hotkey),
        Err(err) => {
            return Outcome::reply(agent_door::failed(
                action,
                &format!("\"{typed}\": {err}"),
                "write one key press such as Win+Alt+Q",
            ))
        }
    };
    let row = match target
        .hotkeys(plugin)
        .and_then(|rows| rows.into_iter().find(|row| row.action == wanted_action))
    {
        Some(row) => row,
        None => {
            return Outcome::reply(agent_door::failed(
                action,
                &format!("no hotkey named \"{name}\""),
                &format!("wincraft hotkey get {plugin} lists its hotkeys"),
            ))
        }
    };
    let holder = target.hotkey_holder(&keys);
    if let Some((message, hint)) =
        hotkey_refusal(name, &keys, request.verdict.as_ref(), holder.as_deref())
    {
        return Outcome::reply(agent_door::refused(action, &message, &hint));
    }
    if row.keys == keys {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let changes = vec![Change::new(
        "hotkey",
        name,
        "keys",
        json!(row.keys),
        json!(keys),
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    target.set_hotkey(plugin, wanted_action, &keys);
    let now = target
        .hotkeys(plugin)
        .and_then(|rows| rows.into_iter().find(|row| row.action == wanted_action));
    let verify = Verify {
        passed: now.is_some_and(|now| now.keys == keys && now.registered),
        checks: 2,
    };
    finish(
        action,
        changes,
        verify,
        format!("set the {} hotkey to {keys}", row.label),
        Some(Undo::Hotkey {
            plugin: plugin.to_string(),
            action: wanted_action.to_string(),
            from: row.keys,
        }),
    )
}
