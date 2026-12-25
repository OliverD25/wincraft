//! With Fleet running, WinCraft's deck plugin steps back: its window, its
//! tray icon and its cards go, its hotkeys are free, and its page says why.
//! The plugin's own switch stays as it is, and it comes back when Fleet
//! ends. With the list off in WinCraft (`list_off`) it does not come back:
//! then only its open key is WinCraft's again.
//!
//! Nothing is looked for on a timer. Fleet says hello when it starts, before
//! it registers its hotkeys; WinCraft looks for it when it starts itself,
//! and waits on Fleet's process, which also tells of a crash. Whichever
//! app comes first at sign-in, each makes its host window before it looks
//! for the other, so one of them always sees the other.

use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG};

use super::*;
use crate::core::app::App;
use crate::core::{clock, install, other_app};

/// The `wparam` of `WM_APP_OTHER`: the other app started and runs the
/// plugin that is all of it.
const STARTED: WPARAM = 1;
/// The other app's process ended.
const ENDED: WPARAM = 2;
/// It ended and its exe went from its folder.
const GONE: WPARAM = 3;

/// It found a new version of itself and leaves the notice to this app
/// (`update_news`). WinCraft before 0.36.0 does not know it.
const NEWS: WPARAM = 4;

/// An update started it, and it asks whether "Update all" runs here: then
/// this app says at the end what was updated, and the other one says nothing.
const UPDATED: WPARAM = 5;

/// The answers to `STARTED`; 0 is a version that does not know it.
const BUSY: LRESULT = 1;
const FREED: LRESULT = 2;
/// The answer to `UPDATED` while "Update all" runs, or `BUSY`; else 0, as
/// from a version that does not know it.
const SAYS_IT: LRESULT = 3;
/// How long a busy app is asked that.
const SAYS_IT_FOR: std::time::Duration = std::time::Duration::from_secs(1);

/// How long Fleet waits for WinCraft to free the hotkeys, and how often it
/// asks a busy one.
const HELLO_FOR: std::time::Duration = std::time::Duration::from_secs(3);
const HELLO_EVERY: std::time::Duration = std::time::Duration::from_millis(100);
/// Fleet ended: an install starts it again within this time, and the deck
/// must not come and go.
const BACK_AFTER_MS: u32 = 1_500;
/// An antivirus program that ends an app takes its file away a moment later.
/// An update has a new exe in place long before this.
const GONE_AFTER: std::time::Duration = std::time::Duration::from_secs(10);
/// How often hotkeys WinCraft still held are tried again, and how many times.
const KEYS_EVERY_MS: u32 = 1_000;
const KEYS_TRIES: u32 = 8;

/// What the page of a plugin that stepped back for `other` says.
pub(super) fn line(other: &App) -> String {
    format!(
        "{name} runs the chat list now. Quit {name} to use it here.",
        name = other.name
    )
}

/// Tells the apps that have this one's plugin among their tools that this
/// app runs it now, and waits until they freed its hotkeys. False when one
/// did not say so in time.
pub(super) fn say_hello() -> bool {
    let Some(plugin) = app().only_plugin() else {
        return true;
    };
    let Some(other) = other_app::with_tool(plugin) else {
        return true;
    };
    let start = std::time::Instant::now();
    loop {
        let window = other_app::host_window(other);
        if window.is_null() {
            return true;
        }
        let mut answer = 0usize;
        let sent = unsafe {
            SendMessageTimeoutW(
                window,
                WM_APP_OTHER,
                STARTED,
                0,
                SMTO_ABORTIFHUNG,
                HELLO_FOR.as_millis() as u32,
                &mut answer,
            )
        };
        let answer = if sent == 0 { BUSY } else { answer as LRESULT };
        if answer != BUSY {
            log::info!(
                "{} {}",
                other.name,
                if answer == FREED {
                    "stepped back"
                } else {
                    "is of a version that does not step back"
                }
            );
            return true;
        }
        if start.elapsed() >= HELLO_FOR {
            log::warn!("{} did not free its hotkeys in time", other.name);
            return false;
        }
        std::thread::sleep(HELLO_EVERY);
    }
}

/// Whether the other app runs "Update all" and says the end of it itself.
/// False when it does not answer in time: two notices are better than none.
pub(super) fn update_all_says_it(other: &App) -> bool {
    let start = std::time::Instant::now();
    while start.elapsed() < SAYS_IT_FOR {
        let window = other_app::host_window(other);
        if window.is_null() {
            return false;
        }
        let mut answer = 0usize;
        let sent = unsafe {
            SendMessageTimeoutW(
                window,
                WM_APP_OTHER,
                UPDATED,
                0,
                SMTO_ABORTIFHUNG,
                SAYS_IT_FOR.as_millis() as u32,
                &mut answer,
            )
        };
        if sent == 0 || answer as LRESULT != BUSY {
            return sent != 0 && answer as LRESULT == SAYS_IT;
        }
        std::thread::sleep(HELLO_EVERY);
    }
    false
}

/// Posts `NEWS` to the other app, which runs now. It is not waited for: the
/// other app may ask GitHub before it answers with a notice.
pub(super) fn tell_news(other: &App) -> bool {
    let window = other_app::host_window(other);
    !window.is_null() && unsafe { PostMessageW(window, WM_APP_OTHER, NEWS, 0) } != 0
}

/// What the notice says when the other app's exe went with its process:
/// Defender took Fleet away while it ran (2026-12-22), and it was just gone.
/// `list_off`: the chat list is off in this app, so it says where to turn
/// it on.
fn gone_line(other: &App, list_off: bool) -> String {
    let mut text = format!(
        "{name} closed, and its program file is gone. Windows Security may have removed it. Look there under Protection history.",
        name = other.name
    );
    if list_off {
        text += &format!(
            " You can turn the chat list on in {}: Settings, Plugins, {}.",
            app().name,
            app().list_name
        );
    }
    text
}

/// Uninstall and quit leave the exe in its folder, so an exe that was there
/// while the app ran and is not there now was taken away by something else.
fn is_gone(exe: Option<&std::path::Path>, runs: bool) -> bool {
    !runs && exe.is_some_and(|exe| !exe.exists())
}

/// Tells the host when this process ended, from a thread of its own.
fn watch(other: &'static App, process: u32, window: isize) {
    let host = HOST_HWND.load(Ordering::Relaxed);
    let exe = Some(install::exe_of(other)).filter(|exe| exe.exists());
    let watcher = std::thread::Builder::new().name("other-app".to_string());
    let started = watcher.spawn(move || {
        other_app::wait_for_end(process, window);
        unsafe { PostMessageW(host as HWND, WM_APP_OTHER, ENDED, process as LPARAM) };
        std::thread::sleep(GONE_AFTER);
        if is_gone(exe.as_deref(), other_app::runs(other)) {
            unsafe { PostMessageW(host as HWND, WM_APP_OTHER, GONE, 0) };
        }
    });
    if let Err(err) = started {
        log::error!("cannot wait for the other app to end: {err}");
    }
}

impl Host {
    /// Brings the plugins in line with the other app and with the switch
    /// `chat_list_in_wincraft` (`stand`). Returns whether that changed one.
    pub(super) fn look_for_the_other_app(&mut self) -> bool {
        let mut changed = false;
        for index in 0..self.plugins.slots.len() {
            let id = self.plugins.slots[index].plugin.metadata().id;
            let Some(other) = other_app::alone(id) else {
                continue;
            };
            let window = other_app::host_window(other);
            let process = other_app::pid_of(window);
            // 0 too for a window that went between the two looks.
            if process == 0 {
                self.watched = 0;
            } else if self.watched != process {
                self.watched = process;
                watch(other, process, window as isize);
            }
            changed |= self.stand(index, other, process != 0);
        }
        changed
    }

    /// `look_for_the_other_app`, for a host that already shows itself.
    fn other_app_changed(&mut self) {
        self.look_at_the_other_update();
        if self.look_for_the_other_app() {
            self.show_warnings();
            self.publish();
        }
    }

    /// The other app's exe went from its folder.
    fn other_app_gone(&mut self) {
        for other in other_app::others().filter(|other| other.only_plugin().is_some()) {
            log::warn!("{} is gone from its folder", other.name);
            notify(app().name, &gone_line(other, self.plugins.any_link()));
        }
        // "Open the Fleet app" is "Install the Fleet app" from here.
        self.look_at_the_other_update();
        self.publish();
    }

    /// Hotkeys the other app still held when this one started.
    fn try_keys_again(&mut self) {
        self.keys_tries += 1;
        let last = self.keys_tries >= KEYS_TRIES;
        if self.plugins.try_keys_again(last) || last {
            unsafe { KillTimer(self.hwnd, KEYS_TIMER) };
            self.show_warnings();
            self.publish();
        }
    }

    pub(super) fn keys_come_later(&mut self) {
        self.plugins.taken_quietly = true;
        unsafe { SetTimer(self.hwnd, KEYS_TIMER, KEYS_EVERY_MS, None) };
    }
}

/// `WM_APP_OTHER`: the other app started, ended or found a new version.
pub(super) fn on_message(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if wparam == ENDED {
        unsafe { SetTimer(hwnd, OTHER_TIMER, BACK_AFTER_MS, None) };
        return 0;
    }
    if wparam == GONE {
        with_host_or_later(hwnd, msg, wparam, lparam, Host::other_app_gone);
        return 0;
    }
    if wparam == NEWS {
        with_host_or_later(hwnd, msg, wparam, lparam, Host::fleet_has_news);
        return 0;
    }
    if wparam == UPDATED {
        return HOST.with(|cell| match cell.try_borrow() {
            Ok(host) => says_it(host.as_ref().is_some_and(|host| host.all.on())),
            Err(_) => BUSY,
        });
    }
    if wparam != STARTED {
        return 0;
    }
    let ready = HOST.with(|cell| cell.try_borrow().map(|host| host.is_some()));
    match ready {
        // Still starting: it looks for the other app itself in a moment.
        Ok(false) => BUSY,
        Ok(true) => {
            with_host(Host::other_app_changed);
            FREED
        }
        Err(_) => {
            with_host_or_later(hwnd, msg, wparam, lparam, Host::other_app_changed);
            BUSY
        }
    }
}

fn says_it(all_runs: bool) -> LRESULT {
    if all_runs {
        SAYS_IT
    } else {
        0
    }
}

/// The look at the end of the start.
pub(super) fn look() {
    with_host(Host::other_app_changed);
}

/// The look some time after the other app ended.
pub(super) fn on_other_timer(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) {
    unsafe { KillTimer(hwnd, OTHER_TIMER) };
    with_host_or_later(hwnd, msg, wparam, lparam, Host::other_app_changed);
}

pub(super) fn on_keys_timer() {
    let _ = HOST.with(|cell| run_unless_busy(cell, Host::try_keys_again));
}

/// The day the notice was shown last, so it shows once a day.
fn told_path(data: &std::path::Path) -> PathBuf {
    data.join(format!("{}.json", instance::name("stepped_back")))
}

/// Says who runs the list now, at most once a day.
pub(super) fn tell_today(data: &std::path::Path, other: &App) {
    if told_today_first(&told_path(data)) {
        notify(app().name, &line(other));
    }
}

fn told_today_first(path: &std::path::Path) -> bool {
    let day = crate::core::claude_usage::local_slot(clock::now_ms()).0;
    let known = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|told| told.get("day")?.as_i64());
    if known == Some(i64::from(day)) {
        return false;
    }
    let text = serde_json::json!({ "day": day }).to_string();
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("could not note the day of a notice: {err}");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_shows_once_a_day() {
        let dir = std::env::temp_dir().join(format!("wincraft-told-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("stepped_back.json");
        assert!(told_today_first(&path));
        assert!(!told_today_first(&path));
        std::fs::write(&path, r#"{"day":3}"#).unwrap();
        assert!(told_today_first(&path), "another day");
        std::fs::write(&path, "broken").unwrap();
        assert!(told_today_first(&path));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hello_before_the_host_is_ready_is_not_answered_as_done() {
        let answer = on_message(std::ptr::null_mut(), WM_APP_OTHER, STARTED, 0);
        assert_eq!(answer, BUSY);
        assert_eq!(on_message(std::ptr::null_mut(), WM_APP_OTHER, 9, 0), 0);
    }

    #[test]
    fn an_updated_app_hears_that_update_all_says_it_only_while_it_runs() {
        assert_eq!(says_it(true), SAYS_IT);
        assert_eq!(says_it(false), 0);
        let answer = on_message(std::ptr::null_mut(), WM_APP_OTHER, UPDATED, 0);
        assert_eq!(answer, 0, "no host yet");
    }

    #[test]
    fn only_an_exe_that_went_away_is_told() {
        let dir = std::env::temp_dir().join(format!("wincraft-gone-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("fleet.exe");
        assert!(!is_gone(None, false), "it never was in its folder");
        std::fs::write(&exe, "").unwrap();
        assert!(!is_gone(Some(&exe), false), "quit or uninstalled");
        std::fs::remove_file(&exe).unwrap();
        assert!(is_gone(Some(&exe), false));
        assert!(!is_gone(Some(&exe), true), "started again meanwhile");
        let _ = std::fs::remove_dir_all(&dir);
        // A tray notice takes 255 letters.
        for list_off in [false, true] {
            let text = gone_line(&crate::FLEET, list_off);
            assert!(text.len() < 255, "{}", text.len());
            assert!(text.starts_with("Fleet closed"));
            assert_eq!(
                text.ends_with(
                    " You can turn the chat list on in WinCraft: Settings, Plugins, WinCraft Chats."
                ),
                list_off
            );
        }
    }

    #[test]
    fn the_line_names_the_app_that_runs_the_list() {
        assert_eq!(
            line(&crate::FLEET),
            "Fleet runs the chat list now. Quit Fleet to use it here."
        );
    }
}
