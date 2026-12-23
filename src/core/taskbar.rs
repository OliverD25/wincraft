//! Which app's taskbar button is at a point on the screen, read through UI
//! Automation: Windows 11 draws the taskbar in XAML, so its buttons are not
//! windows of their own.

use std::ffi::c_void;
use std::sync::mpsc;
use std::time::Duration;

use windows_sys::core::{GUID, PWSTR};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::Com::{
    CLSIDFromString, CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED,
};
use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetAncestor, GetCursorPos, WindowFromPoint, GA_ROOT,
};

use crate::core::com;
use crate::core::uia::{self, Automation};
use crate::core::windows_list::class_name;
use crate::core::{from_wide_ptr, wide};

const BUTTON_CLASS: &str = "Taskbar.TaskListButtonAutomationPeer";
const ID_PREFIX: &str = "Appid: ";
/// The point UI Automation reports is usually the button's icon or label,
/// a level or two below the button itself.
const MAX_DEPTH: usize = 5;
const TIMEOUT: Duration = Duration::from_millis(300);
/// Reading every button walks a good part of the taskbar's tree.
const LIST_TIMEOUT: Duration = Duration::from_millis(1000);
/// Enough for the taskbar's tree, which holds the buttons a few levels down.
const LIST_DEPTH: usize = 10;
const LIST_NODES: usize = 3000;

/// The app ID of the taskbar button under the mouse, without the
/// `Appid: ` prefix, or `None` when the mouse is not on an app button.
pub fn app_under_cursor() -> Option<String> {
    let mut point = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut point) } == 0 {
        return None;
    }
    app_at(point.x, point.y)
}

/// The app ID of the taskbar button at a screen point, in physical pixels.
pub fn app_at(x: i32, y: i32) -> Option<String> {
    let receiver = lookup(x, y)?;
    match receiver.recv_timeout(TIMEOUT) {
        Ok(Ok(button)) => button.map(|button| button.app),
        Ok(Err(reason)) => {
            log::debug!("taskbar button lookup failed: {reason}");
            None
        }
        Err(_) => {
            log::debug!("taskbar button lookup gave no answer within {TIMEOUT:?}");
            None
        }
    }
}

/// A taskbar app button: its app ID, without the `Appid: ` prefix, and
/// where it is (left, top, right, bottom in physical pixels).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub app: String,
    pub rect: [i32; 4],
}

/// Where the answer to `lookup` arrives.
pub type Lookup = mpsc::Receiver<Result<Option<Button>, String>>;

/// Starts asking which button is at a point, without waiting for the
/// answer; `None` when the point is not on a taskbar at all. The answer is
/// `Ok(None)` when the point is on a taskbar but not on an app button.
pub fn lookup(x: i32, y: i32) -> Option<Lookup> {
    let point = POINT { x, y };
    if !on_taskbar(point) {
        return None;
    }
    // The caller owns windows and a message loop; asking explorer across
    // processes on a thread of its own means a slow explorer only costs the
    // caller what it chooses to wait, never a hung host.
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("taskbar-point".into())
        .spawn(move || {
            let _ = sender.send(on_worker(point));
        });
    if let Err(err) = spawned {
        log::warn!("could not start the taskbar-point thread: {err}");
    }
    Some(receiver)
}

/// Whether a point is on the main or a secondary taskbar.
pub fn on_taskbar(point: POINT) -> bool {
    let hwnd = unsafe { WindowFromPoint(point) };
    if hwnd.is_null() {
        return false;
    }
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    matches!(
        class_name(root).as_str(),
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}

fn on_worker(point: POINT) -> Result<Option<Button>, String> {
    let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
    if hr < 0 {
        return Err(format!("COM did not start ({})", com::hex(hr)));
    }
    let result = button_at(point);
    unsafe { CoUninitialize() };
    result
}

fn button_at(point: POINT) -> Result<Option<Button>, String> {
    let automation = Automation::new()?;
    let mut element = automation.element_from_point(point.x, point.y)?;
    for _ in 0..MAX_DEPTH {
        if uia::class_name(&element).as_deref() == Some(BUTTON_CLASS) {
            let Some(id) = uia::automation_id(&element) else {
                return Ok(None);
            };
            // A button whose place cannot be read is only as wide as the
            // point, which still names the app.
            let rect = uia::bounding_rect(&element).unwrap_or([
                point.x,
                point.y,
                point.x + 1,
                point.y + 1,
            ]);
            return Ok(Some(Button {
                app: strip_prefix(&id).to_string(),
                rect,
            }));
        }
        match automation.parent(&element) {
            Some(parent) => element = parent,
            None => break,
        }
    }
    Ok(None)
}

/// The app buttons of the main taskbar, left to right, the order Win+number
/// counts them in. Asked on a thread of its own, like `lookup`, and waited
/// for at most a second.
pub fn main_buttons() -> Result<Vec<Button>, String> {
    main_buttons_later(|| {})
        .recv_timeout(LIST_TIMEOUT)
        .map_err(|_| format!("the taskbar gave no list of buttons within {LIST_TIMEOUT:?}"))?
}

/// `main_buttons` without waiting: the list comes on the receiver, and
/// `done` runs on the worker thread once it is there.
pub fn main_buttons_later(
    done: impl FnOnce() + Send + 'static,
) -> mpsc::Receiver<Result<Vec<Button>, String>> {
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("taskbar-buttons".into())
        .spawn(move || {
            let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
            if hr < 0 {
                let _ = sender.send(Err(format!("COM did not start ({})", com::hex(hr))));
            } else {
                let _ = sender.send(list_buttons());
                unsafe { CoUninitialize() };
            }
            done();
        });
    if let Err(err) = spawned {
        log::warn!("could not start the taskbar-buttons thread: {err}");
    }
    receiver
}

fn list_buttons() -> Result<Vec<Button>, String> {
    let tray = unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()) };
    if tray.is_null() {
        return Err("there is no main taskbar".to_string());
    }
    let automation = Automation::new()?;
    let root = automation.element_from_handle(tray)?;
    let mut buttons = Vec::new();
    let mut seen = 0;
    collect_buttons(&automation, &root, 0, &mut seen, &mut buttons);
    buttons.sort_by_key(|button: &Button| (button.rect[0], button.rect[1]));
    Ok(buttons)
}

fn collect_buttons(
    automation: &Automation,
    element: &com::ComPtr,
    depth: usize,
    seen: &mut usize,
    buttons: &mut Vec<Button>,
) {
    *seen += 1;
    if *seen > LIST_NODES {
        return;
    }
    if uia::class_name(element).as_deref() == Some(BUTTON_CLASS) {
        let id = uia::automation_id(element);
        let rect = uia::bounding_rect(element);
        if let (Some(id), Some(rect), Some(false) | None) = (id, rect, uia::is_offscreen(element)) {
            buttons.push(Button {
                app: strip_prefix(&id).to_string(),
                rect,
            });
        }
        return;
    }
    if depth >= LIST_DEPTH {
        return;
    }
    let mut child = automation.first_child(element);
    while let Some(current) = child {
        collect_buttons(automation, &current, depth + 1, seen, buttons);
        child = automation.next_sibling(&current);
    }
}

fn strip_prefix(id: &str) -> &str {
    id.strip_prefix(ID_PREFIX).unwrap_or(id)
}

/// Whether a taskbar button's app ID names the same app as a LayoutKeeper
/// group key: the explicit AppUserModelID, or the lowercased program path
/// of an app without one.
pub fn same_app(taskbar_id: &str, group_key: &str) -> bool {
    same_app_with(taskbar_id, group_key, &known_folder)
}

/// File Explorer's taskbar ID, and the known folder its program is in.
const EXPLORER_ID: &str = "Microsoft.Windows.Explorer";
const WINDOWS_FOLDER: &str = "{F38BF404-1D43-42F2-9305-67DE0B28FC23}";

/// Apps without an explicit ID show their path on the taskbar, sometimes
/// with a known folder written as its GUID: `{6D809377-...}\Surfshark\...`.
fn same_app_with(
    taskbar_id: &str,
    group_key: &str,
    folder: &dyn Fn(&str) -> Option<String>,
) -> bool {
    let id = strip_prefix(taskbar_id);
    let expanded = expand_with(id, folder);
    if expanded.to_lowercase() == group_key.to_lowercase() {
        return true;
    }
    // File Explorer's button has an ID of its own, while its windows name
    // none and are grouped by program path.
    if id.eq_ignore_ascii_case(EXPLORER_ID) {
        return folder(WINDOWS_FOLDER)
            .is_some_and(|at| format!(r"{at}\explorer.exe").eq_ignore_ascii_case(group_key));
    }
    // A Store app's button carries its package's ID, `<family>!<app>`,
    // while its windows often name no ID and are grouped by program path.
    match (id.split_once('!'), package_family(group_key)) {
        (Some((family, _)), Some(from_path)) => family.to_lowercase() == from_path,
        _ => false,
    }
}

/// The package family name (`name_publisher`, lowercased) of a program
/// inside a Store app's folder:
/// `...\WindowsApps\<name>_<version>_<arch>_<resource>_<publisher>\...`.
pub fn package_family(path: &str) -> Option<String> {
    let mut parts = path.split(['\\', '/']);
    parts.find(|part| part.eq_ignore_ascii_case("windowsapps"))?;
    let folder = parts.next()?;
    let pieces: Vec<&str> = folder.split('_').collect();
    match pieces.as_slice() {
        [name, _version, _arch, _resource, publisher]
            if !name.is_empty() && !publisher.is_empty() =>
        {
            Some(format!("{name}_{publisher}").to_lowercase())
        }
        _ => None,
    }
}

/// A path that may start with a known folder written as its GUID, with the
/// folder's real path put in its place.
pub fn expand_known_folder(id: &str) -> String {
    expand_with(id, &known_folder)
}

fn expand_with(id: &str, folder: &dyn Fn(&str) -> Option<String>) -> String {
    match id.find('}') {
        Some(end) if id.starts_with('{') => match folder(&id[..=end]) {
            Some(path) => format!("{path}{}", &id[end + 1..]),
            None => id.to_string(),
        },
        _ => id.to_string(),
    }
}

pub(crate) fn known_folder(guid: &str) -> Option<String> {
    let mut id = GUID::from_u128(0);
    let hr = unsafe { CLSIDFromString(wide(guid).as_ptr(), &mut id) };
    if hr < 0 {
        return None;
    }
    let mut path: PWSTR = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut path) };
    let text = (hr >= 0 && !path.is_null()).then(|| unsafe { from_wide_ptr(path) });
    // The shell allocates the buffer even when the call fails.
    unsafe { CoTaskMemFree(path as *const c_void) };
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const SURFSHARK_ID: &str = r"{6D809377-6AF0-444B-8957-A3773F02200E}\Surfshark\Surfshark.exe";

    fn program_files(guid: &str) -> Option<String> {
        (guid == "{6D809377-6AF0-444B-8957-A3773F02200E}").then(|| r"C:\Program Files".to_string())
    }

    fn no_folders(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn an_explicit_id_matches_its_group() {
        assert!(same_app_with(
            "Telegram.TelegramDesktop",
            "Telegram.TelegramDesktop",
            &no_folders
        ));
        assert!(same_app_with(
            "Claude_pzs8sxrjxfjjc!Claude",
            "Claude_pzs8sxrjxfjjc!Claude",
            &no_folders
        ));
    }

    #[test]
    fn case_does_not_matter() {
        assert!(same_app_with(
            "Chrome.UserData.Profile3",
            "chrome.userdata.profile3",
            &no_folders
        ));
    }

    #[test]
    fn a_full_path_matches_the_lowercased_program_path() {
        assert!(same_app_with(
            r"C:\Users\Admin\AppData\Local\Viber\Viber.exe",
            r"c:\users\admin\appdata\local\viber\viber.exe",
            &no_folders
        ));
    }

    #[test]
    fn a_known_folder_guid_is_expanded() {
        assert!(same_app_with(
            SURFSHARK_ID,
            r"c:\program files\surfshark\surfshark.exe",
            &program_files
        ));
        assert!(!same_app_with(
            SURFSHARK_ID,
            r"c:\program files\surfshark\surfshark.exe",
            &no_folders
        ));
    }

    #[test]
    fn file_explorers_button_matches_its_program() {
        let windows = |guid: &str| (guid == WINDOWS_FOLDER).then(|| r"C:\WINDOWS".to_string());
        let same = |id, group| same_app_with(id, group, &windows);
        assert!(same(
            "Microsoft.Windows.Explorer",
            r"c:\windows\explorer.exe"
        ));
        assert!(same(
            "Appid: microsoft.windows.explorer",
            r"c:\windows\explorer.exe"
        ));
        assert!(same(
            "Microsoft.Windows.Explorer",
            "Microsoft.Windows.Explorer"
        ));
        for other in [
            r"c:\tools\explorer.exe",
            r"c:\windows\regedit.exe",
            "Microsoft.Windows.ControlPanel",
        ] {
            assert!(!same("Microsoft.Windows.Explorer", other), "{other}");
        }
        assert!(!same_app_with(
            "Microsoft.Windows.Explorer",
            r"c:\windows\explorer.exe",
            &no_folders
        ));
        let real = known_folder(WINDOWS_FOLDER).expect("the Windows folder");
        assert!(same_app(
            "Microsoft.Windows.Explorer",
            &format!(r"{real}\explorer.exe").to_lowercase()
        ));
    }

    #[test]
    fn a_different_app_does_not_match() {
        assert!(!same_app_with(
            "Chrome.UserData.Profile3",
            "Chrome._crx_gdfaibffkckdkhn.UserData.Profile3",
            &no_folders
        ));
        assert!(!same_app_with(
            "Telegram.TelegramDesktop",
            r"c:\users\admin\appdata\local\viber\viber.exe",
            &no_folders
        ));
    }

    const CLAUDE_PATH: &str = r"d:\windowsapps\claude_3.6556.2.0_x64__pzs8sxrjxfjjc\app\claude.exe";

    #[test]
    fn a_store_app_matches_the_program_path_inside_its_package() {
        assert!(same_app_with(
            "Claude_pzs8sxrjxfjjc!Claude",
            CLAUDE_PATH,
            &no_folders
        ));
        assert!(same_app_with(
            "Appid: Claude_pzs8sxrjxfjjc!Claude",
            &CLAUDE_PATH.to_uppercase(),
            &no_folders
        ));
        assert!(same_app_with(
            "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",
            r"C:\Program Files\WindowsApps\Microsoft.WindowsTerminal_1.21.2361.0_x64__8wekyb3d8bbwe\WindowsTerminal.exe",
            &no_folders
        ));
        assert!(!same_app_with(
            "Claude_otherpublisher!Claude",
            CLAUDE_PATH,
            &no_folders
        ));
        assert!(!same_app_with(
            "Telegram.TelegramDesktop",
            CLAUDE_PATH,
            &no_folders
        ));
        assert!(!same_app_with(
            "Claude_pzs8sxrjxfjjc!Claude",
            r"c:\users\admin\appdata\local\claude\claude.exe",
            &no_folders
        ));
        assert_eq!(package_family(r"d:\windowsapps\odd\app.exe"), None);
        assert_eq!(package_family(r"d:\windowsapps"), None);
    }

    #[test]
    fn the_automation_prefix_is_ignored() {
        assert!(same_app_with(
            "Appid: Telegram.TelegramDesktop",
            "Telegram.TelegramDesktop",
            &no_folders
        ));
        assert!(same_app_with(
            &format!("Appid: {SURFSHARK_ID}"),
            r"c:\program files\surfshark\surfshark.exe",
            &program_files
        ));
        assert_eq!(strip_prefix("Appid: md.obsidian"), "md.obsidian");
        assert_eq!(strip_prefix("md.obsidian"), "md.obsidian");
    }
}
