//! The window of a terminal in which an agent's session runs. The way is
//! the one that was measured (docs/fleet/facts-terminals-and-codex.md): from
//! the agent's process to the console it writes to, and from the console's
//! window to the window that owns it. In Windows Terminal that is its
//! window, in the old console the console's own.
//!
//! A process can hold one console at a time, so the console is asked only
//! in a short-lived process: in the hook, when it writes a session down, and
//! in `wincraft.exe --console-window=<pid>`, which prints the window and
//! then switches Windows Terminal to the session's tab.

use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

use deck_engine::terminal::Console;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Console::{
    AttachConsole, FreeConsole, GetConsoleTitleW, GetConsoleWindow, GetStdHandle, SetStdHandle,
    STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetForegroundWindow, IsWindowVisible, GA_ROOTOWNER,
};

use crate::core::{instance, window_actions};

mod tab;

/// `--console-window=<pid>`.
pub const FLAG: &str = "--console-window=";

/// Runs `work` while this process holds the console of `pid`. Only for a
/// short-lived process: a console this one had is given up. The standard
/// handles stay as they were, so its output still goes where it went.
fn with_console<T>(pid: u32, work: impl FnOnce() -> T) -> Option<T> {
    let which = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
    let handles = which.map(|which| unsafe { GetStdHandle(which) });
    let attached = unsafe {
        FreeConsole();
        AttachConsole(pid) != 0
    };
    for (which, handle) in which.into_iter().zip(handles) {
        unsafe { SetStdHandle(which, handle) };
    }
    let done = attached.then(work);
    unsafe { FreeConsole() };
    done
}

/// The console window of this process, as a number.
pub fn console_of(pid: u32) -> isize {
    with_console(pid, || unsafe { GetConsoleWindow() } as isize).unwrap_or(0)
}

/// The title of this process's console; empty when it has none.
pub fn title_of(pid: u32) -> String {
    let title = with_console(pid, || {
        let mut text = [0u16; 512];
        let length = unsafe { GetConsoleTitleW(text.as_mut_ptr(), text.len() as u32) };
        String::from_utf16_lossy(&text[..(length as usize).min(text.len())])
    });
    title.unwrap_or_default()
}

/// The window on screen that shows this console window; 0 when there is
/// none. A console inside another program (an editor) has no such window.
fn shown_window(console: isize) -> isize {
    if console == 0 {
        return 0;
    }
    let owner = unsafe { GetAncestor(console as HWND, GA_ROOTOWNER) };
    if owner.is_null() || unsafe { IsWindowVisible(owner) } == 0 {
        return 0;
    }
    owner as isize
}

/// The window of the session's terminal, from what the hook wrote down; 0
/// when it is not known. Asks no other process, so it may run every second.
/// A tab that was moved to another window is found there.
pub fn window_of(console: &Console) -> isize {
    shown_window(console.window as isize)
}

/// The command line: prints the window, then switches to the tab.
pub fn run(pid: u32) {
    let found = with_console(pid, || {
        let window = shown_window(unsafe { GetConsoleWindow() } as isize);
        say(window);
        if window != 0 {
            tab::select(window);
        }
    });
    if found.is_none() {
        say(0);
    }
}

fn say(window: isize) {
    let mut out = std::io::stdout().lock();
    // The app may have stopped listening.
    let _ = writeln!(out, "{window}");
    let _ = out.flush();
}

/// Asks a new process for the terminal's window. That process goes on for
/// up to a second to find the tab; nobody waits for it.
fn ask(pid: u32) -> isize {
    let started = std::env::current_exe().and_then(|exe| {
        Command::new(exe)
            .arg(format!("{FLAG}{pid}"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    });
    let mut child = match started {
        Ok(child) => child,
        Err(err) => {
            log::warn!("Fleet: could not ask for a terminal's window: {err}");
            return 0;
        }
    };
    let mut line = String::new();
    if let Some(out) = child.stdout.take() {
        let _ = BufReader::new(out).read_line(&mut line);
    }
    line.trim().parse().unwrap_or(0)
}

/// Brings the session's terminal to the front, with its tab where that is
/// possible. Never waits: `not_found` runs on a thread of its own when there
/// is no such window.
pub fn show(console: Console, not_found: impl FnOnce() + Send + 'static) {
    if cfg!(test) {
        return;
    }
    if instance::is_test() {
        log::info!(
            "read-only test instance: bringing the terminal of process {} to the front (window {:#x}) skipped",
            console.process.pid,
            window_of(&console)
        );
        return;
    }
    let started = std::thread::Builder::new()
        .name("terminal-window".into())
        .spawn(move || {
            let window = match ask(console.process.pid) {
                0 => window_of(&console),
                window => window,
            };
            log::info!(
                "Fleet: the terminal of process {} is window {window:#x}",
                console.process.pid
            );
            if window == 0 {
                return not_found();
            }
            if unsafe { GetForegroundWindow() } as isize != window {
                window_actions::activate(window as HWND);
            }
        });
    if let Err(err) = started {
        log::warn!("could not start the terminal-window thread: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_console_gives_no_window() {
        assert_eq!(shown_window(0), 0);
        assert_eq!(shown_window(0x7fff_fff1), 0, "a window that is gone");
        assert_eq!(window_of(&Console::default()), 0);
    }
}
