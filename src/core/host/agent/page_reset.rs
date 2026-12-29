//! The door's `setting reset <plugin>`: what Reset to defaults does on a
//! plugin's settings page. The reply names every setting and hotkey that
//! changes, also those the page does not show, and Undo puts back exactly
//! these.

use std::collections::BTreeSet;

use super::hotkey_reset::default_refusal;
use super::settings::same_value;
use super::*;
use crate::core::config::PluginConfig;
use crate::core::shortcuts::same_text;

/// What a reset of a plugin's page does.
pub(in crate::core::host) struct ResetPlan {
    pub now: PluginConfig,
    pub defaults: PluginConfig,
    /// What it would throw away for good.
    pub loses: Option<&'static str>,
}

/// Settings and hotkeys of one plugin's file; None for one that the file
/// does not have.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::core::host) struct PageParts {
    pub settings: Vec<(String, Option<Value>)>,
    pub hotkeys: Vec<(String, Option<String>)>,
}

/// The settings and hotkeys that differ, as they are in `from`.
fn differences(from: &PluginConfig, to: &PluginConfig) -> PageParts {
    let setting = |config: &PluginConfig, key: &str| config.settings.get(key).cloned();
    let names = |config: &PluginConfig| -> Vec<String> {
        let settings = config.settings.as_object();
        settings
            .into_iter()
            .flat_map(|map| map.keys().cloned())
            .collect()
    };
    let keys: BTreeSet<String> = names(from).into_iter().chain(names(to)).collect();
    let actions: BTreeSet<&String> = from.hotkeys.keys().chain(to.hotkeys.keys()).collect();
    let text = |config: &PluginConfig, action: &str| {
        config.hotkeys.get(action).cloned().unwrap_or_default()
    };
    PageParts {
        settings: keys
            .into_iter()
            .filter(|key| match (setting(from, key), setting(to, key)) {
                (Some(a), Some(b)) => !same_value(&a, &b),
                (a, b) => a != b,
            })
            .map(|key| {
                let value = setting(from, &key);
                (key, value)
            })
            .collect(),
        hotkeys: actions
            .into_iter()
            .filter(|action| !same_text(&text(from, action), &text(to, action)))
            .map(|action| (action.clone(), from.hotkeys.get(action).cloned()))
            .collect(),
    }
}

fn changes_of(plugin: &str, was: &PageParts, to: &PluginConfig) -> Vec<Change> {
    let settings = was.settings.iter().map(|(key, value)| {
        Change::new(
            "setting",
            &format!("{plugin}.{key}"),
            "value",
            json!(value),
            json!(to.settings.get(key)),
        )
    });
    let hotkeys = was.hotkeys.iter().map(|(action, keys)| {
        Change::new(
            "hotkey",
            &format!("{plugin}.{action}"),
            "keys",
            json!(keys),
            json!(to.hotkeys.get(action)),
        )
    });
    settings.chain(hotkeys).collect()
}

pub(super) fn setting_reset(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "setting.reset";
    let id = request.target.as_str();
    let Some(plan) = target.reset_plan(id) else {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("no page of settings \"{id}\" with Reset to defaults"),
            &app().either(
                "it takes a plugin's id: wincraft plugin list shows them",
                "wincraft setting reset wincraft",
            ),
        ));
    };
    let was = differences(&plan.now, &plan.defaults);
    let changes = changes_of(id, &was, &plan.defaults);
    if changes.is_empty() {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    if let Some(loses) = plan.loses {
        return Outcome::reply(agent_door::refused(
            action,
            &format!("refused: the reset would throw away {loses}"),
            "Undo could not bring that back; change single settings with wincraft setting set",
        ));
    }
    if let Some((message, hint)) = keys_refusal(target, id, &was, request) {
        return Outcome::reply(agent_door::refused(action, &message, &hint));
    }
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let count = changes.len();
    target.reset_page(id);
    let passed = target.reset_plan(id).is_some_and(|now| {
        let left = differences(&now.now, &plan.defaults);
        left == PageParts::default()
    });
    let name = settings::owner_name(target, id);
    let what = match count {
        1 => format!("set 1 setting of {name} back to its default"),
        _ => format!("set {count} settings of {name} back to their defaults"),
    };
    let verify = Verify {
        passed,
        checks: count as u32,
    };
    let undo = Undo::Page {
        id: id.to_string(),
        was,
    };
    finish(action, changes, verify, what, Some(undo))
}

/// The page's own hotkeys all let go of their keys, so only the others
/// count.
fn keys_refusal(
    target: &dyn Target,
    id: &str,
    was: &PageParts,
    request: &Request,
) -> Option<(String, String)> {
    let page = target.hotkeys_page();
    let changes = |row: &HotkeyRow| {
        let action = row
            .action
            .strip_prefix(id)
            .and_then(|a| a.strip_prefix('.'));
        action.is_some_and(|action| was.hotkeys.iter().any(|(name, _)| name == action))
    };
    page.iter().filter(|row| changes(row)).find_map(|row| {
        let others = page.iter().filter(|other| !changes(other));
        default_refusal(target, row, others, request)
    })
}

#[cfg(test)]
#[path = "page_reset_tests.rs"]
mod tests;
