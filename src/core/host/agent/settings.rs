//! The door's settings: list, get and set, and how a typed value becomes
//! the value the settings window would save.

use super::told::shown;
use super::*;
use crate::core::app::app;
use crate::core::registry;
use crate::search::providers::{shell, web};

pub(super) fn kind_json(kind: &FieldKind) -> Value {
    match kind {
        FieldKind::Slider { min, max, step } => {
            json!({"type": "slider", "min": min, "max": max, "step": step})
        }
        FieldKind::Number { min, max } => json!({"type": "number", "min": min, "max": max}),
        FieldKind::Choice(options) => json!({"type": "choice", "options": options}),
        FieldKind::Button(label) => json!({"type": "button", "label": label}),
        other => json!({"type": other.name().to_lowercase()}),
    }
}

pub(super) fn setting_json(target: &dyn Target, entry: &SettingEntry) -> Value {
    json!({
        "name": entry.full_name,
        "label": entry.label,
        "kind": kind_json(&entry.kind),
        "value": target.setting(&entry.full_name).unwrap_or(Value::Null),
    })
}

pub(super) fn setting_list(target: &dyn Target, owner: &str) -> Outcome {
    let action = "setting.list";
    let all = target.settings();
    let rows: Vec<Value> = all
        .iter()
        .filter(|entry| owner.is_empty() || owner_of(&entry.full_name) == owner)
        .map(|entry| setting_json(target, entry))
        .collect();
    if rows.is_empty() && !owner.is_empty() {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("no settings for \"{owner}\""),
            &app().either(
                "wincraft plugin list shows the plugin ids; wincraft setting list shows all",
                "wincraft setting list shows all",
            ),
        ));
    }
    Outcome::reply(agent_door::ok(action, json!({ "settings": rows })))
}

pub(super) fn find_setting(
    target: &dyn Target,
    action: &str,
    name: &str,
) -> Result<SettingEntry, Value> {
    target
        .settings()
        .into_iter()
        .find(|entry| entry.full_name == name)
        .ok_or_else(|| {
            agent_door::failed(
                action,
                &format!("no setting named \"{name}\""),
                &format!(
                    "wincraft setting list {} shows its settings",
                    owner_of(name)
                ),
            )
        })
}

pub(super) fn setting_get(target: &dyn Target, name: &str) -> Outcome {
    match find_setting(target, "setting.get", name) {
        Ok(entry) => Outcome::reply(agent_door::ok("setting.get", setting_json(target, &entry))),
        Err(reply) => Outcome::reply(reply),
    }
}

/// The value as the settings window would save it, from what an agent
/// typed: "on" for a switch, "45" for a number, "week" for "After a week".
pub(super) fn coerce(kind: &FieldKind, value: &Value) -> Result<Value, String> {
    let text = match value {
        Value::String(text) => text.trim().to_string(),
        other => other.to_string(),
    };
    match kind {
        FieldKind::Toggle => match text.to_lowercase().as_str() {
            "true" | "on" | "yes" | "1" => Ok(json!(true)),
            "false" | "off" | "no" | "0" => Ok(json!(false)),
            _ => Err(format!("\"{text}\" is not on or off")),
        },
        FieldKind::Slider { min, max, .. } | FieldKind::Number { min, max } => {
            let number: f64 = text
                .parse()
                .map_err(|_| format!("\"{text}\" is not a number"))?;
            if number < *min || number > *max || !number.is_finite() {
                return Err(format!("{number} is outside {min} to {max}"));
            }
            serde_json::Number::from_f64(number)
                .map(Value::Number)
                .ok_or_else(|| format!("\"{text}\" is not a number"))
        }
        FieldKind::Text | FieldKind::Path => Ok(json!(text)),
        FieldKind::Choice(options) => pick_option(options, &text).map(|option| json!(option)),
        FieldKind::Button(_) => Err("a button has no value to set".to_string()),
    }
}

pub(super) fn pick_option(options: &[&'static str], text: &str) -> Result<&'static str, String> {
    let wanted = text.to_lowercase();
    if let Some(option) = options
        .iter()
        .find(|option| option.to_lowercase() == wanted)
    {
        return Ok(option);
    }
    let found: Vec<&&str> = options
        .iter()
        .filter(|option| {
            !wanted.is_empty()
                && option
                    .to_lowercase()
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|word| word == wanted)
        })
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        _ => Err(format!("\"{text}\" is not one of: {}", options.join(", "))),
    }
}

/// The same value, for the read-back check: numbers compare as numbers.
pub(super) fn same_value(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

/// A value in words for the notice: 45, not 45.0; text without quotes.
pub(super) fn value_words(value: &Value) -> String {
    match value {
        Value::String(text) if text.is_empty() => "empty".to_string(),
        Value::String(text) => text.clone(),
        Value::Bool(true) => "on".to_string(),
        Value::Bool(false) => "off".to_string(),
        Value::Number(number) => match number.as_f64() {
            Some(x) if x.fract() == 0.0 && x.abs() < 1e15 => format!("{}", x as i64),
            _ => number.to_string(),
        },
        other => other.to_string(),
    }
}

/// "Bitwarden" for "bitwarden.clear_seconds", "WinCraft" for its own.
pub(super) fn owner_name(target: &dyn Target, name: &str) -> String {
    let owner = owner_of(name);
    target
        .plugins()
        .into_iter()
        .find(|plugin| plugin.id == owner)
        .map_or_else(|| app().name.to_string(), |plugin| plugin.name)
}

pub(super) fn setting_set(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "setting.set";
    let name = request.target.as_str();
    let entry = match find_setting(target, action, name) {
        Ok(entry) => entry,
        Err(reply) => return Outcome::reply(reply),
    };
    if let Some(reason) = registry::only_the_user_sets(name) {
        return Outcome::reply(agent_door::refused(
            action,
            &format!("refused: {reason}"),
            &format!("ask the user to change \"{}\" in Settings", entry.label),
        ));
    }
    let wanted = match coerce(&entry.kind, request.value.as_ref().unwrap_or(&Value::Null)) {
        Ok(value) => value,
        Err(reason) => {
            return Outcome::reply(agent_door::failed(
                action,
                &reason,
                &format!(
                    "wincraft describe setting.set; wincraft setting get {name} shows its kind"
                ),
            ))
        }
    };
    // The custom shell runs the user's own command line, so an agent may not
    // be the one that puts it to use.
    if registry::host_setting(name) == Some("terminal_shell") && wanted == json!(shell::CUSTOM) {
        return Outcome::reply(agent_door::refused(
            action,
            "refused: only the user chooses a custom command as the terminal shell",
            "the other shells can be set: wincraft setting get wincraft.terminal_shell lists them",
        ));
    }
    if let Some(problem) = address_problem(name, &wanted) {
        return Outcome::reply(agent_door::failed(
            action,
            problem,
            "write a whole address, such as https://example.com/?q={query}",
        ));
    }
    let from = target.setting(name).unwrap_or(Value::Null);
    if same_value(&from, &wanted) {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let changes = vec![Change::new(
        "setting",
        name,
        "value",
        from.clone(),
        wanted.clone(),
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    if let Err(reason) = target.set_setting(name, wanted.clone()) {
        return Outcome::reply(agent_door::failed(
            action,
            &reason,
            "the WinCraft log says more: wincraft cmd run wincraft.log-file",
        ));
    }
    let now = target.setting(name).unwrap_or(Value::Null);
    let verify = Verify {
        passed: same_value(&now, &wanted),
        checks: 1,
    };
    let label = app().list_words(&entry.label);
    let thing = format!("{}: {label}", owner_name(target, name));
    let what = match shown(&changes[0], &wanted) {
        Some(value) => format!("set {thing} to {value}"),
        None => format!("changed {thing}"),
    };
    let mut outcome = finish(
        action,
        changes,
        verify,
        what,
        Some(Undo::Setting {
            name: name.to_string(),
            from,
        }),
    );
    let mut plugins = target.plugins().into_iter();
    let off = plugins.find(|plugin| plugin.id == owner_of(name) && plugin.on);
    if let Some(other) = off.and_then(|plugin| plugin.list_off) {
        outcome.reply["note"] = json!(format!(
            "saved, but the chat list is off in {}; {} has its own: {} setting set {name}",
            app().name,
            other.name,
            other.id
        ));
    }
    outcome
}

/// Why an address of the palette is not taken. The General page saves such a
/// text while the user types and warns under it; an agent's is whole at
/// once. Empty is the built-in website.
fn address_problem(name: &str, value: &Value) -> Option<&'static str> {
    let address = matches!(
        registry::host_setting(name),
        Some("web_url" | "ask_ai_custom")
    );
    let text = value.as_str().unwrap_or_default();
    (address && !text.is_empty() && !web::is_http(text))
        .then_some("the address must start with https:// or http://")
}

/// Words in a button's key or label that mark it as a deletion, a reset
/// or a link to another program's files. A button declares no risk, so
/// the door judges it by these words and refuses the match as High.
const RISKY_BUTTON_WORDS: [&str; 5] = ["reset", "clear", "delete", "forget", "connect"];

/// Why the door does not press this button, if it does not.
pub(super) fn button_refusal(entry: &SettingEntry) -> Option<(&'static str, String)> {
    let text = format!("{} {}", entry.full_name, entry.label).to_lowercase();
    let button = match entry.kind {
        FieldKind::Button(label) => label.to_lowercase(),
        _ => String::new(),
    };
    let risky = RISKY_BUTTON_WORDS
        .iter()
        .any(|word| text.contains(word) || button.contains(word));
    risky.then(|| {
        (
            HIGH_RISK,
            "this button deletes, resets or connects something; ask the user to press it in Settings"
                .to_string(),
        )
    })
}

pub(super) fn setting_press(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "setting.press";
    let name = request.target.as_str();
    let entry = match find_setting(target, action, name) {
        Ok(entry) => entry,
        Err(reply) => return Outcome::reply(reply),
    };
    if !matches!(entry.kind, FieldKind::Button(_)) {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("{name} is not a button"),
            &format!("wincraft setting set {name} <value> changes it"),
        ));
    }
    if let Some((message, hint)) = button_refusal(&entry) {
        return Outcome::reply(agent_door::refused(action, message, &hint));
    }
    let (owner, key) = name.split_once('.').unwrap_or((name, ""));
    if let Some(plugin) = target.plugins().into_iter().find(|p| p.id == owner) {
        if let Some((message, hint)) = plugin.stopped("press it again") {
            return Outcome::reply(agent_door::failed(action, &message, &hint));
        }
    }
    let changes = vec![Change::new(
        "button",
        name,
        "press",
        Value::Null,
        json!("press"),
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    // A button of the app itself has what it clears as its value.
    let undo = registry::host_setting(name)
        .and_then(|_| target.setting(name))
        .map(|from| Undo::Setting {
            name: name.to_string(),
            from,
        });
    target.press_button(owner, key);
    // A press has no value to read back; it was sent, and that is all.
    let verify = Verify {
        passed: true,
        checks: 0,
    };
    finish(
        action,
        changes,
        verify,
        format!("pressed {} in {}", entry.label, owner_name(target, name)),
        undo,
    )
}
