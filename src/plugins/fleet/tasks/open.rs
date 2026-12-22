//! What an open task opens. Open the file: VS Code at the task's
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
    if !cfg!(test) && !in_code(file, line) {
        by_default(file);
    }
}

/// Opens a file that a task links to. With no VS Code only a file to read
/// opens: Windows would run a script or a program.
pub fn linked(file: &Path, line: usize) {
    if cfg!(test) || in_code(file, line) {
        return;
    }
    if is_read(file) {
        by_default(file);
    } else {
        log::warn!("Fleet: {} needs VS Code to open", file.display());
    }
}

fn is_read(file: &Path) -> bool {
    const READ: [&str; 9] = [
        "md", "txt", "pdf", "png", "jpg", "jpeg", "gif", "webp", "csv",
    ];
    let kind = file.extension().and_then(|kind| kind.to_str());
    kind.is_some_and(|kind| READ.iter().any(|read| kind.eq_ignore_ascii_case(read)))
}

/// Whether VS Code was started with the file.
fn in_code(file: &Path, line: usize) -> bool {
    let Some(code) = code_on_path() else {
        return false;
    };
    let spawned = Command::new(&code)
        .arg("-g")
        .arg(format!("{}:{line}", file.display()))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    if let Err(err) = &spawned {
        log::warn!("Fleet: cannot start {}: {err}", code.display());
    }
    spawned.is_ok()
}

fn by_default(file: &Path) {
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

/// Opens the chat: its window when Fleet lists it with one, else
/// through its link in the Claude app.
pub fn chat(state: &DeckUi, (id, title): &(String, String), to_host: &HostChannel) {
    match state.chats.iter().find(|chat| &chat.id == id) {
        Some(chat) => {
            open_app::open_chat(chat.window.map(isize::from), &chat.id, &chat.title, to_host)
        }
        None => open_app::open_without_window(id, title),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_vs_code_nothing_runs() {
        for read in ["a.md", "B.PNG", "docs/a.b.txt"] {
            assert!(is_read(Path::new(read)), "{read}");
        }
        for runs in ["a.exe", "a.bat", "a.js", "a.ps1", "a.md.lnk", "md", "a"] {
            assert!(!is_read(Path::new(runs)), "{runs}");
        }
    }
}
