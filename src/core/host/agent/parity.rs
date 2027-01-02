//! Every command, setting, hotkey and CLI verb has a door. These tests run
//! the door's `dispatch` against the real plugins, so a plugin that adds a
//! command or a settings field is checked at once; when one fails, the
//! message says which name has no door and what to add.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::settings::button_refusal;
use super::*;
use crate::core::agent_cli::{self, Cli};
use crate::core::agent_describe::{self, VERBS};
use crate::core::agent_door::{exit_of, Exit};
use crate::core::registry;
use crate::core::traits::WinCraftPlugin;
use crate::plugins::load_active_plugins;

/// The real plugins, all on, behind the door's `Target`.
struct Real {
    plugins: Vec<Box<dyn WinCraftPlugin>>,
}

impl Target for Real {
    fn door_on(&self) -> bool {
        true
    }
    fn commands(&self) -> Vec<CommandEntry> {
        registry::commands(&self.plugins)
    }
    fn plugins(&self) -> Vec<PluginRow> {
        self.plugins
            .iter()
            .map(|plugin| PluginRow {
                id: plugin.metadata().id.to_string(),
                name: plugin.metadata().name.to_string(),
                on: true,
                run_by: None,
                list_off: None,
            })
            .collect()
    }
    fn settings(&self) -> Vec<SettingEntry> {
        let mut all = registry::host_settings();
        all.extend(registry::settings(&self.plugins));
        all
    }
    fn settings_index(&self) -> Vec<crate::core::settings_index::Entry> {
        crate::core::settings_index::build(&self.infos(), &[])
    }
    fn setting(&self, _name: &str) -> Option<Value> {
        None
    }
    fn set_setting(&mut self, _name: &str, _value: Value) -> Result<(), String> {
        Ok(())
    }
    fn press_button(&mut self, _plugin: &str, _key: &str) {}
    fn hotkeys(&self, owner: &str) -> Option<Vec<HotkeyRow>> {
        let row = |action: &str, label: &str| HotkeyRow {
            action: action.to_string(),
            label: label.to_string(),
            keys: String::new(),
            default: String::new(),
            registered: true,
        };
        if owner == "wincraft" {
            return Some(vec![row("palette", "Open the palette")]);
        }
        let plugin = self
            .plugins
            .iter()
            .find(|plugin| plugin.metadata().id == owner)?;
        Some(
            plugin
                .hotkey_actions()
                .into_iter()
                .map(|action| row(action.name, action.label))
                .collect(),
        )
    }
    fn set_hotkey(&mut self, _plugin: &str, _action: &str, _keys: &str) {}
    fn hotkeys_page(&self) -> Vec<HotkeyRow> {
        Vec::new()
    }
    fn set_hotkeys(&mut self, _changes: Vec<ShortcutChange>) {}
    fn hotkey_holder(&self, _keys: &str) -> Option<String> {
        None
    }
    fn set_plugin_on(&mut self, _id: &str, _on: bool) {}
    fn run(&mut self, _id: CommandId) {}
}

impl Real {
    /// The plugins as the Settings window gets them, with every field and
    /// hotkey they declare.
    fn infos(&self) -> Vec<crate::core::ui_bridge::PluginInfo> {
        self.plugins
            .iter()
            .map(|plugin| crate::core::ui_bridge::PluginInfo {
                id: plugin.metadata().id.to_string(),
                name: plugin.metadata().name.to_string(),
                fields: crate::core::host::view::field_infos(plugin.as_ref(), &Value::Null),
                hotkeys: plugin
                    .hotkey_actions()
                    .into_iter()
                    .map(|action| crate::core::ui_bridge::HotkeyInfo {
                        action: action.name.to_string(),
                        label: action.label.to_string(),
                        binding: String::new(),
                        default_binding: String::new(),
                        registered: true,
                    })
                    .collect(),
                ..Default::default()
            })
            .collect()
    }
}

fn real() -> Real {
    Real {
        plugins: load_active_plugins(),
    }
}

fn ask(target: &mut Real, action: &str, name: &str, value: Option<Value>) -> Value {
    dispatch(
        target,
        &Request {
            action: action.to_string(),
            target: name.to_string(),
            value,
            dry_run: true,
            actor: "parity".to_string(),
            verdict: None,
            verdicts: Default::default(),
            chat_name: None,
            session: None,
        },
    )
    .reply
}

fn sample(kind: &FieldKind) -> Value {
    match kind {
        FieldKind::Toggle => json!("on"),
        FieldKind::Slider { min, .. } | FieldKind::Number { min, .. } => json!(min.to_string()),
        FieldKind::Choice(options) => json!(options[0]),
        _ => json!("https://x.test/{query}"),
    }
}

#[test]
fn every_command_is_listed_by_describe_and_reaches_the_door() {
    let mut target = real();
    let overview = agent_describe::overview(&target.plugins).to_string();
    for entry in registry::commands(&target.plugins) {
        let name = &entry.full_name;
        assert!(
            overview.contains(&format!("\"{name}\"")),
            "{name} is missing from `wincraft describe`"
        );
        assert!(
            agent_describe::details(&target.plugins, name).is_some(),
            "`wincraft describe {name}` has nothing to say"
        );
        let reply = ask(&mut target, "cmd.run", name, None);
        let refused = exit_of(&reply) == Exit::Refused;
        // A refusal needs one of the documented rules; anything else must run.
        let documented = entry.risk == Risk::High || entry.list || name.starts_with("bitwarden.");
        assert_eq!(
            refused,
            command_refusal(&entry).is_some(),
            "{name}: the door's answer and `command_refusal` disagree: {reply}"
        );
        assert!(
            !refused || documented,
            "{name} is refused by no documented rule: {reply}"
        );
        assert!(
            refused || reply["ok"] == true,
            "{name} has no door: {reply}. Palette commands run through `cmd run` \
             automatically; check its plugin's palette_commands"
        );
    }
}

#[test]
fn every_setting_field_can_be_read_and_changed_or_pressed() {
    let mut target = real();
    for entry in target.settings() {
        let name = &entry.full_name;
        let got = ask(&mut target, "setting.get", name, None);
        assert_eq!(got["ok"], true, "{name} cannot be read: {got}");
        assert!(
            agent_describe::details(&target.plugins, name).is_some(),
            "`wincraft describe {name}` has nothing to say"
        );
        if matches!(entry.kind, FieldKind::Button(_)) {
            let reply = ask(&mut target, "setting.press", name, None);
            let refused = button_refusal(&entry).is_some();
            assert_eq!(
                exit_of(&reply) == Exit::Refused,
                refused,
                "{name} (a button) is not reachable by `setting press`: {reply}"
            );
            assert!(refused || reply["ok"] == true, "{name}: {reply}");
            continue;
        }
        let reply = ask(&mut target, "setting.set", name, Some(sample(&entry.kind)));
        if registry::only_the_user_sets(name).is_some() {
            assert_eq!(exit_of(&reply), Exit::Refused, "{name}: {reply}");
        } else {
            assert_eq!(
                reply["ok"], true,
                "{name} cannot be set through the door: {reply}"
            );
        }
    }
}

#[test]
fn every_hotkey_can_be_read_and_described() {
    let mut target = real();
    let mut names = vec!["wincraft.palette".to_string()];
    for plugin in &target.plugins {
        for action in plugin.hotkey_actions() {
            names.push(format!("{}.{}", plugin.metadata().id, action.name));
        }
    }
    for name in names {
        let got = ask(&mut target, "hotkey.get", &name, None);
        assert_eq!(got["ok"], true, "{name} cannot be read: {got}");
        assert!(
            agent_describe::details(&target.plugins, &name).is_some(),
            "`wincraft describe {name}` has nothing to say"
        );
    }
}

/// `target.rs` must handle every WinCraft setting by name: a new entry in
/// the registry's list with no arm there would answer "cannot be set here".
#[test]
fn every_host_setting_has_a_get_and_a_set_arm_in_the_host() {
    let source = include_str!("target.rs");
    for entry in registry::host_settings() {
        let key = entry.full_name.trim_start_matches("wincraft.").to_string();
        assert!(
            source.contains(&format!("\"{key}\" => json!")),
            "wincraft.{key} cannot be read: add a get arm in target.rs"
        );
        if registry::only_the_user_sets(&entry.full_name).is_none() {
            assert!(
                source.contains(&format!("(\"{key}\", ")),
                "wincraft.{key} cannot be set: add a set arm in target.rs"
            );
        }
    }
}

#[test]
fn describe_names_every_cli_verb_and_the_door_runs_each() {
    let verbs: BTreeSet<&str> = VERBS
        .iter()
        .map(|verb| verb.name)
        .filter(|name| {
            *name != "describe"
                && *name != "coverage"
                && !name.starts_with("path.")
                && !name.starts_with("tasks.")
                && !name.starts_with("roadmap.")
                && !name.starts_with("favorites.")
        })
        .collect();
    let actions: BTreeSet<&str> = ACTIONS.into_iter().collect();
    assert_eq!(
        verbs, actions,
        "`agent_describe::VERBS` and `agent::ACTIONS` must list the same actions"
    );
    let mut target = real();
    for verb in &VERBS {
        // "wincraft setting set <plugin>.<key> <value> [--dry-run]" typed
        // with the placeholders filled in.
        let mut words = vec!["wincraft.exe".to_string()];
        words.extend(
            verb.usage
                .split_whitespace()
                .skip(1)
                // An optional `[--flag <value>]` is left out whole.
                .scan(false, |inside, word| {
                    let skip = *inside || word.starts_with('[');
                    *inside = skip && !word.ends_with(']');
                    Some((skip, word))
                })
                .filter(|(skip, _)| !skip)
                .map(|(_, word)| word)
                .map(|word| {
                    word.replace("[.<action>]", "")
                        .replace("<plugin>.<key>", "a.b")
                        .replace("<number>", "1")
                        .replace("<place>", "C")
                        .replace("<show|hide>", "show")
                        .replace("<list|right|both>", "list")
                        .replace("<emoji>", "\u{1f980}")
                        .replace(['<', '>'], "")
                }),
        );
        let parsed = agent_cli::parse(&words)
            .unwrap_or_else(|| panic!("{}: the CLI does not take `{}`", verb.name, verb.usage))
            .unwrap_or_else(|(message, _)| {
                panic!(
                    "{}: `{}` is a usage error: {message}",
                    verb.name, verb.usage
                )
            });
        if verb.name == "describe" {
            assert!(matches!(parsed.cli, Cli::Describe { .. }));
            continue;
        }
        if verb.name == "coverage" {
            // Reads what is in the exe.
            assert!(matches!(parsed.cli, Cli::Coverage { .. }));
            continue;
        }
        if verb.name.starts_with("path.") {
            // Runs in the terminal's own process, not at the door.
            assert!(matches!(parsed.cli, Cli::Path { .. }), "{}", verb.name);
            continue;
        }
        if verb.name.starts_with("tasks.") {
            // Runs in the terminal's own process.
            let is_tasks = matches!(
                parsed.cli,
                Cli::Tasks { .. } | Cli::TaskSteps { .. } | Cli::TaskFiles { .. }
            );
            assert!(is_tasks, "{}", verb.name);
            continue;
        }
        if verb.name.starts_with("roadmap.") {
            // Reads the project's files in the terminal's own process.
            assert!(matches!(parsed.cli, Cli::Roadmap { .. }), "{}", verb.name);
            continue;
        }
        if verb.name.starts_with("favorites.") {
            // Works out the new order in the terminal; a change goes to
            // the door as `setting set`, which is checked above.
            assert!(matches!(parsed.cli, Cli::Favorites { .. }), "{}", verb.name);
            continue;
        }
        let Cli::Door(request) = parsed.cli else {
            panic!("{} does not go to the door", verb.name);
        };
        assert_eq!(request.action, verb.name, "the CLI sends another action");
        let reply = ask(&mut target, verb.name, "", None);
        assert!(
            !reply.to_string().contains("unknown action"),
            "the door does not know {}",
            verb.name
        );
    }
}

#[test]
fn every_declared_plugin_setting_and_hotkey_is_in_the_settings_index() {
    let target = real();
    let index = target.settings_index();
    let keys: BTreeSet<&str> = index.iter().map(|entry| entry.key.as_str()).collect();
    let missing: Vec<String> = registry::settings(&target.plugins)
        .into_iter()
        .map(|entry| entry.full_name)
        .chain(target.plugins.iter().flat_map(|plugin| {
            let id = plugin.metadata().id;
            plugin
                .hotkey_actions()
                .into_iter()
                .map(move |action| format!("{id}.{}", action.name))
        }))
        .filter(|name| !keys.contains(name.as_str()))
        .collect();
    assert!(missing.is_empty(), "not in the settings index: {missing:?}");
}

#[test]
fn setting_find_answers_the_best_matches_with_where_they_are() {
    let mut target = real();
    let reply = ask(&mut target, "setting.find", "dark", None);
    assert_eq!(reply["ok"], true, "{reply}");
    let matches = reply["data"]["matches"].as_array().unwrap();
    let mode = matches
        .iter()
        .find(|row| row["key"] == "wincraft.mode")
        .unwrap_or_else(|| panic!("{reply}"));
    assert_eq!(mode["where"], "Themes");
    assert_eq!(mode["kind"], "setting");
    assert!(mode["score"].is_i64());
    let scores: Vec<i64> = matches
        .iter()
        .map(|row| row["score"].as_i64().unwrap())
        .collect();
    assert!(
        scores.windows(2).all(|pair| pair[0] >= pair[1]),
        "{scores:?}"
    );

    let empty = ask(&mut target, "setting.find", "  ", None);
    assert_eq!(empty["ok"], false);
}
