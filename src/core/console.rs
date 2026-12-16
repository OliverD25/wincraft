//! WinCraft is a windows-subsystem exe, so a command typed in a terminal
//! (`wincraft describe`) starts with no console: its output went nowhere
//! unless it was piped (2026-12-16). `for_output` attaches the console of
//! the terminal that started it, only for the command-line modes, never
//! for the tray start.

use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, GetFileType, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TYPE_UNKNOWN, OPEN_EXISTING,
};
use windows_sys::Win32::System::Console::{
    AttachConsole, GetStdHandle, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE, STD_HANDLE,
    STD_OUTPUT_HANDLE,
};

/// Whether a standard handle already leads somewhere: a pipe, a file or a
/// console. A windows-subsystem process started from a terminal has none.
pub fn leads_somewhere(handle: HANDLE, file_type: u32) -> bool {
    !handle.is_null() && handle != INVALID_HANDLE_VALUE && file_type != FILE_TYPE_UNKNOWN
}

fn has_target(which: STD_HANDLE) -> bool {
    let handle = unsafe { GetStdHandle(which) };
    let file_type = if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        FILE_TYPE_UNKNOWN
    } else {
        unsafe { GetFileType(handle) }
    };
    leads_somewhere(handle, file_type)
}

/// Before the first print of a command-line mode: when stdout and stderr
/// lead nowhere, attach the parent terminal's console and point them at
/// it. A redirected stream is left as it is. Returns whether it attached,
/// so the caller can end with a newline: the terminal printed its prompt
/// already, as it does not wait for a windows-subsystem exe.
pub fn for_output() -> bool {
    let out = has_target(STD_OUTPUT_HANDLE);
    let err = has_target(STD_ERROR_HANDLE);
    if out && err {
        return false;
    }
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return false;
    }
    let name: Vec<u16> = "CONOUT$\0".encode_utf16().collect();
    let conout = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if conout == INVALID_HANDLE_VALUE {
        return false;
    }
    unsafe {
        if !out {
            SetStdHandle(STD_OUTPUT_HANDLE, conout);
        }
        if !err {
            SetStdHandle(STD_ERROR_HANDLE, conout);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_CHAR, FILE_TYPE_PIPE};

    #[test]
    fn only_a_missing_handle_needs_the_parent_console() {
        let some = 4 as HANDLE;
        assert!(!leads_somewhere(std::ptr::null_mut(), FILE_TYPE_UNKNOWN));
        assert!(!leads_somewhere(INVALID_HANDLE_VALUE, FILE_TYPE_UNKNOWN));
        assert!(!leads_somewhere(some, FILE_TYPE_UNKNOWN));
        assert!(leads_somewhere(some, FILE_TYPE_PIPE), "a pipe stays");
        assert!(leads_somewhere(some, FILE_TYPE_CHAR), "a console stays");
    }
}
