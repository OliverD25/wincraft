//! "Show the chat list in WinCraft" is off by default: what is left of the
//! list, in every state of the switch and of Fleet. The deck is a made-up
//! plugin, or the real one that is only looked at. No other app is looked
//! for, started or downloaded.

use super::*;
use crate::core::registry;
use crate::plugins::load_active_plugins;
use crate::ui::settings::texts_of_plugin;
use crate::FLEET;

const OPEN_KEY: &str = "Win+Alt+F1";
const MINI_KEY: &str = "Win+Alt+F4";

fn deck(diary: &Diary) -> FakePlugin {
    let mut deck = fake("fleet", "WinCraft Chats", OPEN_KEY, diary);
    deck.actions = vec![
        (1, "open", "Open WinCraft Chats", OPEN_KEY),
        (2, "mini", "Mini mode", MINI_KEY),
    ];
    deck
}

struct Pc {
    data: Scratch,
    log: Diary,
    keyboard: FakeKeys,
}

impl Pc {
    fn new(name: &str) -> Self {
        Self {
            data: Scratch::new(name),
            log: diary(),
            keyboard: FakeKeys::default(),
        }
    }

    fn write(&self, name: &str, text: &str) {
        config::write_atomic(&self.data.0.join(name), text).unwrap();
    }

    /// A start in the order of `host::run`; the notice it shows, if any.
    fn start(&self, fleet_runs: bool) -> (Host, Option<String>) {
        let (mut host, _ui) = test_host(Vec::new(), &self.keyboard, &self.data);
        host.config = Config::load_in(&self.data.0);
        host.plugins = PluginSet::new(
            std::ptr::null_mut(),
            vec![Box::new(deck(&self.log))],
            Box::new(self.keyboard.clone()),
            self.data.0.clone(),
        );
        let had_the_list = host.had_the_list();
        host.plugins.load_configs();
        host.stand(0, &FLEET, fleet_runs);
        for index in host.plugins.wanted() {
            host.plugins.enable(index);
        }
        host.save_config();
        let notice = host.moved_notice(had_the_list);
        (host, notice)
    }

    fn quit(&self, mut host: Host) {
        host.plugins.stop_all();
        assert!(self.keyboard.held().is_empty(), "a quit frees every key");
    }

    fn held(&self) -> Vec<String> {
        self.keyboard.held()
    }
}

fn labels(host: &Host) -> Vec<String> {
    let commands = host.snapshot().commands;
    let mine = |entry: &&PaletteEntry| {
        entry.plugin.as_deref() == Some("fleet")
            || entry.id == CommandId::Host(HostCommand::OpenFleet)
    };
    let mine = commands.iter().filter(mine);
    mine.map(|entry| entry.label.clone()).collect()
}

fn tray(host: &Host) -> Vec<String> {
    let label = |item| match item {
        MenuItem::Entry { label, .. } => label,
        MenuItem::Separator => "-".to_string(),
    };
    host.menu_items().into_iter().map(label).collect()
}

fn set_switch(host: &mut Host, on: bool) {
    host.handle_request(HostRequest::SetSetting {
        plugin: "fleet".to_string(),
        key: registry::CHAT_LIST_KEY.to_string(),
        value: Value::Bool(on),
    });
}

#[test]
fn after_the_update_the_list_is_off_and_one_notice_says_so_once_ever() {
    let pc = Pc::new("list-off-update");
    other_install::INSTALLED.set(true);
    pc.write("config.json", r#"{"theme": "paper"}"#);
    pc.write(
        "plugins/fleet.json",
        r#"{"enabled": true, "settings": {"level": 7, "favorites": "a-chat"}}"#,
    );
    let (host, notice) = pc.start(false);
    assert_eq!(
        notice.as_deref(),
        Some("The chat list is now an app of its own, Fleet. Win+Alt+F1 opens it. To have the list in WinCraft too, use the switch in Settings, Plugins, WinCraft Chats.")
    );
    assert!(read(&pc.log).is_empty(), "the list never started");
    assert_eq!(pc.held(), [OPEN_KEY], "its other keys are free");
    let saved = pc.data.saved("fleet");
    assert!(saved.enabled, "the plugin's own switch stays");
    assert_eq!(saved.settings["level"], 7);
    assert_eq!(saved.settings["favorites"], "a-chat");
    pc.quit(host);

    let (host, notice) = pc.start(false);
    assert_eq!(notice, None, "once ever");
    pc.quit(host);
    other_install::INSTALLED.set(false);
}

#[test]
fn a_fresh_install_a_plugin_that_was_off_and_a_running_fleet_get_no_notice() {
    let fresh = Pc::new("list-off-fresh");
    for start in 1..=2 {
        let (host, notice) = fresh.start(false);
        assert_eq!(notice, None, "start {start}");
        fresh.quit(host);
    }

    let was_off = Pc::new("list-off-was-off");
    was_off.write("plugins/fleet.json", r#"{"enabled": false}"#);
    let (host, notice) = was_off.start(false);
    assert_eq!(notice, None);
    assert!(was_off.held().is_empty(), "no key for a plugin that is off");
    assert!(!was_off.data.saved("fleet").enabled);
    let info = host.snapshot().plugins.remove(0);
    assert!(!info.switched_on() && !info.list_off && !info.stepped_back);
    assert_eq!(info.description, "A plugin for tests.");
    assert!(info
        .fields
        .iter()
        .all(|field| field.key != registry::CHAT_LIST_KEY));
    assert_eq!(info.hotkeys.len(), 2, "its page is as before");
    assert_eq!(
        labels(&host)[..2],
        ["Install the Fleet app", "Turn WinCraft Chats on"]
    );
    assert!(!tray(&host).iter().any(|label| label.contains("Fleet")));

    let runs = Pc::new("list-off-runs");
    runs.write("plugins/fleet.json", r#"{"enabled": true}"#);
    let (host, notice) = runs.start(true);
    assert_eq!(notice, None);
    runs.quit(host);
    let (_host, notice) = runs.start(false);
    assert_eq!(notice, None, "nor at a later start");
}

/// The key is Fleet's while Fleet runs, whichever app came first.
#[test]
fn the_open_key_is_wincrafts_only_while_fleet_does_not_run() {
    let pc = Pc::new("list-off-key");
    let (mut host, _) = pc.start(true);
    assert!(pc.held().is_empty(), "Fleet came first");
    assert!(host.stand(0, &FLEET, false), "Fleet ended");
    assert_eq!(pc.held(), [OPEN_KEY]);
    assert!(!host.stand(0, &FLEET, false), "nothing new");
    assert!(host.stand(0, &FLEET, true), "Fleet started");
    assert!(pc.held().is_empty(), "free before Fleet asks for it");
    host.stand(0, &FLEET, false);

    host.set_hotkey("fleet", "open", "Win+Alt+F7");
    assert_eq!(pc.held(), ["Win+Alt+F7"], "a new key counts at once");
    host.set_hotkey("fleet", "mini", "Win+Alt+F8");
    assert_eq!(pc.held(), ["Win+Alt+F7"]);
    host.plugins.set_shortcut_text("fleet", "open", "");
    assert!(pc.held().is_empty(), "the user removed it");
    host.plugins.set_shortcut_text("fleet", "open", OPEN_KEY);
    assert!(read(&pc.log).is_empty(), "the list ran at no point");

    let turn = |host: &mut Host, enabled| {
        host.handle_request(HostRequest::SetPluginEnabled {
            id: "fleet".to_string(),
            enabled,
        });
    };
    turn(&mut host, false);
    assert!(pc.held().is_empty() && !pc.data.saved("fleet").enabled);
    turn(&mut host, true);
    assert_eq!(pc.held(), [OPEN_KEY], "on again, it is the link again");
    assert!(read(&pc.log).is_empty());
}

#[test]
fn a_key_another_program_holds_is_reported_and_not_promised() {
    let pc = Pc::new("list-off-taken");
    other_install::INSTALLED.set(true);
    pc.keyboard.0.borrow_mut().taken_by_others = vec![keys(OPEN_KEY)];
    let (host, _) = pc.start(false);
    assert_eq!(host.plugins.warnings, ["Win+Alt+F1 is used by another app"]);
    let info = host.snapshot().plugins.remove(0);
    assert_eq!(info.description, "The chat list is in the app Fleet now.");
    assert!(!info.hotkeys[0].registered);
    other_install::INSTALLED.set(false);
}

#[test]
fn the_switch_brings_the_list_back_and_takes_it_away_at_once() {
    let pc = Pc::new("list-off-switch");
    pc.write(
        "plugins/fleet.json",
        r#"{"enabled": true, "settings": {"level": 7}}"#,
    );
    let (mut host, _) = pc.start(false);
    set_switch(&mut host, true);
    assert_eq!(read(&pc.log), ["init fleet level 7"], "as it was");
    assert_eq!(pc.held(), [OPEN_KEY, MINI_KEY]);
    assert!(Config::load_in(&pc.data.0).chat_list_in_wincraft);
    let info = host.snapshot().plugins.remove(0);
    assert!(info.enabled && !info.list_off);
    assert_eq!(info.fields[0].key, registry::CHAT_LIST_KEY);
    assert_eq!(info.fields[0].value, Value::Bool(true));

    // On, it is as before: away while Fleet runs, back after it.
    host.stand(0, &FLEET, true);
    assert_eq!(read(&pc.log), ["teardown fleet"]);
    let info = host.snapshot().plugins.remove(0);
    assert!(info.stepped_back && !info.list_off);
    assert_eq!(
        info.status.as_deref(),
        Some("Fleet runs the chat list now. Quit Fleet to use it here.")
    );
    host.stand(0, &FLEET, false);
    assert_eq!(read(&pc.log), ["init fleet level 7"]);

    set_switch(&mut host, false);
    assert_eq!(read(&pc.log), ["teardown fleet"]);
    assert_eq!(pc.held(), [OPEN_KEY]);
    assert!(pc.data.saved("fleet").enabled);
    pc.quit(host);

    // Saved on, it starts with the list and without a notice.
    pc.write("config.json", r#"{"chat_list_in_wincraft": true}"#);
    let (host, notice) = pc.start(false);
    assert!(notice.is_none() && host.plugins.is_on("fleet"));
}

#[test]
fn the_daily_notice_about_fleet_shows_only_with_the_switch_on() {
    let pc = Pc::new("list-off-daily");
    let told = |pc: &Pc| {
        std::fs::read_dir(&pc.data.0)
            .unwrap()
            .flatten()
            .any(|file| file.file_name().to_string_lossy().contains("stepped_back"))
    };
    let (mut host, _) = pc.start(false);
    host.stand(0, &FLEET, true);
    host.stand(0, &FLEET, false);
    assert!(!told(&pc), "quitting Fleet would bring nothing back");
    set_switch(&mut host, true);
    host.stand(0, &FLEET, true);
    assert!(told(&pc));
}

#[test]
fn the_palette_and_the_tray_offer_fleet_in_place_of_the_list() {
    let pc = Pc::new("list-off-palette");
    let (mut host, _) = pc.start(false);
    for (installed, label) in [
        (false, "Install the Fleet app"),
        (true, "Open the Fleet app"),
    ] {
        other_install::INSTALLED.set(installed);
        assert_eq!(labels(&host), ["Turn WinCraft Chats off", label]);
        assert_eq!(tray(&host)[3], label);
        let snapshot = host.snapshot();
        let link = snapshot.commands.iter().find(|entry| entry.label == label);
        let link = link.unwrap();
        assert!(!link.disabled && !link.quiet && link.hint == OPEN_KEY);
        assert!(!link.subtitle.as_ref().unwrap().contains("in WinCraft"));
        let info = &snapshot.plugins[0];
        let open = CommandId::Host(HostCommand::OpenFleet);
        assert_eq!(info.page_action, Some((label.to_string(), open)));
        let former = crate::core::renamed::FORMER_NAME.to_lowercase();
        for text in ["fleet", &former, "deck", "chats"] {
            use crate::search::{providers::commands::Commands, Query, SearchProvider};
            let mut link = link.clone();
            link.also_called(crate::core::renamed::FORMER_NAME);
            let context = crate::search::Context {
                commands: &[link],
                ..crate::search::test_context()
            };
            let query = Query {
                text: text.to_string(),
                prefix: None,
                limit: 9,
            };
            assert_eq!(Commands.query(&query, &context).len(), 1, "{text}");
        }
    }
    other_install::INSTALLED.set(false);

    // The Hotkeys page keeps the one key that works.
    let shortcuts = host.snapshot().shortcuts;
    let ids: Vec<&str> = shortcuts
        .iter()
        .map(|info| info.id.as_str())
        .filter(|id| id.starts_with("fleet."))
        .collect();
    assert_eq!(ids, ["fleet.turn-on-off", "fleet.open"]);

    set_switch(&mut host, true);
    let on = labels(&host);
    assert!(on.contains(&"Open WinCraft Chats".to_string()), "{on:?}");
    assert!(on.contains(&"Install the Fleet app".to_string()), "{on:?}");
    assert_eq!(tray(&host)[3], "Go", "the list's own entry");
}

/// `other_install::start` does nothing in a test, so what counts here is
/// which way a press takes.
#[test]
fn a_key_press_downloads_nothing_and_the_click_on_its_notice_installs() {
    let pc = Pc::new("list-off-missing");
    let (mut host, _) = pc.start(false);
    let open = CommandId::Plugin {
        index: 0,
        kind: ActionKind::Hotkey,
        action: 1,
    };
    let id = host.plugins.slots[0].registered[0].global_id;
    assert_eq!(host.plugins.hotkey_target(id), Some((0, 1)));
    host.run_command(CommandId::Plugin {
        index: 0,
        kind: ActionKind::Palette,
        action: 1,
    });
    assert_eq!(other_install::STARTED.get(), 0, "another command's id");
    let store = CommandId::Host(HostCommand::OpenFleet);
    for press in [open, store] {
        other_install::STARTED.set(0);
        host.balloon_click = BalloonClick::Nothing;
        host.run_from_key(press);
        assert_eq!(other_install::STARTED.get(), 0, "a key downloads nothing");
        assert_eq!(host.balloon_click, BalloonClick::InstallFleet);
        host.run_command(press);
        assert_eq!(other_install::STARTED.get(), 1, "the click does it");
    }
    assert_eq!(
        other_install::missing().as_deref(),
        Some("Fleet is not installed. Click here to install it.")
    );

    other_install::INSTALLED.set(true);
    assert_eq!(other_install::missing(), None);
    host.run_from_key(open);
    assert_eq!(other_install::STARTED.get(), 2, "an installed one opens");
    other_install::INSTALLED.set(false);
    assert!(read(&pc.log).is_empty(), "the plugin heard nothing of it");
}

/// The open key as a chord: "Win+Alt+K, S".
#[test]
fn a_chord_opens_fleet_too() {
    let pc = Pc::new("list-off-chord");
    let (mut host, _) = pc.start(false);
    host.plugins
        .set_shortcut_text("fleet", "open", "Win+Alt+F9, S");
    host.publish();
    assert_eq!(pc.held(), ["Win+Alt+F9"]);
    host.stand(0, &FLEET, true);
    host.publish();
    assert!(pc.held().is_empty(), "Fleet needs its first press");
}

/// The host with the plugins WinCraft has, none of them started.
fn real_host(list_on: bool, fleet_runs: bool) -> UiSnapshot {
    let pc = Pc::new(&format!("list-off-real-{list_on}-{fleet_runs}"));
    let (mut host, _ui) = test_host(Vec::new(), &pc.keyboard, &pc.data);
    host.plugins = boxed_set(load_active_plugins(), &pc.keyboard, &pc.data);
    let index = host.plugins.index_of("fleet").unwrap();
    host.config.chat_list_in_wincraft = list_on;
    if list_on {
        host.plugins.slots[index].enabled = true;
    } else {
        host.stand(index, &FLEET, fleet_runs);
    }
    host.snapshot()
}

/// For the pictures of the page (`fleet::tests::pictures`).
pub(crate) fn snapshot_for_pictures(
    list_on: bool,
    fleet_runs: bool,
    installed: bool,
) -> UiSnapshot {
    other_install::INSTALLED.set(installed);
    let snapshot = real_host(list_on, fleet_runs);
    other_install::INSTALLED.set(false);
    snapshot
}

#[test]
fn the_page_has_the_sentence_the_button_the_switch_and_only_what_works() {
    let mut off = snapshot_for_pictures(false, false, true);
    // The readme under the page speaks of every setting.
    off.plugins.iter_mut().for_each(|info| info.readme.clear());
    let texts = texts_of_plugin("fleet", &off);
    let row = |words: &str| texts.iter().any(|text| text == words);
    let has = |words: &str| texts.iter().any(|text| text.contains(words));
    for words in [
        "The chat list is in the app Fleet now. Win+Alt+X opens it.",
        "Open the Fleet app",
        "Show the chat list in WinCraft",
        "Claude Code hook",
        "WindowDeck's cards and Fleet show Asks you",
        "registered",
    ] {
        assert!(has(words), "no {words:?}: {texts:#?}");
    }
    for words in [
        "Stay on top",
        "Open WinCraft Chats",
        "WinCraft Chats mini mode",
        "Fleet runs the chat list now. Quit Fleet to use it here.",
    ] {
        assert!(!row(words), "{words:?} does nothing now");
    }
    let sentence = "The chat list is in the app Fleet now. Win+Alt+X opens it.";
    assert_eq!(texts.iter().filter(|text| *text == sentence).count(), 1);
    let at = |words: &str| texts.iter().position(|text| text == words).unwrap();
    assert!(at("Open the Fleet app") < at("Show the chat list in WinCraft"));

    let missing = texts_of_plugin("fleet", &snapshot_for_pictures(false, false, false));
    assert!(missing.contains(&"Install the Fleet app".to_string()));
    let runs = texts_of_plugin("fleet", &snapshot_for_pictures(false, true, true));
    assert!(runs.contains(&"not used now".to_string()), "{runs:#?}");
    assert!(
        runs.contains(&"The chat list is in the app Fleet now, and Fleet is running.".to_string())
    );

    let on = texts_of_plugin("fleet", &snapshot_for_pictures(true, false, true));
    let at = |words: &str| on.iter().position(|text| text == words).unwrap();
    assert!(at("Show the chat list in WinCraft") < at("Stay on top"));
}

#[test]
fn the_settings_search_finds_the_switch_under_its_agent_name() {
    let snapshot = snapshot_for_pictures(false, false, true);
    let entries = crate::core::settings_index::build(&snapshot.plugins, &[]);
    let hits = crate::core::settings_index::find(&entries, "show chat list");
    assert_eq!(hits[0].entry.key, "wincraft.chat_list_in_wincraft");
    assert_eq!(
        hits[0].entry.place,
        crate::core::settings_index::Place::Plugin("fleet".to_string())
    );
    assert!(!entries.iter().any(|entry| entry.label == "Stay on top"));
}

fn agent(host: &mut Host, action: &str, target: &str, value: Option<Value>) -> Value {
    let request = crate::core::agent_door::Request {
        action: action.to_string(),
        target: target.to_string(),
        value,
        dry_run: false,
        ..Default::default()
    };
    agent::dispatch(host, &request).reply
}

#[test]
fn an_agent_reads_and_sets_the_switch_and_hears_that_the_list_is_off() {
    let pc = Pc::new("list-off-agent");
    let (mut host, _) = pc.start(false);
    let name = "wincraft.chat_list_in_wincraft";
    let got = agent(&mut host, "setting.get", name, None);
    assert_eq!(got["data"]["value"], false);
    assert_eq!(got["data"]["label"], "Show the chat list in WinCraft");

    let ran = agent(&mut host, "cmd.run", "fleet.tidy-up", None);
    assert_eq!(ran["ok"], false);
    assert_eq!(
        ran["error"]["message"],
        "the chat list is off in WinCraft; it is in the app Fleet now"
    );
    let hint = ran["error"]["hint"].as_str().unwrap();
    assert!(hint.starts_with("fleet has the same command: type fleet in place of wincraft;"));
    assert!(hint.contains("wincraft setting set wincraft.chat_list_in_wincraft on"));
    let icon = agent(&mut host, "chats.icon", "a chat", Some("x".into()));
    assert_eq!(icon["error"]["message"], ran["error"]["message"]);
    let listed = agent(&mut host, "plugin.list", "", None);
    let row = &listed["data"]["plugins"][0];
    assert_eq!((&row["on"], &row["list_off"]), (&true.into(), &true.into()));
    assert_eq!(row["list_in"], "Fleet");
    assert!(read(&pc.log).is_empty(), "nothing ran");

    let set = agent(&mut host, "setting.set", name, Some("on".into()));
    assert_eq!(set["ok"], true, "{set}");
    assert_eq!(read(&pc.log), ["init fleet level 1"]);
    let ran = agent(&mut host, "cmd.run", "fleet.tidy-up", None);
    assert_eq!(ran["ok"], true, "{ran}");

    // Off as a plugin, the switch alone would show nothing.
    agent(&mut host, "setting.set", name, Some("off".into()));
    agent(&mut host, "plugin.off", "fleet", None);
    let refused = agent(&mut host, "setting.set", name, Some("on".into()));
    assert_eq!(refused["ok"], false);
    assert_eq!(
        refused["error"]["message"],
        "WinCraft Chats is off: run wincraft plugin on fleet, then set it again"
    );
}

/// The states on WindowDeck's cards come from the hook and QuickJump's
/// numbers from QuickJump, so neither changes with the list.
#[test]
fn waits_and_quick_jump_go_on_with_the_list_off() {
    let pc = Pc::new("list-off-others");
    let (mut host, _ui) = test_host(
        vec![
            deck(&pc.log),
            fake("quick_jump", "QuickJump", "Win+Alt+F2", &pc.log),
        ],
        &pc.keyboard,
        &pc.data,
    );
    host.stand(0, &FLEET, false);
    assert!(host.plugins.is_on("quick_jump"));
    let mut held = pc.held();
    held.sort();
    assert_eq!(held, [OPEN_KEY, "Win+Alt+F2"]);
    let ask = crate::core::claude_waits::Ask::Approval;
    ATTENTION.with(|marks| marks.borrow_mut().session_wait("made-up", ask));
    host.stand(0, &FLEET, true);
    host.stand(0, &FLEET, false);
    let waits = ATTENTION.with(|marks| marks.borrow().session_waiting("made-up"));
    assert_eq!(waits.map(|(_, ask)| ask), Some(ask));
    ATTENTION.with(|marks| marks.borrow_mut().session_answered("made-up"));
}

#[test]
fn fleet_has_no_such_switch_and_its_files_do_not_change() {
    crate::core::app::tests::as_app(&FLEET, || {
        assert_eq!(registry::host_setting("fleet.chat_list_in_wincraft"), None);
        assert!(registry::host_settings()
            .iter()
            .all(|entry| !entry.full_name.contains("chat_list")));
        let pc = Pc::new("list-off-fleet");
        let (mut host, _ui) = test_host(vec![deck(&pc.log)], &pc.keyboard, &pc.data);
        assert!(!host.had_the_list() && host.moved_notice(true).is_none());
        host.look_for_the_other_app();
        assert!(host.plugins.is_on("fleet"));
        assert_eq!(host.snapshot().plugins[0].fields.len(), 0);
        host.save_config();
        let saved = std::fs::read_to_string(pc.data.0.join("config.json")).unwrap();
        assert!(!saved.contains("chat_list"), "{saved}");
    });
}
