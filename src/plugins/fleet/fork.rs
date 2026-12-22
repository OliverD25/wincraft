//! "Fork in a terminal": opens a terminal that starts a fork of a chat,
//! with the command its agent gives. The fork is a new chat with the whole
//! history. The chat it came from is not changed.
//! The server version lives in `servers/terminal.rs`.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE;

use crate::core::agents::engine;
use crate::core::instance;

use deck_engine::agent::Command as AgentCommand;
pub use deck_engine::chats::{valid_id, Fork};

use super::forks::Launch;

/// The arguments of Windows Terminal: a new window with a fixed title, its
/// folder, then the agent's command, whose program is at `program`.
pub fn wt_args(command: &AgentCommand, program: &str, launch: &Launch) -> Vec<String> {
    let mut args = launch.wt_prefix();
    if let Some(folder) = &command.folder {
        args.extend(["-d".to_string(), folder.clone()]);
    }
    args.push(program.to_string());
    args.extend(command.args.iter().cloned());
    args
}

/// `<name>.exe` on PATH, else in `%USERPROFILE%\.local\bin`.
fn find_program(name: &str) -> String {
    let exe = format!("{name}.exe");
    let on_path = std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|dir| dir.join(&exe))
            .find(|file| file.is_file())
    });
    let home = std::env::var_os("USERPROFILE")
        .map(|home| PathBuf::from(home).join(".local").join("bin").join(&exe))
        .filter(|file| file.is_file());
    on_path
        .or(home)
        .map_or(exe, |file| file.display().to_string())
}

/// Opens the terminal. A test copy of WinCraft opens nothing. `parent` is
/// the chat as ClaudeDeck knows it; the new terminal shows as its fork.
pub fn open(fork: &Fork, parent: &str, parent_title: &str) {
    // Unit tests never start a terminal.
    if cfg!(test) {
        return;
    }
    if instance::is_test() {
        log::info!("read-only test instance: forking a chat skipped");
        return;
    }
    let launch = Launch::new(parent_title);
    let new_id = launch
        .as_ref()
        .map_or_else(|| fork.session.clone(), |launch| launch.id.clone());
    let Some(command) = engine().fork(&parent.into(), fork, &new_id) else {
        log::warn!("Fleet: this chat's agent cannot fork it in a terminal");
        return;
    };
    let program = find_program(&command.program);
    if let Some(launch) = &launch {
        let opened = Command::new("wt.exe")
            .args(wt_args(&command, &program, launch))
            .spawn();
        if opened.is_ok() {
            launch.remember(parent, &fork.folder, None);
            return;
        }
    }
    // The console has no title ClaudeDeck can find, so it gets no row.
    let console = Command::new(&program)
        .args(&command.args)
        .current_dir(&fork.folder)
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn();
    if let Err(err) = console {
        log::warn!("Fleet: could not fork a chat in a terminal: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0f3a9c1e-1b2d-4c5e-8f60-123456789abc";
    const NEW: &str = "11111111-2222-4333-8444-555555555555";

    #[test]
    fn windows_terminal_gets_a_new_window_a_title_and_the_new_session_id() {
        let fork = Fork::new(ID, Some("C:/Dev/app")).unwrap();
        let launch = Launch::with_id(NEW, "Chat");
        let command = engine().fork(&"local_a".into(), &fork, NEW).unwrap();
        assert_eq!(
            wt_args(&command, "C:/bin/claude.exe", &launch),
            [
                "-w",
                "new",
                "--title",
                "Fork of Chat \u{b7} 11111111",
                "--suppressApplicationTitle",
                "-d",
                "C:/Dev/app",
                "C:/bin/claude.exe",
                "--resume",
                ID,
                "--fork-session",
                "--session-id",
                NEW,
            ]
        );
    }
}
