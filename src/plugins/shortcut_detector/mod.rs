mod answer;
pub mod known;
mod known_apps;
mod lnk;
mod nearby;
mod owners;
mod powertoys;
mod press;
pub mod probe;
mod rows;
mod shared;
pub(crate) mod window;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_NOREPEAT, MOD_WIN};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, HWND_MESSAGE, WNDCLASSW,
};

use crate::core::app::Name;
use crate::core::traits::{
    FieldKind, HostContext, Hotkey, HotkeyAction, PluginMetadata, PluginWindow, SettingField,
    TrayAction, WinCraftPlugin,
};
use crate::core::ui_bridge::ActionKind;
use crate::core::{host, instance, shortcuts, wide};

use shared::{Handle, WM_APP_SCAN};

const ID: &str = "shortcut_detector";
pub(crate) static CLASS_NAME: Name = Name::new(|app| app.class("ShortcutDetector"));
const ACTION_OPEN: u32 = 1;
const OPEN_ACTION: &str = "open_window";
/// The default before 0.20.16, which QuickJump took over.
const OLD_OPEN_KEYS: &str = "Win+Alt+Q";
const OPEN_KEYS: &str = "Win+Alt+S";
/// Written once the old default was looked at, so a user who later picks
/// Win+Alt+Q again keeps it.
const MOVED_NOTE: &str = "open_window_moved";

/// A stored key equal to the old default was never a choice, so it takes
/// the new default, once. Returns whether it moved.
fn move_old_default(hotkeys: &mut BTreeMap<String, String>, settings: &mut Value) -> bool {
    if settings.get(MOVED_NOTE).and_then(Value::as_bool) == Some(true) {
        return false;
    }
    if let Some(object) = settings.as_object_mut() {
        object.insert(MOVED_NOTE.to_string(), Value::Bool(true));
    }
    let old = hotkeys
        .get(OPEN_ACTION)
        .is_some_and(|keys| shortcuts::same_text(keys, OLD_OPEN_KEYS));
    if old {
        hotkeys.insert(OPEN_ACTION.to_string(), OPEN_KEYS.to_string());
    }
    old
}

thread_local! {
    /// What the plugin's window procedure writes a finished scan into.
    static SCANNER: RefCell<Option<Handle>> = const { RefCell::new(None) };
}

#[derive(Default)]
pub struct ShortcutManager {
    shared: Handle,
    show_free_by_default: bool,
}

impl ShortcutManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows the window, and asks for a scan when it was closed. It must stay
    /// this cheap: the host calls it with its own state mutably borrowed, so
    /// anything that reads the host back - the scan does - has to wait for
    /// its own message. A second open only brings the window to the front.
    fn open(&mut self) {
        if let Ok(mut shared) = self.shared.lock() {
            if !shared.open {
                shared.open = true;
                shared.show_free = self.show_free_by_default;
                shared.ask_scan();
            }
        }
        host::show_window(ID, window::WINDOW_ID);
    }
}

/// The `--hotkey-verdict` answer for one combination: the probe, then the
/// owners read from shortcut files, known apps and PowerToys' settings.
pub fn cli_verdict(owners: &owners::Owners, hotkey: Hotkey) -> String {
    let mut entry = probe::verdict(std::ptr::null_mut(), hotkey, &[]);
    owners.apply(&mut entry);
    probe::verdict_text(&entry)
}

/// `cli_verdict` for `wincraft hotkey set`: the status ("free", "app",
/// "windows", "wincraft"), who holds the keys, and the line.
pub fn cli_check(owners: &owners::Owners, hotkey: Hotkey) -> (String, String, String) {
    let mut entry = probe::verdict(std::ptr::null_mut(), hotkey, &[]);
    owners.apply(&mut entry);
    (
        entry.status.label().to_lowercase(),
        entry.owner().to_string(),
        probe::verdict_text(&entry),
    )
}

/// Reads the owners once for a run of `cli_verdict` calls.
pub fn cli_owners() -> owners::Owners {
    owners::Owners::collect()
}

fn run_scan(hwnd: HWND) {
    let Some(handle) = SCANNER.with(|cell| cell.borrow().clone()) else {
        return;
    };
    // F5 pressed twice quickly posts twice; one scan answers both.
    if !handle.lock().is_ok_and(|shared| shared.scanning) {
        return;
    }
    // Safe here: this runs straight from the message loop, so no host borrow is
    // on the stack and the read-only accessor cannot panic.
    let mine = host::registered_hotkeys();
    let result = probe::scan(hwnd, &mine, owners::Owners::collect());
    log::info!("shortcut scan: {}", result.status_line());
    if let Ok(mut shared) = handle.lock() {
        shared.scan = Some(Arc::new(result));
        shared.mine = mine;
        shared.scanning = false;
    };
}

unsafe extern "system" fn scanner_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_APP_SCAN {
        run_scan(hwnd);
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// A message-only window: the probe registers each combination to it, and
/// the window on the UI thread wakes the plugin through it.
fn create_window() -> Result<HWND, String> {
    let hinstance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let name = wide(&instance::name(&CLASS_NAME));
    let mut class: WNDCLASSW = unsafe { std::mem::zeroed() };
    class.lpfnWndProc = Some(scanner_proc);
    class.hInstance = hinstance;
    class.lpszClassName = name.as_ptr();
    // Fails harmlessly with "class already exists" after a restart.
    unsafe { RegisterClassW(&class) };
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            name.as_ptr(),
            wide("ShortcutManager").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        return Err("could not create its window".to_string());
    }
    Ok(hwnd)
}

impl WinCraftPlugin for ShortcutManager {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            id: "shortcut_detector",
            name: "ShortcutManager",
            description: "See which global key combinations are taken and by whom, test a shortcut before you assign it, and change it.",
            author: "community",
            version: "1.1.0",
            readme: include_str!("README.md"),
            category: "Keyboard",
            icon: None,
            thumbnail: None,
        }
    }

    fn default_settings(&self) -> serde_json::Value {
        serde_json::json!({ "show_free_by_default": false })
    }

    fn settings_fields(&self) -> Vec<SettingField> {
        vec![SettingField {
            key: "show_free_by_default",
            label: "Show free combinations",
            help: "Start with every untaken combination already listed.",
            kind: FieldKind::Toggle,
        }]
    }

    fn on_settings_changed(&mut self, settings: &serde_json::Value) -> bool {
        self.show_free_by_default = settings
            .get("show_free_by_default")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        if let Ok(mut shared) = self.shared.lock() {
            shared.show_free = self.show_free_by_default;
        }
        true
    }

    fn init(&mut self, ctx: &HostContext) -> Result<(), String> {
        self.show_free_by_default = ctx
            .settings
            .get("show_free_by_default")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        let hwnd = create_window()?;
        if let Ok(mut shared) = self.shared.lock() {
            shared.plugin_window = hwnd as isize;
        }
        SCANNER.with(|cell| *cell.borrow_mut() = Some(self.shared.clone()));
        Ok(())
    }

    fn hotkey_actions(&self) -> Vec<HotkeyAction> {
        vec![HotkeyAction {
            id: ACTION_OPEN,
            name: OPEN_ACTION,
            label: "Open shortcut manager",
            default: Hotkey {
                modifiers: MOD_NOREPEAT | MOD_WIN | MOD_ALT,
                vk: u32::from(b'S'),
            },
        }]
    }

    fn migrate_hotkeys(&self, hotkeys: &mut BTreeMap<String, String>, settings: &mut Value) {
        if move_old_default(hotkeys, settings) {
            log::info!(
                "shortcut_detector open_window was the old default {OLD_OPEN_KEYS}; now {OPEN_KEYS}, so QuickJump can use {OLD_OPEN_KEYS}"
            );
        }
    }

    fn on_hotkey(&mut self, action_id: u32) {
        if action_id == ACTION_OPEN {
            self.open();
        }
    }

    /// Called ShortcutDetector before 0.20.73: the old word still finds it.
    fn search_words(&self, _kind: ActionKind, action_id: u32) -> &'static str {
        if action_id == ACTION_OPEN {
            "detector"
        } else {
            ""
        }
    }

    fn tray_actions(&self) -> Vec<TrayAction> {
        vec![TrayAction {
            id: ACTION_OPEN,
            label: "Shortcut manager",
        }]
    }

    fn on_tray_action(&mut self, action_id: u32) {
        if action_id == ACTION_OPEN {
            self.open();
        }
    }

    fn windows(&self) -> Vec<Box<dyn PluginWindow>> {
        vec![Box::new(window::DetectorWindow::new(self.shared.clone()))]
    }

    fn teardown(&mut self) {
        SCANNER.with(|cell| *cell.borrow_mut() = None);
        if let Ok(mut shared) = self.shared.lock() {
            if shared.plugin_window != 0 {
                unsafe { DestroyWindow(shared.plugin_window as HWND) };
            }
            *shared = shared::Shared::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(keys: &str) -> BTreeMap<String, String> {
        BTreeMap::from([(OPEN_ACTION.to_string(), keys.to_string())])
    }

    #[test]
    fn the_old_default_moves_once_and_a_chosen_key_stays() {
        let mut hotkeys = stored("Win+Alt+Q");
        let mut settings = serde_json::json!({});
        assert!(move_old_default(&mut hotkeys, &mut settings));
        assert_eq!(hotkeys[OPEN_ACTION], "Win+Alt+S");
        // Picked again later, it is a choice and stays.
        let mut again = stored("win+alt+q");
        assert!(!move_old_default(&mut again, &mut settings));
        assert_eq!(again[OPEN_ACTION], "win+alt+q");

        let mut custom = stored("Win+Alt+F12");
        assert!(!move_old_default(&mut custom, &mut serde_json::json!({})));
        assert_eq!(custom[OPEN_ACTION], "Win+Alt+F12");
        let mut none = stored("");
        assert!(!move_old_default(&mut none, &mut serde_json::json!({})));
        assert_eq!(none[OPEN_ACTION], "");
    }

    #[test]
    fn the_old_name_still_finds_the_open_command() {
        let plugin = ShortcutManager::new();
        assert_eq!(plugin.metadata().name, "ShortcutManager");
        assert_eq!(
            plugin.metadata().id,
            "shortcut_detector",
            "saved settings keep working"
        );
        let words = plugin.search_words(ActionKind::Hotkey, ACTION_OPEN);
        assert!(words.split(' ').any(|word| word == "detector"));
        assert!(crate::ui::fuzzy::score_words("detector", words).is_some());
        assert_eq!(plugin.search_words(ActionKind::Hotkey, 99), "");
    }

    #[test]
    fn the_default_is_win_alt_s() {
        let action = &ShortcutManager::new().hotkey_actions()[0];
        assert_eq!(crate::core::hotkeys::format(action.default), OPEN_KEYS);
    }
}
