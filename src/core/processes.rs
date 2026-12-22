//! What Windows knows about a process above this one: its parent, its
//! program and command line, and when it started. The Claude Code hook looks
//! for its agent this way, and the deck asks whether that agent still runs.

use std::ffi::c_void;

use deck_engine::terminal::{Process, Program, Seen};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ACCESS_DENIED, FILETIME, HANDLE, UNICODE_STRING,
};
use windows_sys::Win32::System::ProcessStatus::K32EnumProcesses;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetExitCodeProcess, GetProcessTimes, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::core::windows_list;

/// More steps up than any real chain has.
const MOST_PARENTS: usize = 32;
/// More processes than a PC runs.
const MOST_PROCESSES: usize = 8_192;
/// `STILL_ACTIVE`: the exit code of a process that runs.
const STILL_RUNNING: u32 = 259;
/// `ProcessBasicInformation` and `ProcessCommandLineInformation`.
const BASIC: i32 = 0;
const COMMAND_LINE: i32 = 60;

// windows-sys has it only under a feature this app does not use. A snapshot
// of all processes would do too, but takes 10 times as long as the few
// parents of a hook.
#[link(name = "ntdll")]
extern "system" {
    fn NtQueryInformationProcess(
        process: HANDLE,
        class: i32,
        into: *mut c_void,
        size: u32,
        needed: *mut u32,
    ) -> i32;
}

/// `PROCESS_BASIC_INFORMATION`, as far as it is read.
#[repr(C)]
#[derive(Default)]
struct Basic {
    exit: isize,
    peb: isize,
    affinity: usize,
    priority: isize,
    id: usize,
    parent: usize,
}

/// An open process, closed when dropped.
struct Opened(HANDLE);

impl Opened {
    fn new(pid: u32) -> Option<Opened> {
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        (!handle.is_null()).then_some(Opened(handle))
    }

    /// The start time in Windows' count of 100 ns.
    fn started(&self) -> Option<u64> {
        let zero = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let read =
            unsafe { GetProcessTimes(self.0, &mut created, &mut exited, &mut kernel, &mut user) };
        (read != 0)
            .then(|| (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
    }

    fn running(&self) -> bool {
        let mut code = 0u32;
        let read = unsafe { GetExitCodeProcess(self.0, &mut code) } != 0;
        !read || code == STILL_RUNNING
    }

    fn parent(&self) -> Option<u32> {
        let mut basic = Basic::default();
        let size = std::mem::size_of::<Basic>() as u32;
        let status = unsafe {
            NtQueryInformationProcess(
                self.0,
                BASIC,
                (&raw mut basic).cast(),
                size,
                std::ptr::null_mut(),
            )
        };
        let parent = u32::try_from(basic.parent).ok()?;
        (status >= 0 && parent != 0).then_some(parent)
    }

    /// The command line; empty when Windows does not tell it.
    fn command(&self) -> String {
        let mut needed = 0u32;
        unsafe {
            NtQueryInformationProcess(self.0, COMMAND_LINE, std::ptr::null_mut(), 0, &mut needed)
        };
        let head = std::mem::size_of::<UNICODE_STRING>();
        if (needed as usize) < head {
            return String::new();
        }
        // In u64, so the string's head is aligned.
        let mut bytes = vec![0u64; (needed as usize).div_ceil(8)];
        let status = unsafe {
            NtQueryInformationProcess(
                self.0,
                COMMAND_LINE,
                bytes.as_mut_ptr().cast(),
                needed,
                &mut needed,
            )
        };
        if status < 0 {
            return String::new();
        }
        let text = unsafe { &*bytes.as_ptr().cast::<UNICODE_STRING>() };
        if text.Buffer.is_null() {
            return String::new();
        }
        let units =
            unsafe { std::slice::from_raw_parts(text.Buffer, usize::from(text.Length) / 2) };
        String::from_utf16_lossy(units)
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// The nearest process above this one that `wanted` picks. A parent that
/// ended leaves its number, which another process may have now: that one
/// started later than its "child", and ends the walk.
pub fn parent(wanted: &dyn Fn(&Program) -> bool) -> Option<Process> {
    let mut child = Opened::new(unsafe { GetCurrentProcessId() })?;
    let mut born = child.started()?;
    for _ in 0..MOST_PARENTS {
        let pid = child.parent()?;
        let opened = Opened::new(pid)?;
        let started = opened.started().filter(|started| *started <= born)?;
        let path = windows_list::exe_path(pid);
        let command = opened.command();
        if wanted(&Program {
            path: &path,
            command: &command,
        }) {
            return Some(Process { pid, started });
        }
        child = opened;
        born = started;
    }
    None
}

/// Unix ms of a time in Windows' count of 100 ns since 1601.
fn unix_ms(started: u64) -> u64 {
    (started / 10_000).saturating_sub(11_644_473_600_000)
}

/// The processes that `wanted` picks, without their console's title.
pub fn all(wanted: &dyn Fn(&Program) -> bool) -> Vec<Seen> {
    let mut ids = vec![0u32; MOST_PROCESSES];
    let mut bytes = 0u32;
    let size = std::mem::size_of_val(ids.as_slice()) as u32;
    if unsafe { K32EnumProcesses(ids.as_mut_ptr(), size, &mut bytes) } == 0 {
        return Vec::new();
    }
    ids.truncate(bytes as usize / std::mem::size_of::<u32>());
    let look = |pid: u32| {
        let opened = Opened::new(pid)?;
        let path = windows_list::exe_path(pid);
        let command = opened.command();
        let program = Program {
            path: &path,
            command: &command,
        };
        let started = opened.started().filter(|_| wanted(&program))?;
        Some(Seen {
            process: Process { pid, started },
            parent: opened.parent().unwrap_or(0),
            begun: unix_ms(started),
            title: String::new(),
        })
    };
    ids.into_iter().filter_map(look).collect()
}

/// Whether a process with this number runs. 0 is one nobody noted, and one
/// that Windows does not let this app look at counts as running.
pub fn alive(pid: u32) -> bool {
    pid == 0
        || match Opened::new(pid) {
            Some(opened) => opened.running(),
            None => (unsafe { GetLastError() }) == ERROR_ACCESS_DENIED,
        }
}

/// Whether this very process still runs. One that Windows does not let this
/// app look at counts as running.
pub fn runs(process: &Process) -> bool {
    match Opened::new(process.pid) {
        Some(opened) => opened.started() == Some(process.started) && opened.running(),
        None => (unsafe { GetLastError() }) == ERROR_ACCESS_DENIED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me() -> Process {
        let pid = std::process::id();
        let started = Opened::new(pid).unwrap().started().unwrap();
        Process { pid, started }
    }

    #[test]
    fn a_process_runs_only_under_its_own_start_time() {
        let me = me();
        assert!(runs(&me));
        assert!(!runs(&Process {
            started: me.started + 1,
            ..me
        }));
        assert!(!runs(&Process::default()));
    }

    #[test]
    fn this_process_is_among_all_with_its_parent_and_its_start() {
        let me = me();
        let exe = std::env::current_exe().unwrap();
        let exe = exe.to_string_lossy().into_owned();
        let found = all(&|program| program.path.eq_ignore_ascii_case(&exe));
        let mine = found.iter().find(|seen| seen.process == me).expect("me");
        assert!(mine.parent != 0);
        let now = deck_engine::time::now_ms();
        assert!(mine.begun <= now && now - mine.begun < 3_600_000);
        assert!(all(&|_| false).is_empty());
    }

    #[test]
    fn an_ended_process_does_not_run() {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
        let mut child = std::process::Command::new("cmd")
            .args(["/c", "exit"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .unwrap();
        let pid = child.id();
        let started = Opened::new(pid).unwrap().started().unwrap();
        child.wait().unwrap();
        // `child` still holds the process, so its number is not used again.
        assert!(!runs(&Process { pid, started }));
    }

    #[test]
    fn the_walk_goes_up_from_this_process_and_tells_each_program() {
        // The test runs under cargo or a shell, whatever its name.
        let above = parent(&|_| true).expect("a parent");
        assert_ne!(above.pid, std::process::id());
        assert!(above.started <= me().started);
        assert!(runs(&above));
        assert_eq!(parent(&|_| false), None);
        let seen = std::cell::RefCell::new(Vec::new());
        parent(&|program| {
            seen.borrow_mut()
                .push((program.path.to_string(), program.command.to_string()));
            false
        });
        let seen = seen.into_inner();
        assert!(!seen[0].0.is_empty(), "{seen:?}");
        assert!(!seen[0].1.is_empty(), "{seen:?}");
    }
}
