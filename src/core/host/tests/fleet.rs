//! The host as Fleet: an app that is one plugin, with no palette, no store
//! and one tray icon. The deck is never started here, only looked at.

use super::*;
use crate::core::app::tests::as_app;
use crate::plugins::load_active_plugins;
use crate::search::providers::commands::Commands;
use crate::search::{Query, SearchProvider};
use crate::ui::settings::{texts_of, texts_of_plugin};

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

#[test]
fn its_news_go_to_a_running_wincraft_that_knows_of_them() {
    use super::both_apps::Fake;
    const OWN: &str = "Fleet 99.0.0 is available. Click here to update.";
    for (wincraft, left) in [
        (None, false),
        (Some("0.35.2"), false),
        (Some("0.36.0"), true),
    ] {
        in_fleet("fleet-news", |mut host, _ui| {
            let fake = Fake::default();
            fake.0.borrow_mut().wincraft = wincraft.map(str::to_string);
            host.all.world = Box::new(fake.clone());
            host.checked(Ok(Checked::Newer(release("v99.0.0"))));
            let said = crate::core::host::update_all::SAID.with_borrow_mut(std::mem::take);
            if left {
                assert_eq!(fake.did(), ["tell WinCraft"]);
                assert!(said.is_empty(), "{said:?}");
            } else {
                assert!(fake.did().is_empty());
                assert_eq!(said, [OWN], "{wincraft:?}");
            }
        });
    }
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

/// The app list alone was over a second of work at each start, for a palette
/// that is not there.
#[test]
fn it_searches_no_apps_files_or_windows() {
    in_fleet("fleet-router", |host, _ui| {
        let router = host.search_router();
        for source in ["commands", "settings", "apps", "windows", "files", "web"] {
            assert_eq!(router.provider_name(source), None, "{source}");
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
                "Inbox",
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
        host.plugins.configs.insert("fleet".to_string(), off);
        assert_eq!(host.plugins.wanted(), [0], "a saved off is not followed");
        host.handle_request(HostRequest::SetPluginEnabled {
            id: "fleet".to_string(),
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
        vec![fake("fleet", "Fleet", "Win+Alt+F1", &log)],
        &keyboard,
        &data,
    );
    read(&log);
    let write = |name: &str, text: &str| {
        config::write_atomic(&data.0.join(name), text).unwrap();
    };
    write(
        "plugins/fleet.json",
        r#"{"hotkeys": {"go": "Win+Alt+F9"}, "settings": {"level": 7}}"#,
    );
    write(
        "config.json",
        r#"{"start_with_windows": true, "theme": "paper"}"#,
    );
    host.take_replaced_files("fleet");
    assert_eq!(read(&log), [r#"settings fleet {"level":7}"#]);
    assert_eq!(keyboard.held(), ["Win+Alt+F9"]);
    assert_eq!(host.config.theme, config::ThemeName::Paper);
    assert!(!host.config.start_with_windows, "only what a copy brings");
    assert!(data.saved("fleet").enabled);
    assert!(ui
        .try_iter()
        .any(|command| matches!(command, UiCommand::ThemeChanged)));
}

/// The app and its one tool are both called `fleet`: the door must still
/// tell the app's own names from the tool's.
#[test]
fn an_agent_reaches_the_tools_settings_and_the_apps_own() {
    use crate::core::host::agent::Target;
    use serde_json::json;
    use std::collections::BTreeSet;
    in_fleet("fleet-names", |mut host, _ui| {
        let settings = host.settings();
        let mut names = BTreeSet::new();
        for name in settings.iter().map(|entry| &entry.full_name) {
            assert!(names.insert(name.clone()), "two settings are called {name}");
        }
        for name in Target::commands(&host)
            .into_iter()
            .map(|entry| entry.full_name)
        {
            assert!(names.insert(name.clone()), "two things are called {name}");
        }
        assert!(host.setting("fleet.mode").is_some(), "the app's own");
        assert_eq!(host.setting("fleet.stay_on_top"), Some(json!(true)));
        Target::set_setting(&mut host, "fleet.stay_on_top", json!(false)).unwrap();
        assert_eq!(host.setting("fleet.stay_on_top"), Some(json!(false)));
        assert!(Target::set_setting(&mut host, "fleet.agent_door", json!(false)).is_err());
    });
}

/// What WinCraft says about the Fleet app itself. Everything else in it that
/// says "Fleet" would give its own list the name of that app.
const ABOUT_THE_APP: [&str; 8] = [
    "Update Fleet",
    "Fleet checks now and installs a newer version at once",
    "Open the Fleet app",
    "Install the Fleet app",
    "Opens Fleet, the chat list as an app of its own. The list in WinCraft closes while it runs.",
    "Downloads Fleet, the chat list as an app of its own, and starts it. The list in WinCraft closes while it runs.",
    crate::core::registry::CHAT_LIST_HELP,
    "It is in the app Fleet now;",
];

#[test]
fn wincrafts_own_list_never_calls_itself_fleet() {
    let data = Scratch::new("wincraft-chats-name");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = test_host(Vec::new(), &keyboard, &data);
    host.plugins = boxed_set(load_active_plugins(), &keyboard, &data);
    let at = host.plugins.index_of("fleet").unwrap();
    host.plugins.slots[at].enabled = true;
    let mut snapshot = host.snapshot();
    // The readme tells about the app too; its own test is below.
    snapshot.plugins[at].readme.clear();
    let mut texts = texts_of_plugin("fleet", &snapshot);
    for expected in ["WinCraft Chats", "Stay on top", "Open WinCraft Chats"] {
        assert!(
            texts.iter().any(|text| text.contains(expected)),
            "{expected}: {texts:#?}"
        );
    }
    for page in [Page::Plugins, Page::Shortcuts, Page::General] {
        texts.extend(texts_of(page, "", &snapshot));
    }
    for entry in host.commands() {
        texts.extend([entry.group, entry.label]);
        texts.extend(
            entry
                .subtitle
                .into_iter()
                .chain([entry.hint, entry.confirm]),
        );
    }
    let deck = host.plugins.slots[at].plugin.as_ref();
    texts.extend(labels(deck.own_tray_menu()));
    texts.extend(deck.tray_actions().iter().map(|one| one.label.to_string()));
    texts.extend(deck.dynamic_fields().into_iter().map(|field| field.help));
    for provider in deck.search_providers() {
        texts.extend(
            [
                provider.name(),
                provider.description(),
                provider.placeholder(),
            ]
            .map(String::from),
        );
    }
    for text in texts {
        let mut left = text.clone();
        for allowed in ABOUT_THE_APP {
            left = left.replace(allowed, "");
        }
        assert!(!left.contains("Fleet"), "{text:?}");
    }
}

#[test]
fn the_readme_says_fleet_only_about_the_app() {
    let readme = include_str!("../../../plugins/fleet/README.md").replace("\r\n", "\n");
    for part in readme.split("\n## ") {
        let title = part.lines().next().unwrap_or_default();
        if title.contains("the Fleet app") || title == "# WinCraft Chats" {
            continue;
        }
        let part = part
            .replace("the Fleet app", "")
            .replace("`WinCraft.Fleet`", "");
        assert!(!part.contains("Fleet"), "{title}");
    }
}

#[test]
fn wincrafts_list_is_still_found_by_the_names_it_had() {
    let data = Scratch::new("wincraft-chats-search");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = test_host(Vec::new(), &keyboard, &data);
    host.plugins = boxed_set(load_active_plugins(), &keyboard, &data);
    let snapshot = host.snapshot();
    for name in ["fleet", "claudedeck", "deck", "wincraft chats"] {
        let context = crate::search::Context {
            commands: &snapshot.commands,
            ..crate::search::test_context()
        };
        let query = Query {
            text: name.to_string(),
            prefix: Some("!".to_string()),
            limit: 100,
        };
        let titles: Vec<String> = Commands
            .query(&query, &context)
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert!(
            titles.iter().any(|title| title == "Open WinCraft Chats"),
            "{name}: {titles:?}"
        );
        let texts = texts_of(Page::General, name, &snapshot);
        assert!(
            texts.iter().any(|text| text.starts_with("WinCraft Chats")),
            "{name}: {texts:#?}"
        );
    }
}
