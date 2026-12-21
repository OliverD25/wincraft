//! The marks in a small file, so they outlive a restart or an update of
//! WinCraft: a taskbar button that is orange stays orange meanwhile. Only
//! flash marks and quiet windows are kept; Claude's waiting marks have
//! their own hook. Nothing here ever flashes a window or stops one.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HWND};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

use super::Attention;
use crate::core::{config, instance};

const VERSION: u32 = 1;

/// The windows a flash left marked, and the quiet ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flashes {
    pub marked: BTreeSet<isize>,
    pub quiet: BTreeSet<isize>,
}

/// The process a window belongs to. Windows gives window handles and
/// process ids out again, so the start time is part of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owner {
    pid: u32,
    started: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    hwnd: isize,
    #[serde(flatten)]
    owner: Owner,
    /// False for a quiet window.
    marked: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Saved {
    version: u32,
    windows: Vec<Entry>,
}

impl Attention {
    pub fn flashes(&self) -> Flashes {
        Flashes {
            marked: self.windows.iter().copied().collect(),
            quiet: self.quiet.iter().copied().collect(),
        }
    }

    /// Adds the marks kept from the last run.
    pub fn bring_back(&mut self, flashes: &Flashes) {
        self.windows.extend(&flashes.marked);
        self.quiet.extend(&flashes.quiet);
    }
}

/// `attention.json` in WinCraft's data folder. A test copy's file has the
/// copy's suffix, so it cannot touch the user's even in the same folder.
pub fn path() -> PathBuf {
    config::data_dir().join(format!("{}.json", instance::name("attention")))
}

/// The file's text. A window whose owner cannot be read is left out.
pub fn to_json(flashes: &Flashes, owner: impl Fn(isize) -> Option<Owner>) -> String {
    let entry = |hwnd: &isize, marked: bool| {
        Some(Entry {
            hwnd: *hwnd,
            owner: owner(*hwnd)?,
            marked,
        })
    };
    let marked = flashes.marked.iter().filter_map(|hwnd| entry(hwnd, true));
    let quiet = flashes.quiet.iter().filter_map(|hwnd| entry(hwnd, false));
    let saved = Saved {
        version: VERSION,
        windows: marked.chain(quiet).collect(),
    };
    serde_json::to_string_pretty(&saved).unwrap_or_default()
}

/// What of the file's text still holds: windows that exist and belong to
/// the same process as when they were saved. The window in front is left
/// out, since the user is in it.
pub fn surviving(
    text: &str,
    foreground: isize,
    owner: impl Fn(isize) -> Option<Owner>,
) -> Result<Flashes, String> {
    let saved: Saved = serde_json::from_str(text).map_err(|err| err.to_string())?;
    if saved.version != VERSION {
        return Err(format!("version {} is not known", saved.version));
    }
    let mut flashes = Flashes::default();
    for entry in saved.windows {
        if entry.hwnd == foreground || owner(entry.hwnd) != Some(entry.owner) {
            continue;
        }
        if entry.marked {
            flashes.marked.insert(entry.hwnd);
        } else {
            flashes.quiet.insert(entry.hwnd);
        }
    }
    Ok(flashes)
}

/// The owner of a real window, or None when it is gone or Windows does not
/// say.
pub fn owner(hwnd: isize) -> Option<Owner> {
    let mut pid = 0u32;
    if unsafe { GetWindowThreadProcessId(hwnd as HWND, &mut pid) } == 0 || pid == 0 {
        return None;
    }
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    let ok =
        unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) } != 0;
    unsafe { CloseHandle(process) };
    ok.then_some(Owner {
        pid,
        started: (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flashes(marked: &[isize], quiet: &[isize]) -> Flashes {
        Flashes {
            marked: marked.iter().copied().collect(),
            quiet: quiet.iter().copied().collect(),
        }
    }

    /// Every window belongs to a process of its own that started at 1000.
    fn fake(hwnd: isize) -> Option<Owner> {
        Some(Owner {
            pid: hwnd as u32 * 10,
            started: 1000,
        })
    }

    #[test]
    fn marks_and_quiet_windows_come_back_as_they_were() {
        let before = flashes(&[1, 2], &[3]);
        let text = to_json(&before, fake);
        assert_eq!(surviving(&text, 0, fake), Ok(before));
    }

    #[test]
    fn a_window_that_is_gone_or_has_another_owner_is_dropped() {
        let text = to_json(&flashes(&[1, 2, 3, 4], &[5, 6]), fake);
        let now = |hwnd: isize| match hwnd {
            // The window closed.
            1 | 5 => None,
            // Its number went to a window of another process.
            2 => fake(9),
            // The process id went to a process that started later.
            3 => fake(3).map(|owner| Owner {
                started: 2000,
                ..owner
            }),
            _ => fake(hwnd),
        };
        assert_eq!(surviving(&text, 0, now), Ok(flashes(&[4], &[6])));
    }

    #[test]
    fn the_window_in_front_is_dropped() {
        let text = to_json(&flashes(&[1, 2], &[]), fake);
        assert_eq!(surviving(&text, 2, fake), Ok(flashes(&[1], &[])));
    }

    #[test]
    fn a_window_with_no_known_owner_is_not_saved() {
        let text = to_json(&flashes(&[1, 2], &[]), |hwnd| {
            fake(hwnd).filter(|_| hwnd == 1)
        });
        assert_eq!(surviving(&text, 0, fake), Ok(flashes(&[1], &[])));
    }

    #[test]
    fn a_broken_or_unknown_file_gives_an_error_and_no_marks() {
        for text in [
            "",
            "{",
            "[]",
            r#"{"version":1}"#,
            r#"{"version":2,"windows":[]}"#,
            r#"{"version":1,"windows":[{"hwnd":1}]}"#,
        ] {
            assert!(surviving(text, 0, fake).is_err(), "{text}");
        }
    }

    #[test]
    fn claudes_waiting_marks_are_not_saved() {
        let mut attention = Attention::default();
        attention.wait(&[10], "Chat");
        attention.mark(20);
        assert_eq!(attention.flashes(), flashes(&[20], &[]));
        let mut next = Attention::default();
        next.bring_back(&flashes(&[20], &[30]));
        assert!(next.wants(20) && !next.wants(10) && !next.wants(30));
        assert!(next.has_quiet());
        assert_eq!(next.count(), 1);
    }

    #[test]
    fn a_real_window_has_an_owner_that_stays_the_same() {
        let desktop =
            unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetShellWindow() } as isize;
        // No shell window on a server without a desktop.
        if desktop != 0 {
            assert_eq!(owner(desktop), owner(desktop));
        }
        assert_eq!(owner(0x7771), None);
    }
}
