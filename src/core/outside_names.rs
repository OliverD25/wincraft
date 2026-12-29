//! Every name of WinCraft that Windows, a file, GitHub or another program
//! sees, written out by hand and compared with the name the code uses.
//!
//! A changed name here breaks the update, the start at sign-in or the
//! settings of everyone who has WinCraft installed. So this list is never
//! made from `core::app`, and a test that fails here means the code is
//! wrong, not the list.
//!
//! WinCraft writes no uninstall entry, no desktop shortcut and no window
//! message of its own, so there is no name of those.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use crate::core::registry::{self, Kind};
use crate::core::{
    agent_door, autostart, chord_tip, config, host, install, instance, live_windows, logging,
    taskbar_popup, update, update_notice, update_stage, window_hint,
};
use crate::plugins::{
    fleet, language_indicator, layout_keeper, quick_actions, quick_jump, screen_dimmer,
    shortcut_detector,
};
use crate::search::providers::files;
use crate::store::{github, release_lookup};
use crate::ui;

#[track_caller]
fn same(code: &(impl AsRef<str> + ?Sized), literal: &str) {
    assert_eq!(code.as_ref(), literal);
}

/// The last `count` parts of a path.
fn end(path: &Path, count: usize) -> PathBuf {
    let parts: Vec<_> = path.components().collect();
    parts[parts.len() - count..].iter().collect()
}

#[test]
fn window_classes() {
    same(&host::CLASS_NAME, "WinCraftHost");
    same(&agent_door::client::CLASS_NAME, "WinCraftAgentClient");
    same(&host::agent::notice::CLASS_NAME, "WinCraftAgentNotice");
    same(&host::old_copy::LISTEN_CLASS, "WinCraftOldCopyListen");
    same(&host::old_copy::NOTICE_CLASS, "WinCraftOldCopyNotice");
    same(&chord_tip::screen::CLASS_NAME, "WinCraftChordTip");
    same(&update_notice::CLASS_NAME, "WinCraftUpdateNotice");
    same(&window_hint::screen::GLOW_CLASS, "WinCraftWindowHintGlow");
    same(&window_hint::screen::PILL_CLASS, "WinCraftWindowHintPill");
    same(&window_hint::screen::TEST_CLASS, "WinCraftWindowHintTest");
    same(&files::CLASS_NAME, "WinCraftEverythingReply");
    same(&ui::peek::CLASS_NAME, "WinCraftPeek");
    same(&ui::taskbar_badges::CLASS_NAME, "WinCraftTaskbarBadge");
}

#[test]
fn window_classes_of_the_plugins() {
    same(
        &language_indicator::detect::CLASS_NAME,
        "WinCraftLanguageShellHook",
    );
    same(
        &language_indicator::panel::CLASS_NAME,
        "WinCraftLanguagePanel",
    );
    same(&layout_keeper::notice::CLASS_NAME, "WinCraftRestoreNotice");
    same(
        &layout_keeper::offer::LISTEN_CLASS,
        "WinCraftLayoutKeeperListen",
    );
    same(
        &layout_keeper::offer::NOTICE_CLASS,
        "WinCraftLayoutKeeperNotice",
    );
    same(&quick_actions::CLASS_NAME, "WinCraftQuickActions");
    same(&quick_actions::NOTICE_CLASS, "WinCraftQuickActionsNotice");
    same(&quick_jump::CLASS_NAME, "WinCraftQuickJump");
    same(&quick_jump::notice::CLASS_NAME, "WinCraftQuickJumpNotice");
    same(&screen_dimmer::overlay::CLASS_NAME, "WinCraftDimOverlay");
    same(&shortcut_detector::CLASS_NAME, "WinCraftShortcutDetector");
}

#[test]
fn names_of_the_deck() {
    let [answer, listen, notice, app_id, link_listen, link, switch, switch_listen] =
        fleet::outside_names();
    same(answer, "WinCraftFleetAnswer");
    same(listen, "WinCraftFleetNoticeListen");
    same(notice, "WinCraftFleetNotice");
    same(app_id, "WinCraft.Fleet");
    same(link_listen, "WinCraftFleetLinkListen");
    same(link, "WinCraftFleetLinkNotice");
    same(switch, "WinCraftFleetSwitch");
    same(switch_listen, "WinCraftFleetSwitchListen");
}

#[test]
fn window_titles() {
    same(&ui::TITLE, "WinCraft");
    same(&ui::SETTINGS_TITLE, "WinCraft");
    same(&ui::arrange::TITLE, "WinCraft Arrange");
    same(
        &shortcut_detector::window::TITLE,
        "WinCraft \u{b7} Shortcut manager",
    );
}

#[test]
fn mutex_event_and_window_property() {
    same(
        &crate::SINGLE_INSTANCE_MUTEX,
        r"Local\WinCraft.SingleInstance",
    );
    same(&update::HEALTHY_EVENT, r"Local\WinCraft.Healthy");
    same(&taskbar_popup::see_through::MARKER, "WinCraft.SeeThrough");
}

#[test]
fn files_of_the_program() {
    same(&install::EXE_NAME, "wincraft.exe");
    same(&install::STAGED, "wincraft.install.tmp");
    same(&live_windows::OWN_EXE, "wincraft.exe");
    same(&update::NEW_EXE, "wincraft.new.exe");
    same(&update::OLD_EXE, "wincraft.old.exe");
    same(&update::FAILED_EXE, "wincraft.failed.exe");
    let stale = [
        "wincraft.stale1.exe",
        "wincraft.stale2.exe",
        "wincraft.stale3.exe",
        "wincraft.stale4.exe",
        "wincraft.stale5.exe",
    ];
    assert_eq!(update::STALE_EXES.len(), stale.len());
    for (code, literal) in update::STALE_EXES.iter().zip(stale) {
        same(code, literal);
    }
    same(&update_stage::STAGED_EXE, "wincraft.staged.exe");
    same(&update_stage::RECORD, "wincraft.staged.json");
}

#[test]
fn folders_and_logs() {
    // The install folder is also the entry `wincraft path add` writes.
    assert_eq!(end(&install::dir(), 2), Path::new(r"Programs\WinCraft"));
    assert_eq!(
        end(&install::exe(), 3),
        Path::new(r"Programs\WinCraft\wincraft.exe")
    );
    assert_eq!(end(&config::data_dir(), 1), Path::new("WinCraft"));
    assert_eq!(
        end(&config::config_path(), 2),
        Path::new(r"WinCraft\config.json")
    );
    assert_eq!(
        end(&config::plugins_dir(), 2),
        Path::new(r"WinCraft\plugins")
    );
    assert_eq!(
        end(&config::log_path(), 2),
        Path::new(r"WinCraft\wincraft.log")
    );
    assert_eq!(
        end(&logging::previous_path(&config::log_path()), 2),
        Path::new(r"WinCraft\wincraft.prev.log")
    );
}

#[test]
fn start_at_sign_in_and_the_start_menu() {
    same(&autostart::TASK_NAME, "WinCraft");
    same(&autostart::VALUE_NAME, "WinCraft");
    let xml = autostart::task_xml("me", Path::new(r"C:\Apps\wincraft.exe"));
    assert!(xml.contains("<Description>Starts WinCraft when you sign in.</Description>"));
    if let Some(shortcut) = install::shortcut_path() {
        let suffix = instance::name("");
        assert_eq!(
            end(&shortcut, 3),
            Path::new(&format!(r"Start Menu\Programs\WinCraft{suffix}.lnk"))
        );
    }
}

#[test]
fn addresses_of_the_updater_and_the_store() {
    same(
        &github::RELEASES_LATEST,
        "https://api.github.com/repos/OliverD25/wincraft/releases/latest",
    );
    same(
        &github::RELEASES_BY_TAG,
        "https://api.github.com/repos/OliverD25/wincraft/releases/tags/",
    );
    same(
        &release_lookup::releases_page_of(crate::core::app::app()),
        "https://github.com/OliverD25/wincraft/releases/latest",
    );
    same(
        &update::downloads(crate::core::app::app()),
        "https://github.com/OliverD25/wincraft/releases/download/",
    );
    same(&install::EXE_NAME, "wincraft.exe");
    same(update::SUMS_ASSET, "SHA256SUMS.txt");
    same(
        &github::RAW_BASE,
        "https://raw.githubusercontent.com/OliverD25/wincraft/main",
    );
    same(
        &github::readme_url("README.md"),
        "https://raw.githubusercontent.com/OliverD25/wincraft/main/README.md",
    );
    same(
        &github::release_url("v9.9.9"),
        "https://github.com/OliverD25/wincraft/releases/tag/v9.9.9",
    );
    same(
        &github::releases_url(),
        "https://github.com/OliverD25/wincraft/releases",
    );
    same(&github::repo_url(), "https://github.com/OliverD25/wincraft");
    same(
        &github::issues_url(),
        "https://github.com/OliverD25/wincraft/issues",
    );
}

/// The name GitHub gets in each request, read from the request itself.
#[test]
fn user_agent_on_the_wire() {
    let expected = concat!("WinCraft/", env!("CARGO_PKG_VERSION"));
    same(&github::USER_AGENT, expected);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 2048];
        let read = stream.read(&mut request).unwrap();
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        String::from_utf8_lossy(&request[..read]).to_string()
    });
    github::get(&address).unwrap();
    let request = server.join().unwrap();
    let sent = request
        .lines()
        .find(|line| line.to_lowercase().starts_with("user-agent:"))
        .and_then(|line| line.split_once(": "))
        .map(|(_, value)| value);
    assert_eq!(sent, Some(expected), "{request}");
}

#[test]
fn environment_variables() {
    same(&instance::ENV, "WINCRAFT_INSTANCE");
    same(&install::DIR_ENV, "WINCRAFT_INSTALL_DIR");
    same(&logging::DEBUG_ENV, "WINCRAFT_DEBUG");
    same(
        &github::releases_env_of(crate::core::app::app()),
        "WINCRAFT_RELEASES_URL",
    );
    same(&github::INDEX_ENV, "WINCRAFT_INDEX_URL");
    same(
        &release_lookup::page_env_of(crate::core::app::app()),
        "WINCRAFT_RELEASES_PAGE_URL",
    );
}

/// What a script or an agent types after `wincraft cmd run` and
/// `wincraft setting set`.
#[test]
fn names_of_the_commands_and_settings() {
    let commands: Vec<String> = registry::commands(&[])
        .into_iter()
        .filter(|entry| entry.kind == Kind::Host)
        .map(|entry| entry.full_name)
        .collect();
    assert_eq!(
        commands,
        [
            "wincraft.open-settings",
            "wincraft.plugin-store",
            "wincraft.saved-layout",
            "wincraft.about",
            "wincraft.config-file",
            "wincraft.log-file",
            "wincraft.update-all",
            "wincraft.update",
            "wincraft.update-fleet",
            "wincraft.open-fleet-app",
            "wincraft.detailed-log",
            "wincraft.detailed-log-mark",
            "wincraft.detailed-log-report",
            "wincraft.detailed-log-delete",
            "wincraft.palette-centre",
            "wincraft.mark-all-seen",
            "wincraft.quit",
        ]
    );
    let settings: Vec<String> = registry::host_settings()
        .into_iter()
        .map(|entry| entry.full_name)
        .collect();
    assert_eq!(
        settings,
        [
            "wincraft.start_with_windows",
            "wincraft.theme",
            "wincraft.mode",
            "wincraft.check_updates",
            "wincraft.download_updates_ahead",
            "wincraft.detailed_log",
            "wincraft.agent_door",
            "wincraft.open_on_main_monitor",
            "wincraft.chat_list_in_wincraft",
            "wincraft.show_tips",
            "wincraft.show_tips_again",
            "wincraft.terminal_shell",
            "wincraft.terminal_custom",
            "wincraft.web_url",
            "wincraft.ask_ai_site",
            "wincraft.ask_ai_custom",
            "wincraft.file_search",
            "wincraft.file_search_fallback",
            "wincraft.terminal_history",
            "wincraft.rank_by_use",
        ]
    );
}
