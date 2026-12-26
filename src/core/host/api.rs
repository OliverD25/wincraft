use super::*;
use crate::core::app::app;
use windows_sys::Win32::UI::WindowsAndMessaging::{BringWindowToTop, GetAncestor, GA_ROOTOWNER};

/// Shows a tray balloon for a plugin. Safe to call from any plugin callback.
pub fn notify(title: &str, text: &str) {
    NOTICES.with(|queue| {
        queue
            .borrow_mut()
            .push((title.to_string(), text.to_string()))
    });
    plugin_changed();
}

/// Whether the detailed log is on. A plugin checks it before it gathers
/// anything costly for a line. Safe to call from any thread.
pub fn detailed_on() -> bool {
    crate::core::detailed::on()
}

/// One key event a plugin's keyboard hook saw, for the detailed log: build
/// it only when `detailed_on()` is true, then `.write(&decision)`.
pub use crate::core::detailed::KeyEvent as DetailedKey;

/// Writes one line to the detailed log: `host::detailed(format_args!(...))`.
/// The text is formatted only while the log is on, and the call never
/// waits for a file, so a keyboard hook's callback may use it. Safe to
/// call from any thread.
pub fn detailed(args: std::fmt::Arguments) {
    crate::core::detailed::write_args(args);
}

/// Sets the tray icon's tooltip, or with None puts the plain name back.
/// Safe to call from any plugin callback.
pub fn set_tray_tip(tip: Option<String>) {
    TRAY_TIP.with(|cell| *cell.borrow_mut() = Some(tip));
    plugin_changed();
}

/// Reads which Claude chats have a window open and which of those wait,
/// for Fleet while its window is hidden in the tray (the window asks
/// with `HostRequest::FleetRefresh` while it shows). Only reads.
/// Host thread only.
pub fn read_claude_chats() {
    super::claude::publish_chat_windows();
}

/// Opens the palette as a one-line box that asks the user `prompt`; the
/// answer comes back to the plugin it names, through `on_prompt_answer`.
/// Safe to call from any plugin callback.
pub fn ask(prompt: Prompt) {
    PROMPT.with(|cell| *cell.borrow_mut() = Some(prompt));
    plugin_changed();
}

/// Opens the palette with `text` in its box, as if typed, prefix and all,
/// such as a scope word and a space to search one provider. Nothing runs.
/// Safe to call from any plugin callback.
pub fn open_palette_with(text: &str) {
    PALETTE_TEXT.with(|cell| *cell.borrow_mut() = Some(text.to_string()));
    plugin_changed();
}

/// The Arrange strip's hotkey was pressed: wait for a taskbar number, or on
/// a second press open the strip for the window in front. Call it from
/// `on_hotkey`. Safe to call from any plugin callback.
pub fn arrange_hotkey() {
    ARRANGE_HOTKEY.with(|cell| cell.set(true));
    plugin_changed();
}

/// Opens the Arrange windows list. Safe to call from any plugin callback.
pub fn open_arrange() {
    ARRANGE_WANTED.with(|cell| cell.set(true));
    plugin_changed();
}

/// Opens the Arrange strip on `app`, centred above its taskbar button at
/// `button` (left, top, right, bottom in physical pixels), without taking
/// the keyboard from the window in front. Safe to call from any callback.
pub fn open_arrange_at(app: String, button: [i32; 4]) {
    open_timing::begin("hover", false);
    ARRANGE_ANCHOR.with(|cell| *cell.borrow_mut() = Some((app, button)));
    open_arrange();
}

/// Win and `digit` were pressed and a plugin's keyboard hook kept them:
/// the strip for that taskbar button, even for an app with one window.
/// `again` is the same digit once more while Win stayed down, which picks
/// the next card of an open strip. A button whose app has no window goes
/// back to Windows. Safe to call from any callback, a hook's too.
pub fn open_taskbar_button(digit: u8, again: bool) {
    WIN_DIGITS.with(|queue| queue.borrow_mut().push((digit, again)));
    plugin_changed();
}

/// The host window, for the calls that other threads may make.
pub(super) static HOST_HWND: AtomicIsize = AtomicIsize::new(0);

/// `open_taskbar_button` from any thread: for a keyboard hook that runs on
/// a thread of its own, so it answers Windows at once however busy the
/// host is.
pub fn post_taskbar_button(digit: u8, again: bool) {
    let hwnd = HOST_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe {
            PostMessageW(
                hwnd as HWND,
                WM_APP_WIN_DIGIT,
                usize::from(digit),
                isize::from(again),
            )
        };
    }
}

/// A Windows key went down, from a keyboard hook on a thread of its own:
/// the host gathers WindowDeck's windows, so a digit that follows opens it
/// without waiting for them.
pub fn post_win_down() {
    let hwnd = HOST_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd as HWND, WM_APP_WIN_DOWN, 0, 0) };
    }
}

/// Wakes the plugins on the host thread from a thread of their own: every
/// plugin that is on gets `on_windows_message(PLUGIN_POST, id, 0)` soon.
/// `id` says whose work is ready; pick one as unlikely to clash as a timer
/// id. Safe to call from any thread; does nothing before the host is up.
pub fn post_to_plugins(id: usize) {
    let hwnd = HOST_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd as HWND, PLUGIN_POST, id, 0) };
    }
}

/// `plugin_changed` for any thread.
pub fn post_plugin_changed() {
    let hwnd = HOST_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd as HWND, WM_APP_PLUGIN, 0, 0) };
    }
}

/// This app's host window, for any thread; 0 before there is one.
pub fn own_window() -> isize {
    HOST_HWND.load(Ordering::Relaxed)
}

/// A Windows key let go, from a keyboard hook on a thread of its own:
/// `alone` when no other key went down while it was held. Win pressed and
/// let go alone closes an open WindowDeck, and Start opens as usual.
pub fn post_win_released(alone: bool) {
    let hwnd = HOST_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd as HWND, WM_APP_WIN_UP, usize::from(alone), 0) };
    }
}

/// The UI's channel, for the calls that go straight to the UI thread from
/// any thread, past a host thread that may be busy.
pub(super) static TO_UI: std::sync::OnceLock<Arc<UiChannel>> = std::sync::OnceLock::new();

/// Hands a key to the open strip, as if typed in it: for the hover strip's
/// keyboard hook, while the mouse is in the strip. Goes straight to the UI
/// thread. Safe to call from any thread, but it may wait a moment for the
/// UI, so a hook's callback hands it to a thread of its own.
pub fn route_arrange_key(key: crate::core::ui_bridge::ArrangeKey) {
    if let Some(to_ui) = TO_UI.get() {
        to_ui.send(UiCommand::ArrangeKey(key));
    }
}

/// Tells the strip whether keys go to it now, so it can say so on screen.
/// Safe to call from any thread.
pub fn arrange_keys_routed(on: bool) {
    if let Some(to_ui) = TO_UI.get() {
        to_ui.send(UiCommand::ArrangeKeysRouted(on));
    }
}

/// Closes the Arrange strip if it is open. Safe to call from any callback.
pub fn close_arrange() {
    ARRANGE_CLOSE.with(|cell| cell.set(true));
    plugin_changed();
}

/// Opens one of the plugin's own windows (see `WinCraftPlugin::windows`),
/// or brings it back if it is open. Safe to call from any callback.
pub fn show_window(plugin: &str, window: &str) {
    WINDOWS_WANTED.with(|queue| {
        queue
            .borrow_mut()
            .push((plugin.to_string(), Some(window.to_string()), true))
    });
    plugin_changed();
}

/// Changes one of a plugin's own settings and saves it, as if the user had
/// changed it on the plugin's page; the plugin hears of it through
/// `on_settings_changed`. Safe to call from any callback.
pub fn save_setting(plugin: &str, key: &str, value: Value) {
    SETTINGS_WANTED.with(|queue| {
        queue
            .borrow_mut()
            .push((plugin.to_string(), key.to_string(), value))
    });
    plugin_changed();
}

/// True in a test instance started with `--allow-hide-popup`: WindowDeck's
/// hover strip may hide Windows' taskbar preview, which a test instance
/// otherwise never touches.
pub fn allow_hide_popup() -> bool {
    ALLOW_HIDE_POPUP.load(Ordering::Relaxed)
}

/// Goes up each time a window came or went, after which the taskbar's
/// buttons may have moved. Safe to call from any thread.
pub fn taskbar_button_changes() -> u64 {
    super::taskbar_cache::changes()
}

/// Sends the Arrange strip fresh data if it is open, for changes that show
/// a moment after the plugin made them. Safe to call from any callback.
pub fn refresh_arrange() {
    ARRANGE_STALE.with(|cell| cell.set(true));
    plugin_changed();
}

pub(super) static QUITTING: AtomicBool = AtomicBool::new(false);

/// True once WinCraft started to quit. A plugin's `teardown` is the same
/// call for "the user switched it off" and "WinCraft quits"; this tells
/// them apart.
pub fn quitting() -> bool {
    QUITTING.load(Ordering::Relaxed)
}

/// Asks the host to send the settings window a fresh snapshot, for example
/// because a plugin's `status` line changed.
pub fn plugin_changed() {
    let hwnd = HOST_WINDOW.with(|cell| cell.get());
    if !hwnd.is_null() {
        unsafe { PostMessageW(hwnd, WM_APP_PLUGIN, 0, 0) };
    }
}

/// The list the ShortcutManager marks as WinCraft's own.
///
/// It takes an immutable borrow, so calling it while the host is mutably
/// borrowed panics instead of quietly misbehaving. That is the re-entrancy rule
/// with teeth: a plugin may call this from its own WndProc, never from inside
/// on_hotkey or on_tray_action.
pub fn registered_hotkeys() -> Vec<(String, String, Hotkey)> {
    HOST.with(|cell| {
        let borrowed = cell.borrow();
        borrowed
            .as_ref()
            .map(|host| {
                let mut found = host.plugins.registered();
                found.extend(host.shortcut_keys.iter().filter(|(_, _, ok)| *ok).map(
                    |(_, press, _)| {
                        let what = if press.seconds.is_empty() {
                            "Shortcut"
                        } else {
                            "Start of a chord"
                        };
                        (app().name.to_string(), what.to_string(), press.hotkey)
                    },
                ));
                found
            })
            .unwrap_or_default()
    })
}

/// The monitor the palette opens on.
pub(super) fn palette_monitor() -> MonitorRect {
    let (x, y) = window_place::opening_point();
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTOPRIMARY) };
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return MonitorRect::default();
    }
    MonitorRect {
        left: info.rcWork.left,
        top: info.rcWork.top,
        right: info.rcWork.right,
        bottom: info.rcWork.bottom,
    }
}

/// Runs on the host thread on purpose. Delivering the hotkey is what gives this
/// process the right to take the foreground, and that right belongs to the
/// thread the hotkey was delivered to.
pub fn bring_to_front(hwnd: HWND) {
    if hwnd.is_null() {
        return;
    }
    if stay_back::on() {
        log::info!("read-only test instance: taking the keyboard for {hwnd:?} skipped");
        return;
    }
    let began = std::time::Instant::now();
    let ms = |began: std::time::Instant| began.elapsed().as_millis();
    let before = unsafe { GetForegroundWindow() };
    // Windows may answer "done" and only flash the taskbar button, so the
    // window really in front is what counts, not the answer.
    if unsafe { SetForegroundWindow(hwnd) } != 0 && in_front(hwnd) {
        log::debug!("took the keyboard for {hwnd:?} at once ({} ms)", ms(began));
        ask_noted(hwnd, before, "SetForegroundWindow 1 at once");
        return;
    }
    let first_error = last_error();
    // Without a hotkey, as when the palette reopens after an update, Windows
    // refuses and only flashes the taskbar button. It allows the process that
    // sent the last input, so send an empty mouse event: no move, no click.
    let sent = send_empty_input();
    if unsafe { SetForegroundWindow(hwnd) } != 0 && in_front(hwnd) {
        log::debug!(
            "took the keyboard for {hwnd:?} after an empty input ({} ms)",
            ms(began)
        );
        ask_noted(
            hwnd,
            before,
            &format!(
                "SetForegroundWindow 0 (error {first_error}), empty input sent {sent}, then 1"
            ),
        );
        return;
    }
    let second_error = last_error();
    log::warn!(
        "Windows did not let {app} take the keyboard",
        app = app().name
    );
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_null() {
        return;
    }
    let other = unsafe { GetWindowThreadProcessId(foreground, std::ptr::null_mut()) };
    let mine = unsafe { GetCurrentThreadId() };
    let attached = unsafe { AttachThreadInput(mine, other, 1) };
    let set = unsafe { SetForegroundWindow(hwnd) };
    unsafe { BringWindowToTop(hwnd) };
    unsafe { SetFocus(hwnd) };
    unsafe { AttachThreadInput(mine, other, 0) };
    if !in_front(hwnd) {
        log::warn!("the window {hwnd:?} did not come to the front; Windows flashed its taskbar button instead");
    }
    ask_noted(
        hwnd,
        before,
        &format!(
            "SetForegroundWindow 0 (error {first_error}), empty input sent {sent}, then 0 (error {second_error}), AttachThreadInput {attached}, then {set}"
        ),
    );
    log::info!(
        "took the keyboard for {hwnd:?} through the other thread's input (attached {attached}, set {set}, {} ms)",
        ms(began)
    );
}

/// Whether `hwnd`, or a window of the same top-level family (its owner or
/// an owned dialog), is the one in front now.
fn in_front(hwnd: HWND) -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.is_null() {
        return false;
    }
    front == hwnd || unsafe { GetAncestor(front, GA_ROOTOWNER) == GetAncestor(hwnd, GA_ROOTOWNER) }
}

/// How many inputs Windows took: 1, or 0 when it refused.
fn send_empty_input() -> u32 {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_MOUSE};
    let mut input: INPUT = unsafe { std::mem::zeroed() };
    input.r#type = INPUT_MOUSE;
    unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) }
}

fn last_error() -> u32 {
    unsafe { windows_sys::Win32::Foundation::GetLastError() }
}

/// For the detailed log: what `bring_to_front` did, so the window-in-front
/// line that follows can say WinCraft asked for it.
fn ask_noted(hwnd: HWND, before: HWND, how: &str) {
    if !crate::core::detailed::on() {
        return;
    }
    crate::core::detailed::watch::note_ask(hwnd, how);
    crate::detailed!(
        "front-ask: {:#x} (in front before: {:#x}): {how}",
        hwnd as isize,
        before as isize
    );
}

/// The palette window is larger than the panel so the shadow fits inside it,
/// which means Windows' own rounded corners and 1 px border would outline the
/// transparent margin rather than the panel. Both are turned off; the panel
/// draws its own.
pub(super) fn clear_system_frame(hwnd: HWND) {
    if hwnd.is_null() {
        return;
    }
    let corners = DWMWCP_DONOTROUND;
    let border = DWMWA_COLOR_NONE;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corners as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&corners) as u32,
        );
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&border) as u32,
        );
    }
}

/// The longest the palette that reopens after an update waits for the app
/// index (about a second at start). After that it opens anyway and fills in
/// when the index arrives.
const REOPEN_WAIT_CAP: std::time::Duration = std::time::Duration::from_secs(2);
const REOPEN_POLL_MS: u32 = 50;

pub(super) fn palette_ready_to_reopen(index_ready: bool, waited: std::time::Duration) -> bool {
    index_ready || waited >= REOPEN_WAIT_CAP
}

/// Opens the palette as soon as the app index is ready, or after the cap.
pub(super) fn reopen_palette_when_ready(hwnd: HWND) {
    REOPEN_SINCE.with(|since| since.set(Some(std::time::Instant::now())));
    unsafe { SetTimer(hwnd, REOPEN_TIMER, REOPEN_POLL_MS, None) };
}

pub(super) fn on_reopen_timer(hwnd: HWND) {
    let Some(began) = REOPEN_SINCE.with(|since| since.get()) else {
        unsafe { KillTimer(hwnd, REOPEN_TIMER) };
        return;
    };
    let index_ready = search::providers::apps::published().is_some();
    if !palette_ready_to_reopen(index_ready, began.elapsed()) {
        return;
    }
    unsafe { KillTimer(hwnd, REOPEN_TIMER) };
    REOPEN_SINCE.with(|since| since.set(None));
    log::info!(
        "palette reopens after the update, {} ms after start (app index ready: {index_ready})",
        began.elapsed().as_millis()
    );
    show_palette();
}

pub(super) fn show_palette() {
    if !app().has_palette {
        return;
    }
    search::actions::remember_front();
    let palette = with_host(|host| {
        host.to_ui.send(UiCommand::ShowPalette(palette_monitor()));
        host.palette_hwnd
    });
    if let Some(hwnd) = palette {
        bring_to_front(hwnd);
    }
    with_host(|host| host.palette_opened());
}

pub(super) fn open_shortcut_detector() {
    run_tray_action(DETECTOR_ID, DETECTOR_OPEN_ACTION);
}

/// Runs a tray action of the plugin `id`, when it is on.
pub(super) fn run_tray_action(id: &str, action: u32) {
    with_host(|host| {
        let slot = host
            .plugins
            .slots
            .iter_mut()
            .find(|slot| slot.enabled && slot.plugin.metadata().id == id);
        match slot {
            Some(slot) => slot.plugin.on_tray_action(action),
            None => log::info!("no enabled {id} plugin to open"),
        }
    });
}

pub(super) fn open_in_notepad(path: &std::path::Path) {
    let args = wide(&format!("\"{}\"", path.display()));
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wide("open").as_ptr(),
            wide("notepad.exe").as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
}
