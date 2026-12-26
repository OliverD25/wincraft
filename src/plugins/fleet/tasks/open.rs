//! What an open task opens. Open the file: VS Code at the task's
//! heading when `code` is on the PATH, else the file in its default app.
//! Open the project's chat: the project's newest chat, the way a click on
//! its row opens it.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::core::shell_open;
use crate::core::ui_bridge::HostChannel;

use super::super::open_app;
use super::super::window::DeckUi;

/// Opens the task list at a line.
pub fn file(file: &Path, line: usize) {
    if !cfg!(test) && !in_code(file, line) {
        by_default(file);
    }
}

/// Opens a file or a folder that a task names. A film, a sound and a PDF
/// open in their own app, a folder in File Explorer, the rest in VS Code.
/// With no VS Code only a file to read opens: Windows would run a script or
/// a program.
pub fn linked(file: &Path, line: usize) {
    if cfg!(test) {
        return;
    }
    let own_app = file.is_dir() || is_one_of(file, &PLAYED);
    if !own_app && in_code(file, line) {
        return;
    }
    if own_app || is_one_of(file, &READ) {
        by_default(file);
    } else {
        log::warn!("Fleet: {} needs VS Code to open", file.display());
    }
}

/// The path as Windows' own windows take it. A name in a task is written
/// with `/` and `..`, and a folder with a `/` at its end.
pub fn whole(file: &Path) -> PathBuf {
    let file = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
    file.components().collect()
}

/// Opens the folder a file or a folder is in, with it selected. When it is
/// gone meanwhile, only the folder opens.
pub fn containing_folder(file: &Path) {
    if cfg!(test) {
        return;
    }
    match shown_in(file) {
        Some(Shown::Selected) => select(file),
        Some(Shown::Folder(folder)) => by_default(folder),
        None => log::warn!("Fleet: the folder of {} is gone", file.display()),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Shown<'a> {
    Selected,
    Folder(&'a Path),
}

fn shown_in(file: &Path) -> Option<Shown<'_>> {
    if file.exists() {
        return Some(Shown::Selected);
    }
    let folder = file.parent().filter(|folder| folder.is_dir());
    folder.map(Shown::Folder)
}

/// Starts File Explorer as a program and not through the shell, which may
/// keep handles for each opening (`core::shell_open`): both handles of a
/// started program are closed here.
fn select(file: &Path) {
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let started = Command::new(Path::new(&windows).join("explorer.exe"))
        .raw_arg(format!("/select,\"{}\"", file.display()))
        .spawn();
    if let Err(err) = started {
        log::warn!("Fleet: cannot show {}: {err}", file.display());
    }
}

/// VS Code plays a film without its sound, or not at all.
const PLAYED: [&str; 13] = [
    "mp4", "m4v", "mov", "mkv", "webm", "avi", "mp3", "wav", "m4a", "ogg", "flac", "aac", "pdf",
];
const READ: [&str; 8] = ["md", "txt", "png", "jpg", "jpeg", "gif", "webp", "csv"];

fn is_one_of(file: &Path, kinds: &[&str]) -> bool {
    let kind = file.extension().and_then(|kind| kind.to_str());
    kind.is_some_and(|kind| kinds.iter().any(|one| kind.eq_ignore_ascii_case(one)))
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
    if let Err(code) = shell_open::open(&file.to_string_lossy(), None) {
        log::warn!(
            "Fleet: Windows could not open {} (code {code})",
            file.display()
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
    fn a_file_that_is_gone_shows_its_folder() {
        let folder = std::env::temp_dir().join(format!("fleet-gone-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("a.mp4");
        assert_eq!(shown_in(&file), Some(Shown::Folder(&folder)));
        std::fs::write(&file, "x").unwrap();
        assert_eq!(shown_in(&file), Some(Shown::Selected));
        assert_eq!(shown_in(&folder), Some(Shown::Selected), "in its parent");
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(shown_in(&file), None);
    }

    #[test]
    fn a_path_is_written_as_windows_writes_it() {
        let written = |path: &str| whole(Path::new(path)).to_string_lossy().into_owned();
        assert_eq!(
            written("C:\\shop\\docs/../clips/a.mp4"),
            r"C:\shop\clips\a.mp4"
        );
        assert_eq!(written("C:\\shop\\clips/"), r"C:\shop\clips");
    }

    #[test]
    fn without_vs_code_nothing_runs() {
        for read in ["a.md", "B.PNG", "docs/a.b.txt"] {
            assert!(is_one_of(Path::new(read), &READ), "{read}");
        }
        assert!(is_one_of(Path::new("clips/a.b.MP4"), &PLAYED));
        for runs in ["a.exe", "a.bat", "a.js", "a.ps1", "a.md.lnk", "md", "a"] {
            let runs = Path::new(runs);
            assert!(
                !is_one_of(runs, &READ) && !is_one_of(runs, &PLAYED),
                "{runs:?}"
            );
        }
    }
}
