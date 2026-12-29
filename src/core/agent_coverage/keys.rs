//! Every hotkey and tray item of the plugins has an entry here. The agent
//! door can give a hotkey other keys, but it cannot press it, and the tray
//! menu it does not reach at all. So each needs a command that does the
//! same, a gap, or a reason.

use super::enums::{check_at, At, LOOKS};
use crate::plugins::load_active_plugins;

/// By `<plugin>.<action>`.
const HOTKEYS: [(&str, At); 25] = [
    ("bitwarden.search", At::No("opens the palette at bw")),
    ("fleet.open", At::No(LOOKS)),
    ("fleet.mini", At::Row("chats.mini-mode")),
    (
        "fleet.token_mark",
        At::Commands(&["fleet.toggle-token-mark"]),
    ),
    (
        "fleet.token_counts",
        At::Commands(&["fleet.switch-token-counts"]),
    ),
    ("fleet.one_line", At::Settings(&["fleet.one_line"])),
    (
        "fleet.open_waiting",
        At::Commands(&["fleet.open-waiting-chat"]),
    ),
    (
        "fleet.answer_on_card",
        At::Commands(&["fleet.answer-on-card"]),
    ),
    ("fleet.switch", At::No(LOOKS)),
    ("layout_keeper.restore_now", At::Row("layout.restore")),
    ("layout_keeper.save_now", At::Row("layout.save")),
    ("layout_keeper.move_left", At::Row("windows.order")),
    ("layout_keeper.move_right", At::Row("windows.order")),
    ("quick_jump.jump", At::Row("pins.jump")),
    ("quick_jump.pin", At::Row("pins.put")),
    ("screen_dimmer.toggle_monitor_1", At::Row("monitors.cover")),
    ("screen_dimmer.toggle_monitor_2", At::Row("monitors.cover")),
    ("screen_dimmer.toggle_monitor_3", At::Row("monitors.cover")),
    ("screen_dimmer.off_monitor_1", At::Row("monitors.turn-off")),
    ("screen_dimmer.off_monitor_2", At::Row("monitors.turn-off")),
    ("screen_dimmer.off_monitor_3", At::Row("monitors.turn-off")),
    ("screen_dimmer.wake_all", At::Row("monitors.wake")),
    ("shortcut_detector.open_window", At::No(LOOKS)),
    ("window_deck.arrange", At::No(LOOKS)),
    ("window_namer.rename_active", At::Row("windows.rename")),
];

/// By plugin and label: a tray item has no name.
const TRAY: [(&str, &str, At); 8] = [
    ("fleet", "WinCraft Chats", At::No(LOOKS)),
    ("layout_keeper", "Restore layout", At::Row("layout.restore")),
    (
        "quick_actions",
        "Keep awake",
        At::Commands(&["quick_actions.toggle-keep-awake"]),
    ),
    ("quick_jump", "Open quick access", At::No(LOOKS)),
    (
        "screen_dimmer",
        "Wake all monitors",
        At::Row("monitors.wake"),
    ),
    ("shortcut_detector", "Shortcut manager", At::No(LOOKS)),
    ("window_deck", "WindowDeck: Open", At::No(LOOKS)),
    (
        "window_deck",
        "WindowDeck on taskbar hover",
        At::Commands(&["window_deck.toggle-hover-strip"]),
    ),
];

#[test]
fn every_hotkey_has_a_command_a_gap_or_a_reason() {
    for (name, at) in HOTKEYS {
        check_at(name, at);
    }
    let plugins = load_active_plugins();
    let declared: Vec<String> = plugins
        .iter()
        .flat_map(|plugin| {
            let id = plugin.metadata().id;
            let actions = plugin.hotkey_actions().into_iter();
            actions.map(move |action| format!("{id}.{}", action.name))
        })
        .collect();
    let known = |name: &str| HOTKEYS.iter().any(|(known, _)| *known == name);
    let new: Vec<_> = declared.iter().filter(|name| !known(name)).collect();
    assert!(
        new.is_empty(),
        "an agent cannot press these hotkeys; give each an entry in \
         core/agent_coverage/keys.rs: {new:?}"
    );
    // The dimmer declares one hotkey for each monitor of this PC.
    let gone: Vec<_> = HOTKEYS
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| !name.contains("_monitor_") && !declared.iter().any(|one| one == name))
        .collect();
    assert!(gone.is_empty(), "no longer a hotkey: {gone:?}");
}

#[test]
fn every_tray_item_has_a_command_a_gap_or_a_reason() {
    for (plugin, label, at) in TRAY {
        check_at(&format!("{plugin}: {label}"), at);
    }
    let mut declared = Vec::new();
    for plugin in load_active_plugins() {
        let id = plugin.metadata().id;
        let actions = plugin.tray_actions().into_iter();
        declared.extend(actions.map(|action| (id, action.label.to_string())));
        let toggles = plugin.tray_toggles().into_iter();
        declared.extend(toggles.map(|toggle| (id, toggle.label.into_owned())));
    }
    let mut known: Vec<_> = TRAY
        .iter()
        .map(|(plugin, label, _)| (*plugin, label.to_string()))
        .collect();
    declared.sort();
    known.sort();
    assert_eq!(
        declared, known,
        "the tray items of the plugins (left) and TRAY in core/agent_coverage/keys.rs differ"
    );
}
