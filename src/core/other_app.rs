//! The other app built from this code, when it is on this PC too: WinCraft
//! for Fleet, Fleet for WinCraft. With both running, Fleet runs the deck
//! and WinCraft's plugin steps back (`core::host::step_back`); one Claude
//! Code hook serves both (`core::claude_hook`).
//!
//! An app is found by its hidden host window, which goes with its process,
//! also after a crash. The class name has this process's instance suffix,
//! so two test copies find each other when `WINCRAFT_INSTANCE` and
//! `FLEET_INSTANCE` hold the same word, and never the user's own apps.

use std::path::PathBuf;

use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows_sys::Win32::System::Threading::{
    OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetWindowLongPtrW, GetWindowThreadProcessId, IsWindow,
    IsWindowVisible, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
};

use crate::apps::ALL;
use crate::core::app::{app, App};
use crate::core::{config, instance, off_taskbar, version_info, wide, windows_list};

/// The apps of ours that this process is not.
pub fn others() -> impl Iterator<Item = &'static App> {
    ALL.into_iter().filter(|other| other.id != app().id)
}

/// The other app that is this plugin and nothing else: Fleet, for the deck
/// in WinCraft. It runs the plugin while both run.
pub fn alone(plugin: &str) -> Option<&'static App> {
    if app().only_plugin().is_some() {
        return None;
    }
    others().find(|other| other.only_plugin() == Some(plugin))
}

/// The other app that has this plugin among its tools: WinCraft, for the
/// deck in Fleet.
pub fn with_tool(plugin: &str) -> Option<&'static App> {
    others().find(|other| other.only_plugin().is_none() && other.has_plugin(plugin))
}

/// Every app of ours in the order one of them is asked to hold a question:
/// the one that is the deck alone comes first.
pub fn by_right() -> impl Iterator<Item = &'static App> {
    let alone = |app: &&'static App| app.only_plugin().is_some();
    ALL.into_iter()
        .filter(alone)
        .chain(ALL.into_iter().filter(move |app| !alone(app)))
}

/// The host window of `of` while it runs; null when it does not. In a unit
/// test nothing runs, or it would reach the user's own apps.
pub fn host_window(of: &App) -> HWND {
    if cfg!(test) {
        return std::ptr::null_mut();
    }
    let class = wide(&instance::name(&of.class("Host")));
    unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) }
}

pub fn runs(of: &App) -> bool {
    !host_window(of).is_null()
}

pub fn pid_of(window: HWND) -> u32 {
    let mut pid = 0;
    if !window.is_null() {
        unsafe { GetWindowThreadProcessId(window, &mut pid) };
    }
    pid
}

/// The version of the exe `of` runs from now; None while it does not run.
pub fn running_version(of: &App) -> Option<String> {
    let pid = pid_of(host_window(of));
    if pid == 0 {
        return None;
    }
    version_info::string(&windows_list::exe_path(pid), "FileVersion")
}

/// Whether `of` shows a window now that the user opened. Its small panels
/// are tool windows and do not count; a window whose taskbar button the user
/// switched off is one too, and does.
pub fn shows_a_window(of: &App) -> bool {
    unsafe extern "system" fn look(window: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data as *mut (u32, bool)) };
        let tool = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW != 0;
        search.1 = pid_of(window) == search.0
            && (!tool || off_taskbar::is_kept_off(window))
            && unsafe { IsWindowVisible(window) } != 0;
        BOOL::from(!search.1)
    }
    let mut search = (pid_of(host_window(of)), false);
    if search.0 != 0 {
        unsafe { EnumWindows(Some(look), &mut search as *mut (u32, bool) as LPARAM) };
    }
    search.1
}

/// The look at a process Windows does not let us wait on.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

/// Returns when the process of this host window ended, also by a crash. For
/// a thread that has nothing else to do.
pub fn wait_for_end(process: u32, window: isize) {
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, process) };
    if handle.is_null() {
        while unsafe { IsWindow(window as HWND) } != 0 {
            std::thread::sleep(LOOK_EVERY);
        }
        return;
    }
    unsafe {
        WaitForSingleObject(handle, INFINITE);
        CloseHandle(handle);
    }
}

/// The processes whose windows a list of the user's windows leaves out:
/// this one, and the other app's.
pub fn own_pids() -> Vec<u32> {
    others()
        .map(|other| pid_of(host_window(other)))
        .filter(|pid| *pid != 0)
        .chain([std::process::id()])
        .collect()
}

/// Whether `of` is on this PC: it runs, or its installed copy is there.
pub fn is_here(of: &App) -> bool {
    !cfg!(test) && (runs(of) || crate::core::install::exe_of(of).exists())
}

/// The folder of its settings.
pub fn data_dir(of: &App) -> PathBuf {
    config::data_dir_of(of)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::tests::as_app;
    use crate::core::host;
    use crate::{FLEET, WINCRAFT};

    #[test]
    fn fleet_runs_the_deck_for_wincraft_and_nobody_does_for_fleet() {
        assert_eq!(alone("fleet").map(|app| app.id), Some("fleet"));
        assert!(alone("quick_jump").is_none(), "Fleet is only the deck");
        as_app(&FLEET, || {
            assert!(alone("fleet").is_none());
            assert_eq!(with_tool("fleet").map(|app| app.id), Some("wincraft"));
        });
        assert!(with_tool("fleet").is_none());
    }

    #[test]
    fn fleet_is_asked_first_whichever_exe_the_hook_is() {
        let order = || by_right().map(|app| app.id).collect::<Vec<_>>();
        assert_eq!(order(), ["fleet", "wincraft"]);
        as_app(&FLEET, || assert_eq!(order(), ["fleet", "wincraft"]));
    }

    /// `host_window` spells the class itself, for an app this one is not.
    #[test]
    fn the_host_class_is_the_one_the_host_registers() {
        assert_eq!(WINCRAFT.class("Host"), &**host::CLASS_NAME);
        as_app(&FLEET, || {
            assert_eq!(FLEET.class("Host"), &**host::CLASS_NAME);
        });
    }

    #[test]
    fn own_windows_are_this_process_when_nothing_else_runs() {
        assert_eq!(own_pids(), [std::process::id()]);
    }
}
