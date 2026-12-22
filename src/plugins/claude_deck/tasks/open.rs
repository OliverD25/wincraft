//! The two buttons of an open task. Open the file: VS Code at the task's
//! heading when `code` is on the PATH, else the file in its default app.
//! Open the project's chat: the project's newest chat, the way a click on
//! its row opens it.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::core::ui_bridge::HostChannel;
use crate::core::wide;

use super::super::open_app;
use super::super::window::DeckUi;

/// Opens the task list at a line.
pub fn file(file: &Path, line: usize) {
    if cfg!(test) {
        return;
    }
    if let Some(code) = code_on_path() {
        let spawned = Command::new(&code)
            .arg("-g")
            .arg(format!("{}:{line}", file.display()))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        match spawned {
            Ok(_) => return,
            Err(err) => log::warn!("Fleet: cannot start {}: {err}", code.display()),
        }
    }
    let verb = wide("open");
    let target = wide(&file.to_string_lossy());
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as usize <= 32 {
        log::warn!(
            "Fleet: Windows could not open {} (code {})",
            file.display(),
            result as usize
        );
    }
}

/// VS Code's `code.cmd` (or `code.exe`) in a folder of the PATH.
fn code_on_path() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|folder| {
        ["code.cmd", "code.exe"]
            .iter()
            .map(|name| folder.join(name))
            .find(|file| file.is_file())
    })
}

/// Opens the chat: its window when ClaudeDeck lists it with one, else
/// through its link in the Claude app.
pub fn chat(state: &DeckUi, (id, title): &(String, String), to_host: &HostChannel) {
    match state.chats.iter().find(|chat| &chat.id == id) {
        Some(chat) => {
            open_app::open_chat(chat.window.map(isize::from), &chat.id, &chat.title, to_host)
        }
        None => open_app::open_without_window(id, title),
    }
}
