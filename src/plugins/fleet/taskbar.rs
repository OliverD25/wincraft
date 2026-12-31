//! Fleet's own taskbar button. Its main window gets an AppUserModelID
//! of its own, so Windows shows it as a button apart from WinCraft's other
//! windows. Mini mode's hover window stays out of the taskbar.

use std::sync::{Arc, Mutex, OnceLock};

use windows_sys::Win32::Foundation::HWND;

use crate::core::app::{app, Name};
use crate::core::{appid, ico, instance, plugin_tray};

use super::{brand, is_the_app};

pub mod overlay;

/// The taskbar's name for Fleet's window; a test copy adds its suffix,
/// so its button never joins the real Fleet's.
pub(crate) static APP_ID: Name = Name::new(|app| format!("{}.Fleet", app.name));

pub fn app_id() -> String {
    instance::name(&APP_ID)
}

/// The one place that picks the icon of Fleet's window and taskbar
/// button: the .ico file the taskbar takes it from, and the picture egui
/// gives the window when it is made. Both are made from
/// `design/fleet/logo-chats.svg` by `tools/fleet-icon.py`.
const ICON_FILE: &[u8] = include_bytes!("icon/fleet.ico");
const ICON_RGBA: &[u8] = include_bytes!("icon/fleet-64.rgba");
const ICON_SIDE: u32 = 64;

/// Where the deck is the whole app, its window carries the app's own icon.
fn icon_file() -> &'static [u8] {
    if is_the_app() {
        app().icon_file
    } else {
        ICON_FILE
    }
}

pub fn window_icon() -> Arc<egui::IconData> {
    static ICON: OnceLock<Arc<egui::IconData>> = OnceLock::new();
    Arc::clone(ICON.get_or_init(|| {
        Arc::new(egui::IconData {
            rgba: if is_the_app() {
                app().window_icon.to_vec()
            } else {
                ICON_RGBA.to_vec()
            },
            width: ICON_SIDE,
            height: ICON_SIDE,
        })
    }))
}

/// Fleet's icon at `size` pixels.
fn sized_icon(size: u32) -> egui::IconData {
    let whole = if is_the_app() {
        app().window_icon
    } else {
        ICON_RGBA
    };
    brand::picture(icon_file(), whole, size)
}

/// The icon next to the clock, at the size Windows shows there.
pub fn tray_icon() -> Arc<egui::IconData> {
    static ICONS: Mutex<Vec<Arc<egui::IconData>>> = Mutex::new(Vec::new());
    let size = plugin_tray::tray_size();
    let mut icons = ICONS.lock().unwrap_or_else(|broken| broken.into_inner());
    if let Some(icon) = icons.iter().find(|icon| icon.width == size) {
        return Arc::clone(icon);
    }
    let icon = Arc::new(sized_icon(size));
    icons.push(Arc::clone(&icon));
    icon
}

/// Gives the window its own taskbar button, with its icon: a button of its
/// own takes the window's big icon, which egui does not set.
pub fn own_button(hwnd: isize) {
    overlay::watch(hwnd);
    ico::set_window_icons(hwnd, icon_file());
    let icon = icon_on_disk();
    let command = relaunch_command();
    let relaunch = match (&icon, &command) {
        (Some(icon), Some(command)) => Some(appid::Relaunch {
            command,
            name: app().list_name,
            icon,
        }),
        _ => None,
    };
    let id = app_id();
    if !appid::set_window_identity(hwnd as HWND, Some((&id, relaunch.as_ref()))) {
        log::warn!("Fleet: could not give its window a taskbar button of its own");
    }
}

/// A pinned button starts WinCraft and opens Fleet.
fn relaunch_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(pin_command(&exe.to_string_lossy()))
}

fn pin_command(exe: &str) -> String {
    let flag = if is_the_app() {
        super::OPEN_FLAG
    } else {
        super::SCENE_FLAG
    };
    format!("\"{exe}\" {flag}")
}

/// A pinned button takes its picture from an icon file, not from the
/// window, so Fleet keeps a copy of its icon in WinCraft's data folder.
fn icon_on_disk() -> Option<String> {
    let name = if is_the_app() {
        app().file("ico")
    } else {
        "fleet.ico".to_string()
    };
    let path = crate::core::config::data_dir().join(name);
    let same = std::fs::read(&path).is_ok_and(|bytes| bytes == icon_file());
    if !same {
        if let Err(err) = std::fs::write(&path, icon_file()) {
            log::warn!("Fleet: could not save its icon for a pinned button: {err}");
            return None;
        }
    }
    Some(format!("{},0", path.display()))
}

/// Takes the ID away before the window closes, as Windows asks.
pub fn release(hwnd: isize) {
    appid::set_window_identity(hwnd as HWND, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::tests::as_app;

    #[test]
    fn the_icon_files_hold_every_size_the_taskbar_and_the_title_use() {
        assert_eq!(ICON_RGBA.len(), (ICON_SIDE * ICON_SIDE * 4) as usize);
        assert_eq!(ico::widths(ICON_FILE), [16, 20, 24, 32, 40, 48, 64, 256]);
        for size in [16, 24, 32, 48, 256] {
            let id = ico::best(&ico::widths(ICON_FILE), size).expect("a picture");
            assert_eq!(
                ico::widths(ICON_FILE)[id - 1],
                size,
                "{size} px is in the file"
            );
            assert!(ico::entry(ICON_FILE, id).is_some());
        }
    }

    #[test]
    fn the_button_has_its_own_id_and_a_test_copy_adds_its_suffix() {
        assert!(app_id().starts_with("WinCraft.Fleet"));
        assert_eq!(
            instance::with_suffix(&APP_ID, "dpitest"),
            "WinCraft.Fleet.dpitest"
        );
    }

    #[test]
    fn a_pinned_button_opens_fleet_with_its_own_name() {
        assert_eq!(
            pin_command(r"C:\Apps\WinCraft\wincraft.exe"),
            r#""C:\Apps\WinCraft\wincraft.exe" --open-fleet"#
        );
        as_app(&crate::FLEET, || {
            assert_eq!(
                pin_command(r"C:\Apps\Fleet\fleet.exe"),
                r#""C:\Apps\Fleet\fleet.exe" --open"#
            );
            assert_eq!(
                ico::widths(icon_file()),
                [16, 20, 24, 32, 40, 48, 64, 256],
                "the app's own icon"
            );
        });
    }
}
