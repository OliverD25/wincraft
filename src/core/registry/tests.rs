use std::collections::BTreeSet;

use super::*;
use crate::core::ui_bridge::HostCommand;
use crate::plugins::load_active_plugins;

fn is_slug(text: &str) -> bool {
    !text.is_empty()
        && text.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

#[test]
fn every_name_is_a_slug_and_every_full_name_is_unique() {
    let plugins = load_active_plugins();
    let mut seen = BTreeSet::new();
    for entry in commands(&plugins) {
        let (owner, name) = entry.full_name.split_once('.').expect("owner.name");
        assert!(is_slug(name), "{} is not a slug", entry.full_name);
        assert!(
            !owner.is_empty()
                && owner
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{}",
            entry.full_name
        );
        assert!(
            seen.insert(entry.full_name.clone()),
            "{} twice",
            entry.full_name
        );
        assert!(!entry.label.is_empty(), "{} has no label", entry.full_name);
    }
}

#[test]
fn a_command_that_asks_for_a_second_enter_is_high_risk() {
    for plugin in load_active_plugins() {
        for command in plugin.palette_commands() {
            if !command.confirm.is_empty() {
                assert_eq!(
                    command.risk,
                    Risk::High,
                    "{}.{} asks for confirmation",
                    plugin.metadata().id,
                    command.name
                );
            }
        }
    }
    assert_eq!(HostCommand::DetailedLogDelete.risk(), Risk::High);
    assert_eq!(HostCommand::Exit.risk(), Risk::High);
}

#[test]
fn every_plugin_is_listed_with_a_switch() {
    let plugins = load_active_plugins();
    let all = commands(&plugins);
    for plugin in &plugins {
        let id = plugin.metadata().id;
        assert!(
            all.iter()
                .any(|entry| entry.full_name == format!("{id}.turn-on-off")),
            "{id} has no on/off command"
        );
    }
}

#[test]
fn plugin_commands_point_at_their_own_plugin() {
    let plugins = load_active_plugins();
    for entry in commands(&plugins) {
        if let CommandId::Plugin { index, kind, .. } = entry.id {
            assert_eq!(kind, ActionKind::Palette);
            let id = plugins[index].metadata().id;
            assert!(entry.full_name.starts_with(&format!("{id}.")));
        }
    }
}

#[test]
fn host_command_names_are_slugs_and_unique() {
    let mut names = BTreeSet::new();
    for (command, label) in HOST_COMMANDS {
        assert!(is_slug(command.name()), "{}", command.name());
        assert!(names.insert(command.name()), "{} twice", command.name());
        assert!(!label.is_empty());
    }
    assert_eq!(HostCommand::TogglePlugin(0).name(), "turn-on-off");
}

#[test]
fn hotkey_action_names_are_filled_and_unique_per_plugin() {
    for plugin in load_active_plugins() {
        let mut names = BTreeSet::new();
        for action in plugin.hotkey_actions() {
            let at = format!("{}.{}", plugin.metadata().id, action.name);
            assert!(!action.name.is_empty(), "{at}");
            assert!(names.insert(action.name), "{at} twice");
        }
    }
}

#[test]
fn settings_are_listed_as_plugin_dot_key() {
    let plugins = load_active_plugins();
    let all = settings(&plugins);
    assert!(!all.is_empty());
    let mut seen = BTreeSet::new();
    for entry in &all {
        assert!(entry.full_name.contains('.'), "{}", entry.full_name);
        assert!(!entry.label.is_empty(), "{}", entry.full_name);
        assert!(
            seen.insert(entry.full_name.clone()),
            "{} twice",
            entry.full_name
        );
    }
}
