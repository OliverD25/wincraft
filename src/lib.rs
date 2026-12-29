//! The code of WinCraft and of Fleet. Each exe (`src/main.rs`,
//! `src/bin/fleet.rs`) gives `run` the value that says which app it is and
//! the parts it is made of (`parts.rs`); everything else here is private, so the compiler still warns about code
//! nobody uses.

mod apps;
mod core;
mod parts;
mod plugins;
mod search;
mod store;
mod ui;

use std::io::Write;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, HANDLE};
use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

pub use crate::apps::{FLEET, WINCRAFT};
pub use crate::core::app::App;
pub use crate::parts::{Parts, FLEET_PARTS, WINCRAFT_PARTS};

use crate::core::app::{app, Name};
use crate::core::config::{Config, ThemeChoice};
use crate::core::host::SceneFlags;
use crate::core::ui_bridge::{Page, PeekCard, SettingsTarget};
use crate::core::{
    app, autostart, config, host, install, instance, logging, package, quit, tips, update, wide,
};

// The unit tests are an exe too, and without WinCraft's manifest Windows
// gives them the old common controls, where they do not even start. Cargo
// has no link argument for the tests of a library, so they ask here.
#[cfg(test)]
#[link(
    name = "resource.res",
    kind = "static",
    modifiers = "+verbatim,-bundle"
)]
extern "C" {}

pub(crate) static SINGLE_INSTANCE_MUTEX: Name = Name::new(|app| app.local("SingleInstance"));

/// What the exe of the app `this`, made of `its`, does with its command line,
/// until it ends.
pub fn run(this: &'static App, its: &'static Parts) {
    app::set(this).expect("an exe runs one app, once");
    parts::set(its);
    let args: Vec<String> = std::env::args().collect();
    // Before the single-instance guard on purpose: regenerating the index is a
    // one-shot job a contributor runs while WinCraft may already be in the tray.
    if has_flag(&args, "--write-plugin-index") {
        logging::init();
        match store::index::write_committed_copy() {
            Ok(path) => log::info!("wrote {}", path.display()),
            Err(err) => log::error!("{err}"),
        }
        return;
    }

    // Fleet's search in the Claude app, read-only, for a live check.
    if let Some(title) = args
        .iter()
        .skip(1)
        .find_map(|arg| arg.strip_prefix("--claude-app-find="))
    {
        core::console::for_output();
        let _ = writeln!(
            std::io::stdout(),
            "{}",
            core::claude_app::find_report(title)
        );
        return;
    }

    // ShortcutManager's verdict on key combinations, for choosing a
    // default; also before logging::init. Each is registered and freed at
    // once.
    if let Some(list) = args
        .iter()
        .skip(1)
        .find_map(|arg| arg.strip_prefix("--hotkey-verdict="))
    {
        core::console::for_output();
        let owners = plugins::shortcut_detector::cli_owners();
        for text in list.split(',') {
            let line = match core::hotkeys::parse(text.trim()) {
                Ok(hotkey) => plugins::shortcut_detector::cli_verdict(&owners, hotkey),
                Err(err) => err,
            };
            let _ = writeln!(std::io::stdout(), "{}: {line}", text.trim());
        }
        return;
    }

    // `wincraft <noun> <verb>` for agents and scripts. Before the
    // single-instance guard and logging::init for the same reasons as
    // --quit: it only talks to the running WinCraft, then exits.
    if let Some(code) = core::agent_cli::run(&args) {
        std::process::exit(code);
    }

    // A person types these three in a terminal, and reads there how it went.
    if ["--quit", "--install", "--uninstall"]
        .iter()
        .any(|flag| has_flag(&args, flag))
    {
        core::console::for_output();
    }

    // Before the single-instance guard and logging::init, which would empty the
    // running WinCraft's log.
    if has_flag(&args, "--quit") {
        let outcome = quit::run(quit::TIMEOUT);
        // Nobody may be reading: a closed pipe must not turn into a panic.
        let _ = writeln!(std::io::stdout(), "{}", outcome.message());
        std::process::exit(outcome.exit_code());
    }

    // WinCraft's own Claude Code hook: quiet, always exit code 0, and it
    // never starts WinCraft, takes the single-instance lock or writes the
    // log; it only talks to the running instance.
    if has_flag(&args, core::claude_hook::FLAG) {
        core::claude_hook::run();
        return;
    }
    if has_flag(&args, core::codex_hook::FLAG) {
        core::codex_hook::run();
        return;
    }

    // The window of a terminal, asked in a process of its own because a
    // process holds one console at a time.
    if let Some(pid) = args
        .iter()
        .skip(1)
        .find_map(|arg| arg.strip_prefix(core::terminal_window::FLAG))
    {
        core::terminal_window::run(pid.parse().unwrap_or(0));
        return;
    }

    // A Claude Code hook: a session waits for the user, or was answered.
    // Before the single-instance guard and logging::init for the same
    // reasons as --quit, and fast, because the hook waits for it.
    if let Some(parsed) = core::claude_waits::parse_args(&args) {
        let (outcome, title) = match parsed {
            Ok((kind, title)) => match core::claude_waits::parse_ask(&args) {
                Ok(ask) => (core::claude_waits::run_as(kind, ask, &title), title),
                Err(line) => (core::claude_waits::Outcome::BadArgs(line), String::new()),
            },
            Err(line) => (core::claude_waits::Outcome::BadArgs(line), String::new()),
        };
        let _ = writeln!(std::io::stdout(), "{}", outcome.message(&title));
        std::process::exit(outcome.exit_code());
    }

    // Before the single-instance guard, because they close the WinCraft
    // that holds it, and before logging::init, which would empty its log.
    if has_flag(&args, "--install") {
        std::process::exit(install::run());
    }
    if has_flag(&args, "--uninstall") {
        std::process::exit(install::uninstall());
    }

    // A supervised check of DDC/CI on real monitors, which turns one of them
    // off for a moment. A normal WinCraft must never take it from a stray
    // command line.
    if let Some(value) = args
        .iter()
        .skip(1)
        .find_map(|arg| arg.strip_prefix("--ddc-test="))
    {
        let code = if let Some(test) = its.ddc_test.filter(|_| instance::is_test()) {
            unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
            test(value)
        } else {
            let _ = writeln!(
                std::io::stdout(),
                "--ddc-test= ignored: only a test instance ({}) takes it",
                instance::ENV
            );
            2
        };
        std::process::exit(code);
    }

    // A second copy, such as the one the logon task's test start makes
    // while WinCraft runs, quits here and does nothing else. Fleet, started
    // again by the user, shows the window of the one that runs.
    let Some(mutex) = claim_single_instance() else {
        let by_windows = [autostart::FROM_TASK_FLAG, autostart::RESTARTED_FLAG]
            .iter()
            .any(|flag| has_flag(&args, flag));
        if has_flag(&args, update::UPDATE) {
            quit::update_running();
        } else if app().only_plugin().is_some() && !by_windows {
            quit::show_running();
        }
        return;
    };
    autostart::note_instance_lock();

    // The manifest already asks for PerMonitorV2; this repeats it in case the
    // exe is ever launched in a way that ignores the embedded manifest.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let updated_from = arg_after(&args, update::UPDATED_FROM);
    let update_failed = arg_after(&args, update::UPDATE_FAILED);
    let reopen = update::reopen_at_start(
        updated_from.is_some() || update_failed.is_some(),
        arg_after(&args, update::REOPEN).as_deref(),
    );
    let by_update = updated_from.is_some() || update_failed.is_some();
    let reopen_window = arg_after(&args, update::REOPEN_WINDOW).filter(|_| by_update);
    if updated_from.is_some() || update_failed.is_some() {
        logging::init_appending();
    } else {
        logging::init();
    }

    // The exe has no console, so without this a panic disappears completely:
    // the tray icon just vanishes and the log ends mid-sentence.
    std::panic::set_hook(Box::new(|info| {
        log::error!("panic: {info}");
    }));

    core::old_copy::at_start(if updated_from.is_some() {
        core::old_copy::Start::OnTrial
    } else if update_failed.is_some() {
        core::old_copy::Start::PutBack
    } else {
        core::old_copy::Start::Plain
    });
    core::renamed::at_start();
    plugins::fleet::connect_demo();
    let mut config = Config::load();
    config.chat_list_in_wincraft |= plugins::fleet::scene_shows_the_list();

    if let Some(name) = package::current(&config::log_path()) {
        let text = package::warning(&name);
        log::warn!("{text}");
        if !instance::is_test() {
            host::notify(app().name, &text);
        }
    }
    if has_flag(&args, autostart::RESTARTED_FLAG) {
        log::info!("started again by Windows after an update closed it");
    }
    let from_task = has_flag(&args, autostart::FROM_TASK_FLAG);
    if from_task {
        log::info!("started by the sign-in task");
    }
    let start = core::session::note_start(
        from_task,
        has_flag(&args, autostart::RESTARTED_FLAG)
            || updated_from.is_some()
            || update_failed.is_some(),
    );
    if !instance::is_test() {
        autostart::register_restart();
    }

    // Windows, not config.json, starts WinCraft at sign-in, so a task that
    // was removed by hand or points at a moved exe is repaired here.
    autostart::sync_in_background(config.start_with_windows, start);

    let (mut scene, theme, mut notes) = scene_flags(&args, instance::is_test());
    for flag in [
        "--show-restore-panel",
        "--show-window-hint",
        "--update-now",
        "--press-old-copy",
        "--show-update-notice",
        "--show-update-progress",
        "--show-update-available",
        "--select-update",
        "--allow-hide-popup",
        "--open-quick-access",
    ] {
        if !has_flag(&args, flag) {
            continue;
        }
        if !instance::is_test() {
            notes.push(format!(
                "{flag} ignored: only a test instance ({}) takes it",
                instance::ENV
            ));
        } else if flag == "--update-now" {
            scene.update_now = true;
        } else if flag == "--press-old-copy" {
            scene.press_old_copy = true;
        } else if flag == "--show-update-notice" {
            scene.update_notice = true;
        } else if flag == "--show-update-progress" {
            scene.update_progress = true;
        } else if flag == "--show-update-available" {
            scene.update_available = true;
        } else if flag == "--select-update" {
            ui::set_scene_select_update(true);
        } else if flag == "--allow-hide-popup" {
            scene.allow_hide_popup = true;
        } else if flag == "--show-window-hint" {
            scene.window_hint = true;
        } else if flag == "--open-quick-access" {
            scene.quick_access = true;
        } else {
            scene.restore_panel = true;
        }
    }
    let (tip, tip_note) = scene_tip(&args, instance::is_test());
    tips::set_scene_tip(tip);
    notes.extend(tip_note);
    for note in notes {
        log::info!("{note}");
    }
    if let Some(plan) = scene.measure.take() {
        plugins::fleet::measure::set(&plan);
    }
    if let Some(theme) = theme {
        log::info!("theme set to {} for this test run", theme.label());
        config.mode = theme;
    }
    let flags = host::StartupFlags {
        open_detector: has_flag(&args, "--open-detector"),
        open_palette: has_flag(&args, "--open-palette"),
        open_arrange: has_flag(&args, "--open-arrange"),
        open_settings: has_flag(&args, "--open-settings"),
        reopen,
        reopen_window,
        update: has_flag(&args, update::UPDATE),
        updated_from,
        update_failed,
        restarted: has_flag(&args, autostart::RESTARTED_FLAG),
        renew_failed: has_flag(&args, core::old_copy::renew::FAILED_FLAG),
        scene,
    };
    // Plugins talk to shell COM objects from the host thread, and those are
    // apartment-threaded; the message loop host::run pumps is what that needs.
    let com = unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
    if com < 0 {
        log::warn!(
            "COM could not start on the host thread (0x{:08X})",
            com as u32
        );
    }
    crate::core::pool_threads::keep_ready();
    host::run(config, plugins::load_active_plugins(), flags);
    if com >= 0 {
        unsafe { CoUninitialize() };
    }

    // The new version needs the mutex free before it starts.
    let handover = update::take_handover();
    unsafe { CloseHandle(mutex) };
    if let Some(plan) = core::old_copy::renew::take() {
        std::process::exit(core::old_copy::renew::run(&plan));
    }
    if let Some(plan) = handover {
        std::process::exit(update::run_handover(
            &plan,
            &crate::core::update_notice::close_kept,
        ));
    }
}

/// Flags are matched whole: the program's own path never counts.
fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().skip(1).any(|arg| arg == flag)
}

fn arg_after(args: &[String], flag: &str) -> Option<String> {
    let at = args.iter().skip(1).position(|arg| arg == flag)?;
    args.get(at + 2).cloned()
}

/// The test-scene flags: `--open-palette=<query>`, `--open-settings=<page>`,
/// `--open-hotkey-dialog=<id>[:<keys>]`, `--open-arrange=<group>`,
/// `--peek-card=<n|chip>`, `--attention=<hwnd>`, `--measure=<plan>:<file>`
/// and `--theme=<light|dark>`.
/// Only a test instance takes them, so the user's WinCraft can never be
/// opened on a scene by a stray command line. The notes say what was
/// ignored or could not be read, for the log.
fn scene_flags(
    args: &[String],
    test_instance: bool,
) -> (SceneFlags, Option<ThemeChoice>, Vec<String>) {
    let mut scene = SceneFlags::default();
    let mut theme = None;
    let mut notes = Vec::new();
    for arg in args.iter().skip(1) {
        let Some((flag, value)) = arg.split_once('=') else {
            continue;
        };
        if !matches!(
            flag,
            "--open-palette"
                | "--open-settings"
                | "--open-hotkey-dialog"
                | "--open-arrange"
                | "--peek-card"
                | "--theme"
                | "--rename-window"
                | "--ask-name"
                | "--ask-bookmark"
                | "--attention"
                | "--measure"
        ) {
            continue;
        }
        if !test_instance {
            notes.push(format!(
                "{flag}= ignored: only a test instance ({}) takes it",
                instance::ENV
            ));
            continue;
        }
        let read = match flag {
            "--open-palette" => {
                scene.palette_query = Some(value.to_string());
                true
            }
            "--open-settings" => {
                scene.settings = settings_target(value);
                scene.settings.is_some()
            }
            "--open-hotkey-dialog" => {
                scene.settings = hotkey_dialog_target(value);
                scene.settings.is_some()
            }
            "--open-arrange" => {
                scene.arrange_focus = Some(value.to_string());
                true
            }
            "--peek-card" => {
                scene.peek_card = peek_card(value);
                scene.peek_card.is_some()
            }
            "--rename-window" => {
                scene.rename = window_and_name(value);
                scene.rename.is_some()
            }
            "--ask-bookmark" => {
                scene.ask_bookmark = Some(value.trim().to_string()).filter(|text| !text.is_empty());
                scene.ask_bookmark.is_some()
            }
            "--ask-name" => {
                scene.ask_name = window_handle(value);
                scene.ask_name.is_some()
            }
            "--attention" => {
                scene.attention = window_handle(value);
                scene.attention.is_some()
            }
            "--measure" => {
                let plan = plugins::fleet::measure::parse(value);
                scene.measure = plan.is_some().then(|| value.to_string());
                scene.measure.is_some()
            }
            _ => {
                theme = theme_choice(value);
                theme.is_some()
            }
        };
        if !read {
            notes.push(format!("{flag}={value} cannot be read and is ignored"));
        }
    }
    (scene, theme, notes)
}

/// `--show-tip=<id>`: the one tip a test instance shows (a test instance
/// shows none otherwise). Returns the id, and a note for the log when the
/// flag was ignored or empty.
fn scene_tip(args: &[String], test_instance: bool) -> (Option<String>, Option<String>) {
    let Some(value) = args
        .iter()
        .skip(1)
        .find_map(|arg| arg.strip_prefix("--show-tip="))
    else {
        return (None, None);
    };
    if !test_instance {
        let note = format!(
            "--show-tip= ignored: only a test instance ({}) takes it",
            instance::ENV
        );
        return (None, Some(note));
    }
    let id = value.trim();
    if id.is_empty() {
        return (None, Some("--show-tip= needs a tip id".to_string()));
    }
    (Some(id.to_string()), None)
}

/// "general", "themes", "plugins", "hotkeys" (or "shortcuts"), "layout", "bookmarks", "store", "about", or "plugin:<id>".
fn settings_target(value: &str) -> Option<SettingsTarget> {
    let value = value.trim();
    if let Some(id) = value.strip_prefix("plugin:") {
        let id = id.trim();
        return (!id.is_empty()).then(|| SettingsTarget::Plugin(id.to_string()));
    }
    let page = match value.to_ascii_lowercase().as_str() {
        "general" => Page::General,
        "themes" => Page::Themes,
        "plugins" => Page::Plugins,
        "shortcuts" | "hotkeys" => Page::Shortcuts,
        "layout" => Page::Layout,
        "bookmarks" => Page::Bookmarks,
        "store" => Page::Store,
        "about" => Page::About,
        _ => return None,
    };
    Some(SettingsTarget::Page(page))
}

/// "wincraft.palette", or "wincraft.palette:Win+Alt+F1" to show those keys
/// as pressed. A command id holds no colon, so the first one splits.
fn hotkey_dialog_target(value: &str) -> Option<SettingsTarget> {
    let (id, keys) = match value.split_once(':') {
        Some((id, keys)) => (id, Some(keys.trim()).filter(|keys| !keys.is_empty())),
        None => (value, None),
    };
    let id = id.trim();
    (!id.is_empty()).then(|| SettingsTarget::HotkeyDialog {
        id: id.to_string(),
        keys: keys.map(str::to_string),
    })
}

fn peek_card(value: &str) -> Option<PeekCard> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("chip") {
        return Some(PeekCard::Chip);
    }
    value.parse().ok().map(PeekCard::Index)
}

/// A window handle in decimal or 0x hex; never 0.
fn window_handle(value: &str) -> Option<isize> {
    let value = value.trim();
    let hwnd = match value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        Some(hex) => isize::from_str_radix(hex, 16).ok()?,
        None => value.parse().ok()?,
    };
    (hwnd != 0).then_some(hwnd)
}

/// "<window handle>:<name>".
fn window_and_name(value: &str) -> Option<(isize, String)> {
    let (hwnd, name) = value.split_once(':')?;
    let hwnd = window_handle(hwnd)?;
    (!name.trim().is_empty()).then(|| (hwnd, name.to_string()))
}

fn theme_choice(value: &str) -> Option<ThemeChoice> {
    match value.trim().to_ascii_lowercase().as_str() {
        "light" => Some(ThemeChoice::Light),
        "dark" => Some(ThemeChoice::Dark),
        _ => None,
    }
}

fn claim_single_instance() -> Option<HANDLE> {
    let name = wide(&instance::name(&SINGLE_INSTANCE_MUTEX));
    let handle = unsafe { CreateMutexW(std::ptr::null(), 1, name.as_ptr()) };
    if handle.is_null() {
        return None;
    }
    if unsafe { windows_sys::Win32::Foundation::GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { CloseHandle(handle) };
        return None;
    }
    Some(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn a_flag_is_found_anywhere_after_the_program() {
        assert!(has_flag(&args(&["wincraft.exe", "--quit"]), "--quit"));
        assert!(has_flag(
            &args(&["wincraft.exe", "--open-palette", "--quit"]),
            "--quit"
        ));
        assert!(!has_flag(&args(&["wincraft.exe"]), "--quit"));
        assert!(!has_flag(&args(&[]), "--quit"));
    }

    #[test]
    fn a_flag_must_match_whole() {
        assert!(!has_flag(&args(&["wincraft.exe", "--quit-now"]), "--quit"));
        assert!(!has_flag(&args(&["wincraft.exe", "--QUIT"]), "--quit"));
        assert!(!has_flag(&args(&["wincraft.exe", "quit"]), "--quit"));
        // The program's own path is not an argument, whatever it is called.
        assert!(!has_flag(&args(&["--quit"]), "--quit"));
    }

    #[test]
    fn the_value_after_a_flag_is_read() {
        let list = args(&["wincraft.exe", "--example-value", "10,20"]);
        assert_eq!(
            arg_after(&list, "--example-value").as_deref(),
            Some("10,20")
        );
        let missing = args(&["wincraft.exe", "--example-value"]);
        assert_eq!(arg_after(&missing, "--example-value"), None);
        assert_eq!(arg_after(&args(&["wincraft.exe"]), "--example-value"), None);
        assert_eq!(
            arg_after(&args(&["--example-value", "1,2"]), "--example-value"),
            None
        );
    }

    #[test]
    fn scene_flags_are_ignored_outside_a_test_instance() {
        let list = args(&[
            "wincraft.exe",
            "--open-palette=/",
            "--open-settings=about",
            "--open-arrange=0",
            "--peek-card=chip",
            "--theme=light",
            "--rename-window=123:Work",
            "--ask-name=123",
            "--attention=123",
            r"--measure=whole:C:\made\times.txt",
        ]);
        let (scene, theme, notes) = scene_flags(&list, false);
        assert_eq!(scene, SceneFlags::default());
        assert_eq!(theme, None);
        assert_eq!(notes.len(), 9);
        assert!(notes
            .iter()
            .all(|note| note.contains("only a test instance")));
    }

    #[test]
    fn a_test_instance_reads_every_scene_flag() {
        let list = args(&[
            "wincraft.exe",
            "--open-palette==2+2*3",
            "--open-settings=plugin:layout_keeper",
            "--open-arrange=Chrome.UserData.Profile3",
            "--peek-card=2",
            "--theme=Dark",
            "--attention=0x1A2B",
            r"--measure=first:C:\made\times.txt",
        ]);
        let (scene, theme, notes) = scene_flags(&list, true);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(scene.measure.as_deref(), Some(r"first:C:\made\times.txt"));
        assert_eq!(scene.attention, Some(0x1A2B));
        assert_eq!(scene.palette_query.as_deref(), Some("=2+2*3"));
        assert_eq!(
            scene.settings,
            Some(SettingsTarget::Plugin("layout_keeper".to_string()))
        );
        assert_eq!(
            scene.arrange_focus.as_deref(),
            Some("Chrome.UserData.Profile3")
        );
        assert_eq!(scene.peek_card, Some(PeekCard::Index(2)));
        assert_eq!(theme, Some(ThemeChoice::Dark));
    }

    #[test]
    fn palette_queries_keep_every_prefix_as_typed() {
        for query in ["/", "=2+2*3", "<", "<chrome", "?", "> ls", ""] {
            let list = args(&["wincraft.exe", &format!("--open-palette={query}")]);
            let (scene, _, notes) = scene_flags(&list, true);
            assert!(notes.is_empty());
            assert_eq!(scene.palette_query.as_deref(), Some(query));
        }
    }

    #[test]
    fn flags_without_a_value_are_left_to_the_plain_flags() {
        let list = args(&["wincraft.exe", "--open-palette", "--open-settings"]);
        let (scene, theme, notes) = scene_flags(&list, true);
        assert_eq!(scene, SceneFlags::default());
        assert_eq!(theme, None);
        assert!(notes.is_empty());
        assert!(has_flag(&list, "--open-palette"));
    }

    #[test]
    fn unreadable_scene_values_are_noted_and_skipped() {
        let list = args(&[
            "wincraft.exe",
            "--open-settings=nowhere",
            "--open-settings=plugin:",
            "--peek-card=first",
            "--theme=blue",
            "--measure=everything",
            "--other=1",
        ]);
        let (scene, theme, notes) = scene_flags(&list, true);
        assert_eq!(scene, SceneFlags::default());
        assert_eq!(theme, None);
        assert_eq!(notes.len(), 5, "{notes:?}");
    }

    #[test]
    fn the_hotkey_dialog_scene_names_a_command_and_maybe_keys() {
        assert_eq!(
            hotkey_dialog_target("wincraft.palette"),
            Some(SettingsTarget::HotkeyDialog {
                id: "wincraft.palette".to_string(),
                keys: None
            })
        );
        assert_eq!(
            hotkey_dialog_target(" wincraft.palette : Win+Alt+F1"),
            Some(SettingsTarget::HotkeyDialog {
                id: "wincraft.palette".to_string(),
                keys: Some("Win+Alt+F1".to_string())
            })
        );
        assert_eq!(hotkey_dialog_target(""), None);
        assert_eq!(hotkey_dialog_target(":Win+L"), None);
        let list = args(&["wincraft.exe", "--open-hotkey-dialog=layout_keeper.save:"]);
        let (scene, _, notes) = scene_flags(&list, true);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(
            scene.settings,
            Some(SettingsTarget::HotkeyDialog {
                id: "layout_keeper.save".to_string(),
                keys: None
            })
        );
        let (scene, _, notes) = scene_flags(&list, false);
        assert_eq!(scene, SceneFlags::default());
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn hotkeys_and_shortcuts_open_the_same_page() {
        for name in ["hotkeys", "Hotkeys", "shortcuts"] {
            assert_eq!(
                settings_target(name),
                Some(SettingsTarget::Page(Page::Shortcuts)),
                "{name}"
            );
        }
    }

    #[test]
    fn settings_pages_are_named_in_any_case() {
        assert_eq!(
            settings_target("General"),
            Some(SettingsTarget::Page(Page::General))
        );
        assert_eq!(
            settings_target("PLUGINS"),
            Some(SettingsTarget::Page(Page::Plugins))
        );
        assert_eq!(
            settings_target("Layout"),
            Some(SettingsTarget::Page(Page::Layout))
        );
        assert_eq!(
            settings_target("Bookmarks"),
            Some(SettingsTarget::Page(Page::Bookmarks))
        );
        assert_eq!(
            settings_target("store"),
            Some(SettingsTarget::Page(Page::Store))
        );
        assert_eq!(
            settings_target(" about "),
            Some(SettingsTarget::Page(Page::About))
        );
        assert_eq!(
            settings_target("plugin: screen_dimmer"),
            Some(SettingsTarget::Plugin("screen_dimmer".to_string()))
        );
        assert_eq!(settings_target(""), None);
    }

    #[test]
    fn the_bookmark_box_is_asked_for_a_place() {
        let place = r"D:\Docs\pswds_OneDrive";
        let list = args(&["wincraft.exe", &format!("--ask-bookmark={place}")]);
        let (scene, _, notes) = scene_flags(&list, true);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(scene.ask_bookmark.as_deref(), Some(place));
        let (scene, _, notes) = scene_flags(&list, false);
        assert_eq!(scene, SceneFlags::default());
        assert_eq!(notes.len(), 1);
        let (_, _, notes) = scene_flags(&args(&["wincraft.exe", "--ask-bookmark="]), true);
        assert_eq!(notes.len(), 1, "an empty place is noted and skipped");
    }

    #[test]
    fn a_peek_card_is_a_place_or_the_chip() {
        assert_eq!(peek_card("0"), Some(PeekCard::Index(0)));
        assert_eq!(peek_card(" 12 "), Some(PeekCard::Index(12)));
        assert_eq!(peek_card("CHIP"), Some(PeekCard::Chip));
        assert_eq!(peek_card("-1"), None);
        assert_eq!(peek_card(""), None);
    }

    #[test]
    fn a_window_to_rename_is_a_handle_and_a_name() {
        assert_eq!(
            window_and_name("1234:Work notes"),
            Some((1234, "Work notes".to_string()))
        );
        assert_eq!(
            window_and_name("0x1A2B:Mail: inbox"),
            Some((0x1A2B, "Mail: inbox".to_string()))
        );
        assert_eq!(window_and_name("1234"), None);
        assert_eq!(window_and_name("1234: "), None);
        assert_eq!(window_and_name("0:Name"), None);
        assert_eq!(window_and_name("zz:Name"), None);
        let list = args(&["wincraft.exe", "--rename-window=77:Test", "--ask-name=0x4D"]);
        let (scene, _, notes) = scene_flags(&list, true);
        assert!(notes.is_empty());
        assert_eq!(scene.rename, Some((77, "Test".to_string())));
        assert_eq!(scene.ask_name, Some(77));
        assert_eq!(window_handle(" 12 "), Some(12));
        assert_eq!(window_handle("0"), None);
        assert_eq!(window_handle(""), None);
    }

    #[test]
    fn a_test_instance_takes_the_tip_a_scene_names_and_a_normal_one_ignores_it() {
        let list = args(&["wincraft.exe", "--show-tip=bookmark-ctrl-b"]);
        assert_eq!(
            scene_tip(&list, true),
            (Some("bookmark-ctrl-b".to_string()), None)
        );
        let (tip, note) = scene_tip(&list, false);
        assert_eq!(tip, None);
        assert!(note.unwrap().contains("only a test instance"));
        assert_eq!(scene_tip(&args(&["wincraft.exe"]), true), (None, None));
        let (tip, note) = scene_tip(&args(&["wincraft.exe", "--show-tip= "]), true);
        assert_eq!(tip, None);
        assert!(note.unwrap().contains("needs a tip id"));
    }

    #[test]
    fn a_theme_is_light_or_dark() {
        assert_eq!(theme_choice("light"), Some(ThemeChoice::Light));
        assert_eq!(theme_choice(" DARK "), Some(ThemeChoice::Dark));
        assert_eq!(theme_choice("system"), None);
    }
}
