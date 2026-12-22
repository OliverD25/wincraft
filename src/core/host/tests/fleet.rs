//! The host as Fleet: an app that is one plugin, with no palette, no store
//! and one tray icon. The deck is never started here, only looked at.

use super::*;
use crate::core::app::tests::as_app;
use crate::plugins::load_active_plugins;
use crate::ui::settings::texts_of;

/// Runs `work` on the host of Fleet, with the real deck marked as on.
fn in_fleet(name: &str, work: impl FnOnce(Host, Receiver<UiCommand>)) {
    as_app(&crate::FLEET, || {
        let data = Scratch::new(name);
        let keyboard = FakeKeys::default();
        let (mut host, ui) = test_host(Vec::new(), &keyboard, &data);
        host.plugins = boxed_set(load_active_plugins(), &keyboard, &data);
        host.plugins.slots[0].enabled = true;
        work(host, ui);
    });
}

fn labels(items: Vec<MenuItem>) -> Vec<String> {
    items
        .into_iter()
        .map(|item| match item {
            MenuItem::Entry { label, .. } => label,
            MenuItem::Separator => "-".to_string(),
        })
        .collect()
}

#[test]
fn its_settings_never_speak_of_plugins_the_palette_a_store_or_wincraft() {
    in_fleet("fleet-pages", |host, _ui| {
        let snapshot = host.snapshot();
        for (page, expected) in [
            (Page::General, "Start with Windows"),
            (Page::Themes, "Themes"),
            (Page::Plugins, "Stay on top"),
            (Page::Shortcuts, "Open Fleet"),
            (Page::About, "Check for updates"),
        ] {
            let texts = texts_of(page, "", &snapshot);
            assert!(
                texts.iter().any(|text| text.contains(expected)),
                "{page:?} has no {expected:?}: {texts:#?}"
            );
            for nav in ["General", "Themes", "Chats", "Hotkeys", "About"] {
                assert!(texts.iter().any(|text| text == nav), "no {nav} in the menu");
            }
            for text in &texts {
                let low = text.to_lowercase();
                for word in [
                    "plugin",
                    "palette",
                    "store",
                    "wincraft",
                    "quick access",
                    "claudedeck",
                ] {
                    assert!(!low.contains(word), "{page:?}: {text:?}");
                }
            }
        }
    });
}

#[test]
fn its_settings_search_finds_only_what_it_has() {
    in_fleet("fleet-search", |host, _ui| {
        let snapshot = host.snapshot();
        let found = texts_of(Page::General, "tray", &snapshot);
        assert!(
            found.iter().any(|text| text.contains("tray")),
            "the deck's settings are found: {found:#?}"
        );
        for gone in ["palette", "store", "live in the tray"] {
            let found = texts_of(Page::General, gone, &snapshot);
            assert!(
                !found
                    .iter()
                    .any(|text| text != gone && text.to_lowercase() == gone),
                "{found:#?}"
            );
        }
    });
}

#[test]
fn its_one_icon_has_the_decks_menu_and_the_hosts_entries() {
    in_fleet("fleet-tray", |host, _ui| {
        let own = host.plugins.slots[0].plugin.own_tray_menu();
        let ids = |items: &[MenuItem]| -> Vec<u32> {
            items
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Entry { id, .. } => Some(*id),
                    MenuItem::Separator => None,
                })
                .collect()
        };
        assert!(ids(&own).iter().all(|id| view::host_choice(*id).is_none()));
        let menu = view::only_icon_menu(own, None);
        let host_ids: Vec<u32> = ids(&menu)
            .into_iter()
            .filter_map(view::host_choice)
            .collect();
        assert_eq!(host_ids, [MENU_SETTINGS, MENU_CHECK, MENU_QUIT]);
        assert_eq!(
            labels(menu),
            [
                "Show Fleet",
                "Mini mode",
                "-",
                "Quick settings\u{2026}",
                "-",
                "Settings\u{2026}",
                "Check for updates",
                "-",
                "Quit Fleet",
            ]
        );
        assert!(labels(view::only_icon_menu(Vec::new(), Some("v0.2.0")))
            .contains(&"Update to v0.2.0".to_string()));
    });
}

#[test]
fn its_deck_cannot_be_turned_off() {
    in_fleet("fleet-on", |mut host, ui| {
        let off = PluginConfig {
            enabled: false,
            ..PluginConfig::default()
        };
        host.plugins.configs.insert("claude_deck".to_string(), off);
        assert_eq!(host.plugins.wanted(), [0], "a saved off is not followed");
        host.handle_request(HostRequest::SetPluginEnabled {
            id: "claude_deck".to_string(),
            enabled: false,
        });
        assert!(host.plugins.slots[0].enabled);
        assert!(snapshots(&ui).is_empty(), "nothing changed");
    });
}

#[test]
fn its_commands_are_the_ones_it_can_run() {
    in_fleet("fleet-commands", |host, _ui| {
        let commands = host.commands();
        assert!(commands.iter().any(|entry| entry.label == "Open settings"));
        assert!(commands.iter().any(|entry| entry.label == "Quit Fleet"));
        for entry in commands {
            assert!(!entry.list, "{} needs the palette", entry.label);
            let low = entry.label.to_lowercase();
            for word in ["turn ", "palette", "store", "layout", "wincraft"] {
                assert!(!low.contains(word), "{}", entry.label);
            }
        }
        assert!(host
            .shortcut_infos(&host.commands())
            .iter()
            .all(|info| info.id != "fleet.palette"));
        let infos = host.shortcut_infos(&host.commands());
        for asks in host.commands().iter().filter(|c| !c.confirm.is_empty()) {
            assert!(
                infos.iter().all(|info| info.label != asks.label),
                "{} asks in the palette",
                asks.label
            );
        }
    });
}

/// After "Copy from WinCraft" the files are new; the host takes the theme,
/// the hotkeys and the settings from them without a restart of the deck.
#[test]
fn it_goes_on_with_the_files_a_copy_put_in_place() {
    let data = Scratch::new("copied-files");
    let (log, keyboard) = (diary(), FakeKeys::default());
    let (mut host, ui) = test_host(
        vec![fake("claude_deck", "Fleet", "Win+Alt+F1", &log)],
        &keyboard,
        &data,
    );
    read(&log);
    let write = |name: &str, text: &str| {
        config::write_atomic(&data.0.join(name), text).unwrap();
    };
    write(
        "plugins/claude_deck.json",
        r#"{"hotkeys": {"go": "Win+Alt+F9"}, "settings": {"level": 7}}"#,
    );
    write(
        "config.json",
        r#"{"start_with_windows": true, "theme": "paper"}"#,
    );
    host.take_replaced_files("claude_deck");
    assert_eq!(read(&log), [r#"settings claude_deck {"level":7}"#]);
    assert_eq!(keyboard.held(), ["Win+Alt+F9"]);
    assert_eq!(host.config.theme, config::ThemeName::Paper);
    assert!(!host.config.start_with_windows, "only what a copy brings");
    assert!(data.saved("claude_deck").enabled);
    assert!(ui
        .try_iter()
        .any(|command| matches!(command, UiCommand::ThemeChanged)));
}
