pub mod agent_audit;
pub mod agent_cli;
pub mod agent_coverage;
pub mod agent_describe;
pub mod agent_door;
pub mod agents;
pub mod animations;
pub mod app;
pub mod app_names;
pub mod appid;
pub mod attention;
pub mod autostart;
pub mod away;
pub mod canvas;
pub mod chord;
pub mod chord_tip;
pub mod claude_app;
pub mod claude_hold;
pub mod claude_hook;
pub mod claude_launches;
pub mod claude_sessions;
pub mod claude_turns;
pub mod claude_usage;
pub mod claude_waits;
pub mod claude_windows;
pub mod clipboard;
pub mod clock;
pub mod codex_hook;
pub mod com;
pub mod config;
pub mod console;
pub mod deck_groups;
pub mod desktop_manager;
pub mod detailed;
pub mod dpi_follow;
pub mod emoji_bitmap;
pub mod front_watch;
pub mod glass;
pub mod host;
pub mod hotkeys;
pub mod ico;
pub mod install;
pub mod install_path;
pub mod instance;
pub mod key_state;
pub mod layered;
pub mod live_windows;
pub mod ll_hook;
pub mod log_tail;
pub mod logging;
pub mod mask_key;
pub mod monitor_list;
pub mod monitors;
pub mod notice;
pub mod off_taskbar;
pub mod old_copy;
pub mod open_timing;
pub mod other_app;
pub mod other_install;
pub mod other_update;
#[cfg(test)]
mod outside_names;
pub mod package;
pub mod panel_look;
pub mod path_command;
pub mod plugin_tray;
pub mod pool_threads;
pub mod processes;
pub mod quick_pins;
pub mod quit;
pub mod raw_input;
pub mod registry;
pub mod release_cache;
pub mod release_notes;
pub mod renamed;
pub mod saved_layout;
pub mod server_jobs;
pub mod server_mark;
pub mod session;
pub mod settings_index;
pub mod sha256;
pub mod shell_open;
pub mod shortcuts;
pub mod stay_back;
pub mod strip_groups;
pub mod taskbar;
pub mod taskbar_number;
pub mod taskbar_order;
pub mod taskbar_popup;
pub mod taskbar_scope;
pub mod terminal_window;
#[cfg(test)]
#[path = "../../crates/deck-engine/src/test_folder.rs"]
pub mod test_folder;
pub mod theme;
pub mod tips;
pub mod traits;
pub mod tray;
pub mod ui_bridge;
pub mod uia;
pub mod update;
pub mod update_all;
pub mod update_news;
pub mod update_notice;
pub mod update_stage;
pub mod update_timing;
pub mod version_info;
pub mod virtual_desktops;
pub mod window_actions;
pub mod window_census;
pub mod window_hint;
pub mod window_identity;
pub mod window_info;
pub mod window_names;
pub mod window_place;
pub mod window_snapshot;
pub mod windows_list;
pub mod write_later;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows_sys::Win32::Globalization::{MultiByteToWideChar, CP_OEMCP};

pub fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// `%NAME%` replaced by the environment variable, when there is one.
pub fn expand_env(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    loop {
        let Some(start) = rest.find('%') else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else {
            out.push_str(&rest[start..]);
            return out;
        };
        match std::env::var(&after[..end]) {
            Ok(value) if end > 0 => {
                out.push_str(&value);
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
}

/// A NUL-terminated UTF-16 string that Windows handed out, as a String;
/// empty for a null pointer.
///
/// # Safety
/// `text` must be null or point to a NUL-terminated UTF-16 string.
pub unsafe fn from_wide_ptr(text: *const u16) -> String {
    if text.is_null() {
        return String::new();
    }
    let mut len = 0;
    while unsafe { *text.add(len) } != 0 {
        len += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) })
}

/// Bash and PowerShell 7 write UTF-8; cmd and Windows PowerShell write the
/// console's OEM code page when their output goes to a pipe.
pub fn decode_console(bytes: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_string();
    }
    let needed = unsafe {
        MultiByteToWideChar(
            CP_OEMCP,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            std::ptr::null_mut(),
            0,
        )
    };
    if needed <= 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut wide_text = vec![0u16; needed as usize];
    unsafe {
        MultiByteToWideChar(
            CP_OEMCP,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            wide_text.as_mut_ptr(),
            needed,
        )
    };
    String::from_utf16_lossy(&wide_text)
}

#[cfg(test)]
mod tests {
    #[test]
    fn variables_in_a_path_are_expanded_when_they_exist() {
        std::env::set_var("WINCRAFT_TEST_DIR", r"C:\Tools");
        assert_eq!(expand_env(r"%WINCRAFT_TEST_DIR%\a.exe"), r"C:\Tools\a.exe");
        assert_eq!(
            expand_env(r"%NO_SUCH_VARIABLE_X%\a.exe"),
            r"%NO_SUCH_VARIABLE_X%\a.exe"
        );
        assert_eq!(expand_env("100% sure"), "100% sure");
        assert_eq!(expand_env("plain"), "plain");
    }

    use super::*;

    #[test]
    fn a_wide_string_ends_with_one_nul() {
        assert_eq!(wide("ab"), [97, 98, 0]);
        assert_eq!(wide(""), [0]);
    }

    #[test]
    fn a_wide_pointer_is_read_up_to_its_nul() {
        let text = wide("C:\\Program Files");
        assert_eq!(unsafe { from_wide_ptr(text.as_ptr()) }, "C:\\Program Files");
        let empty = wide("");
        assert_eq!(unsafe { from_wide_ptr(empty.as_ptr()) }, "");
        assert_eq!(unsafe { from_wide_ptr(std::ptr::null()) }, "");
        let cut_short: Vec<u16> = vec![0x0442, 0x0435, 0, 0x0441, 0];
        assert_eq!(
            unsafe { from_wide_ptr(cut_short.as_ptr()) },
            "\u{442}\u{435}"
        );
    }

    #[test]
    fn a_wide_round_trip_keeps_non_ascii_text() {
        let text = wide("Карточный Офис");
        assert_eq!(unsafe { from_wide_ptr(text.as_ptr()) }, "Карточный Офис");
    }
}
