//! "Live in the tray": Fleet gets a tray icon of its own (through the
//! host's `set_own_tray`) instead of a taskbar button, its × hides the
//! window instead of closing it, and while the window is not shown a timer
//! on the host thread keeps reading the chats and the servers, so the
//! icon's count, the news and the job history stay current. The timer
//! does only that: it never paints.

pub mod rules;

use std::path::Path;
use std::sync::{Arc, Mutex};

use deck_engine::view::inbox::Counts;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongPtrW, IsIconic, IsWindowVisible, KillTimer,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE,
    HWND_NOTOPMOST, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SW_HIDE, SW_SHOWNA, WM_TIMER,
};

use crate::core::off_taskbar;
use crate::core::plugin_tray::OwnTray;
use crate::core::traits::{PaletteCommand, Risk, WinCraftPlugin};
use crate::core::tray::MenuItem;
use crate::core::{
    agents::engine, claude_sessions, claude_windows, config, host, renamed, windows_list,
};
use crate::ui::reveal::{self, Reveal};

use super::front;
use super::reading;
use super::servers::Deck;
use super::taskbar;
use super::window::{self, DeckUi};
use super::{
    is_the_app, Fleet, Shared, ACTION_MINI, BUTTON_KEY, COMMAND_BUTTON, COMMAND_QUICK, ID, LIVE_KEY,
};
use rules::*;
use serde_json::Value;

/// The host-thread timer that reads while the window is not shown.
const TIMER_ID: usize = 0xC1A0_DEC1;

/// What a restart hears in place of a chat's id when none was picked.
pub const NO_CHAT: &str = "none";

/// What the window and the plugin share about living in the tray.
#[derive(Default)]
pub struct Home {
    /// The window is hidden in the tray: kept, but not shown.
    pub hidden: bool,
    /// The next `open` comes from a click on the tray icon.
    pub from_tray: bool,
    /// The next `open` hides the window (the menu's Hide Fleet).
    pub hide_wanted: bool,
    /// The next `open` closes the hidden window for good: the setting
    /// was switched off while it was hidden.
    pub close_wanted: bool,
    /// The counts of the Inbox as read last; None when nothing reads.
    pub count: Option<Counts>,
    /// The window and the style it was given last.
    styled: Option<(isize, bool)>,
    /// The window and whether it was put on top last (`keep_level`).
    leveled: Option<(isize, bool)>,
}

/// The plugin's side, on the host thread.
#[derive(Default)]
pub struct PluginSide {
    /// The window's state, which the timer reads into while it is hidden.
    pub state: Arc<Mutex<DeckUi>>,
    hwnd: isize,
    running: bool,
    timer: bool,
    tip_set: Option<String>,
    own_set: Option<OwnTray>,
}

/// Whether the window shows now.
fn shown(shared: &Shared) -> bool {
    shared.open && !shared.home.hidden
}

impl Fleet {
    pub(super) fn start_tray(&mut self, hwnd: HWND) {
        self.home.hwnd = hwnd as isize;
        self.home.running = true;
        super::icons::cli::connect(&self.home.state);
        self.tray_settings_changed();
    }

    /// WinCraft's host window, where the timers run; 0 before `init`.
    pub(super) fn home_hwnd(&self) -> isize {
        self.home.hwnd
    }

    pub(super) fn stop_tray(&mut self) {
        self.home.running = false;
        super::icons::cli::disconnect();
        if let Ok(mut state) = self.home.state.lock() {
            state.projects = super::projects::Projects::default();
        }
        self.save_last_list();
        self.set_timer(false);
        if let Ok(mut shared) = self.shared.lock() {
            shared.home.count = None;
        }
        self.publish_tray();
    }

    /// The app or Windows ends: a restart finds the list as it is now.
    pub(super) fn save_last_list(&self) {
        if let Ok(mut state) = self.home.state.lock() {
            state.last_list.save_at_end(claude_sessions::now_ms());
        }
    }

    /// The settings changed: start or stop the timer, and close a hidden
    /// window for good when the setting went off.
    pub(super) fn tray_settings_changed(&mut self) {
        if !self.home.running {
            return;
        }
        let (live, hidden, open) = match self.shared.lock() {
            Ok(shared) => (shared.settings.tray_home, shared.home.hidden, shared.open),
            Err(_) => return,
        };
        self.set_timer(live);
        if !live && (hidden || !open) {
            // Nothing shows now, so nothing is counted any more.
            if let Ok(mut shared) = self.shared.lock() {
                shared.home.count = None;
                shared.home.close_wanted = hidden;
            }
        }
        if !live && hidden {
            host::show_window(ID, window::WINDOW_ID);
        }
        if !live && !open {
            self.rest();
        }
        self.publish_tray();
    }

    fn set_timer(&mut self, on: bool) {
        if on == self.home.timer || self.home.hwnd == 0 {
            return;
        }
        self.home.timer = on;
        let every = claude_sessions::READ_EVERY.as_millis() as u32;
        unsafe {
            if on {
                SetTimer(self.home.hwnd as HWND, TIMER_ID, every, None);
            } else {
                KillTimer(self.home.hwnd as HWND, TIMER_ID);
            }
        }
    }

    /// Nothing shows and nothing needs the reading any more: the servers
    /// stop and the lists of open chats are emptied.
    fn rest(&mut self) {
        if let Ok(mut state) = self.home.state.lock() {
            state.servers = Deck::default();
            state.projects = super::projects::Projects::default();
            super::no_windows::let_go(&mut state);
        }
        claude_windows::set_wanted(false);
        engine().unwatched(false);
        engine().watch(&[]);
        claude_windows::clear();
    }

    pub(super) fn on_tray_timer(&mut self, msg: u32, wparam: usize) {
        if msg == WM_TIMER && wparam == TIMER_ID {
            read_while_hidden(&self.shared, &self.home.state);
            self.publish_tray();
        }
    }

    /// Shows what the window or the timer counted: on Fleet's own
    /// icon while it lives in the tray, else in WinCraft's tooltip as
    /// before.
    pub(super) fn publish_tray(&mut self) {
        let (live, count_on, count) = match self.shared.lock() {
            Ok(shared) => (
                shared.settings.tray_home && self.home.running,
                shared.settings.tray_count,
                shared.home.count,
            ),
            Err(_) => return,
        };
        let wincraft_tip = match (live, count) {
            (false, Some(count)) => super::inbox::icons::tray_tip(count_on, count),
            _ => None,
        };
        if wincraft_tip != self.home.tip_set {
            self.home.tip_set = wincraft_tip.clone();
            host::set_tray_tip(wincraft_tip);
        }
        let own = live.then(|| OwnTray {
            icon: taskbar::tray_icon(),
            tip: tip(count_on, count),
            badge: badge(count_on, count),
        });
        if own != self.home.own_set {
            self.home.own_set = own.clone();
            host::set_own_tray(ID, own);
        }
    }

    pub(super) fn tray_menu(&self) -> Vec<MenuItem> {
        match self.shared.lock() {
            Ok(shared) => menu(shown(&shared), shared.settings.mini, super::is_the_app()),
            Err(_) => Vec::new(),
        }
    }

    /// Whether the user sees the window: open, not in the tray and not
    /// minimised.
    pub(super) fn window_shows(&self) -> bool {
        if !self.shared.lock().is_ok_and(|shared| shown(&shared)) {
            return false;
        }
        let window = self.home.state.lock().map_or(0, |state| state.window);
        window == 0 || unsafe { IsIconic(window as HWND) } == 0
    }

    /// The id of the chat picked in the list, else `NO_CHAT`.
    pub(super) fn picked_id(&self) -> String {
        let state = self.home.state.lock();
        match state.as_ref().map(|state| &state.selected) {
            Ok(Some(window::Pick::Chat(id))) => id.clone(),
            _ => NO_CHAT.to_string(),
        }
    }

    /// The command that turns the taskbar button on or off, and saves it.
    pub(super) fn flip_button(&self) {
        let (key, on) = {
            let Ok(mut shared) = self.shared.lock() else {
                return;
            };
            let button = !shared.settings.taskbar_button;
            shared.settings.taskbar_button = button;
            if is_the_app() {
                (BUTTON_KEY, button)
            } else {
                shared.settings.tray_home = !button;
                (LIVE_KEY, !button)
            }
        };
        host::save_setting(ID, key, Value::Bool(on));
    }

    /// A left click: the same toggle as the hotkey.
    pub(super) fn tray_click(&mut self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.home.from_tray = true;
        }
        self.open();
    }

    pub(super) fn tray_pick(&mut self, id: u32) {
        match id {
            MENU_SHOW => {
                if let Ok(mut shared) = self.shared.lock() {
                    shared.keep_open = true;
                }
                self.open();
            }
            MENU_INBOX => {
                if let Ok(mut shared) = self.shared.lock() {
                    shared.waits_wanted = true;
                    shared.keep_open = true;
                }
                self.open();
            }
            MENU_HIDE => {
                if let Ok(mut shared) = self.shared.lock() {
                    shared.home.hide_wanted = true;
                }
                self.open();
            }
            MENU_MINI => self.on_hotkey(ACTION_MINI),
            MENU_QUICK => self.on_palette_command(COMMAND_QUICK),
            MENU_SETTINGS => host::show_plugin_page(ID),
            _ => {}
        }
    }
}

mod unchanged;

pub use unchanged::Built;

/// The timer's work: while Fleet lives in the tray and its window is
/// not shown, read the chats and the servers as the window would, and
/// count what waits. The window, when it shows, does this itself.
fn read_while_hidden(shared: &Arc<Mutex<Shared>>, state: &Arc<Mutex<DeckUi>>) {
    read_while_hidden_with(
        shared,
        state,
        || {
            claude_windows::set_wanted(true);
            engine().unwatched(true);
            host::read_claude_chats();
        },
        |state, settings| {
            state.servers.tick(&settings.servers, Arc::new(|| {}));
            state.projects.tick(settings.projects, Arc::new(|| {}));
            state.servers.cold.set(settings.cold_ms());
            // Hidden, the setting is the order, unless the window has a
            // change it did not send yet.
            if !state.favorites.changed {
                state.favorites.list.clone_from(&settings.favorites);
                super::favorites::sync_quick(state, &settings.favorites);
            }
            unchanged::build_when_new(state, settings, |state| {
                let now = claude_sessions::now_ms();
                reading::read_hidden(state, settings.cold_ms(), settings.only_open);
                window::build(state, settings, now);
            });
            let lines = Arc::clone(&state.cache.lines);
            front::follow(state, &lines);
            super::inbox::icons::counts(state)
        },
    );
}

/// `read_chats` lists windows, and a window of the UI thread answers only
/// when that thread runs. So it runs with no Fleet lock held: the UI
/// thread may wait for one (the hang of 0.20.131).
fn read_while_hidden_with(
    shared: &Mutex<Shared>,
    state: &Mutex<DeckUi>,
    read_chats: impl FnOnce(),
    count: impl FnOnce(&mut DeckUi, &super::Settings) -> Counts,
) {
    let settings = match shared.lock() {
        Ok(shared) if shared.settings.tray_home && !shown(&shared) => shared.settings.clone(),
        _ => return,
    };
    read_chats();
    let count = {
        let Ok(mut state) = state.lock() else {
            return;
        };
        count(&mut state, &settings)
    };
    if let Ok(mut shared) = shared.lock() {
        shared.home.count = Some(count);
    }
}

/// What `open` does first, on the UI thread: a hide or a close the plugin
/// asked for. True when that was all.
pub(super) fn open_asked(shared: &mut Shared, state: &mut DeckUi) -> bool {
    if std::mem::take(&mut shared.home.close_wanted) {
        if shared.home.hidden {
            shared.home.hidden = false;
            shared.open = false;
            window::forget(state);
        }
        return true;
    }
    if std::mem::take(&mut shared.home.hide_wanted) {
        if shown(shared) {
            hide(shared, state);
        }
        return true;
    }
    false
}

/// Whether the window counts as in front for the toggle.
pub(super) fn in_front_now(shared: &mut Shared, state: &DeckUi) -> bool {
    let from_tray = std::mem::take(&mut shared.home.from_tray);
    if !shown(shared) {
        return false;
    }
    let front = claude_windows::foreground();
    let taskbar = matches!(
        windows_list::class_name(front as HWND).as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
    );
    in_front(state.window, front, taskbar, state.front_seen, from_tray)
}

/// Hides the window to the tray: its place, tab and selection stay.
pub(super) fn hide(shared: &mut Shared, state: &mut DeckUi) {
    state.closed = false;
    if state.window == 0 {
        return;
    }
    window::keep_place(state);
    window::commit(state);
    super::chat_tabs::save_now(state);
    unsafe { ShowWindow(state.window as HWND, SW_HIDE) };
    front::stop();
    shared.home.hidden = true;
    state.page.let_go();
    state.chat_tabs.let_go();
    log::info!("Fleet: hidden in the tray");
}

/// Fleet notes its first start in this file of its own.
const STARTED: &str = "started";

/// Whether the app starts for the first time ever: then it opens its window,
/// as an icon in the tray alone looks as if nothing happened. True once per
/// data folder. A folder with a list or a window place in it was used before
/// this note existed. Without the note it would open at every start, so a
/// folder that cannot be written counts as used.
pub(super) fn first_start(own: &Path) -> bool {
    let has = |part: &str| renamed::file_in(own, part).exists();
    if has(STARTED) {
        return false;
    }
    let used = has("list") || has("place");
    if let Err(err) = config::write_atomic(&renamed::file_in(own, STARTED), "{}") {
        log::warn!("Fleet: could not note its first start: {err}");
        return false;
    }
    !used
}

/// Shows the hidden window again where it was. True when it was hidden.
pub(super) fn unhide(shared: &mut Shared, state: &mut DeckUi) -> bool {
    if !std::mem::take(&mut shared.home.hidden) {
        return false;
    }
    // Shown covered by the main frame, as Windows dropped its picture.
    state.reveal = Reveal::Hidden;
    true
}

/// The × with the setting on: hide instead.
pub(super) fn hides_instead(shared: &mut Shared, state: &mut DeckUi) -> bool {
    if !shared.settings.tray_home || state.window == 0 {
        return false;
    }
    hide(shared, state);
    true
}

/// The minimise button: to the tray only when no taskbar button would be
/// left to bring the window back.
pub(super) fn minimise_hides(shared: &mut Shared, state: &mut DeckUi) -> bool {
    !shared.settings.taskbar_button && hides_instead(shared, state)
}

/// "Show in the taskbar and Alt+Tab" as a command, in the words of the
/// setting this app has for it.
pub(super) fn button_command() -> PaletteCommand {
    let (name, label, hint) = if is_the_app() {
        (
            "taskbar-button",
            "Fleet: Show in the taskbar and Alt+Tab",
            "Give Fleet's window a taskbar button and an Alt+Tab entry, or take them away",
        )
    } else {
        (
            "live-in-tray",
            "Fleet: Live in the tray",
            "Take Fleet's window out of the taskbar and Alt+Tab, or put it back",
        )
    };
    PaletteCommand {
        id: COMMAND_BUTTON,
        name,
        risk: Risk::Low,
        label,
        hint,
        words: "taskbar alt tab button switcher hide show",
        confirm: "",
        list: false,
        toggle: None,
    }
}

/// Gives the window the style the settings ask for: a tool window with no
/// taskbar button and no Alt+Tab entry while it lives only in the tray, else
/// its own taskbar button. Runs before the window is shown the first time, so
/// no button comes and goes, and on every frame of it. It reads the real
/// style, because winit writes its own whenever one of its window flags
/// changes, for example the pin (`off_taskbar` holds the tray style then).
/// Only a style that really differs is set again: a window on screen is
/// hidden and shown once so the taskbar sees it, covered so that it does
/// not show white. True when it was. A test copy never has a button.
pub(super) fn keep_style(shared: &mut Shared, hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    let live = !shared.settings.taskbar_button || off_taskbar::quiet();
    let handle = hwnd as HWND;
    let style = unsafe { GetWindowLongPtrW(handle, GWL_EXSTYLE) } as u32;
    let plan = style_plan(shared.home.styled, hwnd, live, style);
    shared.home.styled = Some((hwnd, live));
    if plan.taskbar && !live {
        off_taskbar::keep(hwnd, false);
    }
    if plan.lost {
        log::info!("Fleet: Windows lost the tray window style; put back");
    }
    let visible = plan.set && unsafe { IsWindowVisible(handle) } != 0;
    // Windows gives the keyboard to the next window when this one hides, and
    // puts that one above it.
    let front = visible && unsafe { GetForegroundWindow() } == handle;
    if plan.set {
        unsafe {
            if visible {
                reveal::cover(hwnd);
                ShowWindow(handle, SW_HIDE);
            }
            SetWindowLongPtrW(handle, GWL_EXSTYLE, ex_style(style, live) as isize);
            SetWindowPos(
                handle,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    if plan.taskbar && live {
        off_taskbar::keep(hwnd, true);
    }
    if plan.taskbar {
        // A test copy does the same work, so its times stay comparable.
        if shared.settings.taskbar_button {
            taskbar::own_button(hwnd);
        } else {
            taskbar::release(hwnd);
        }
    }
    if visible {
        unsafe {
            ShowWindow(handle, SW_SHOWNA);
            if front {
                SetForegroundWindow(handle);
            }
        }
    }
    visible
}

/// Puts the window on top, or takes it off, when the pin changed. This is
/// done here and not with egui's window level: winit rewrites the whole
/// window style for a new level, which drops the tray style, and putting
/// that back needs a hide and show, so the window blinked on every pin.
/// `SetWindowPos` changes only the level.
pub(super) fn keep_level(shared: &mut Shared, hwnd: isize, on_top: bool) {
    if hwnd == 0 || !level_changed(shared.home.leveled, hwnd, on_top) {
        return;
    }
    shared.home.leveled = Some((hwnd, on_top));
    let after = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe {
        SetWindowPos(
            hwnd as HWND,
            after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// A new window, or the pin flipped since the level was set last.
pub(super) fn level_changed(last: Option<(isize, bool)>, hwnd: isize, on_top: bool) -> bool {
    last != Some((hwnd, on_top))
}

#[cfg(test)]
mod tests;
