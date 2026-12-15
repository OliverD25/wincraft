//! Putting text on the clipboard, for the palette's answers and the
//! ShortcutManager's table, and reading the text on it, for QuickActions.
//! A secret, such as a password, goes on with the marks that keep it out of
//! Windows clipboard history and cloud sync, and is cleared a little later
//! if it is still there.

use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;

use crate::core::wide;

/// Replaces the clipboard with `text`. `owner` is the window the clipboard
/// names as its owner. False when the clipboard could not be opened or the
/// memory for the text could not be had.
pub fn put_text(owner: HWND, text: &str) -> bool {
    put(owner, text, false)
}

/// The formats that tell Windows not to keep the text: clipboard history
/// and cloud sync read them, as clipboard managers do the first one.
const PRIVATE_FORMATS: [(&str, u32); 3] = [
    ("ExcludeClipboardContentFromMonitorProcessing", 0),
    ("CanIncludeInClipboardHistory", 0),
    ("CanUploadToCloudClipboard", 0),
];

/// Puts a secret on the clipboard, kept out of clipboard history and cloud
/// sync. Returns the clipboard's sequence number right after, which
/// `clear_if_still` compares to tell whether the secret is still there.
pub fn put_secret(owner: HWND, text: &str) -> Option<u32> {
    put(owner, text, true).then(|| unsafe { GetClipboardSequenceNumber() })
}

/// Whether the clipboard still holds what was put on it at `ours`: any copy
/// since, by any app, changes the sequence number.
pub fn still_ours(now: u32, ours: u32) -> bool {
    ours != 0 && now == ours
}

/// Empties the clipboard if it still holds the secret put on it at `ours`,
/// and leaves anything copied since alone. True when it emptied it.
pub fn clear_if_still(ours: u32) -> bool {
    if !still_ours(unsafe { GetClipboardSequenceNumber() }, ours) {
        return false;
    }
    if unsafe { OpenClipboard(std::ptr::null_mut()) } == 0 {
        return false;
    }
    // Checked again inside, so a copy made between the two reads stays.
    let cleared = still_ours(unsafe { GetClipboardSequenceNumber() }, ours)
        && unsafe { EmptyClipboard() } != 0;
    unsafe { CloseClipboard() };
    cleared
}

/// `clear_if_still` after `seconds`, on a thread of its own.
pub fn clear_later(ours: u32, seconds: u64) {
    let started = std::thread::Builder::new()
        .name("clipboard-clear".to_string())
        .spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(seconds));
            if clear_if_still(ours) {
                log::info!("cleared a secret from the clipboard");
            }
        });
    if started.is_err() {
        log::warn!("could not start the thread that clears the clipboard");
    }
}

/// A block of global memory holding `bytes`, for SetClipboardData.
fn global_copy(bytes: &[u8]) -> Option<windows_sys::Win32::Foundation::HGLOBAL> {
    let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) };
    if handle.is_null() {
        return None;
    }
    let target = unsafe { GlobalLock(handle) } as *mut u8;
    if target.is_null() {
        unsafe { GlobalFree(handle) };
        return None;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len());
        GlobalUnlock(handle);
    }
    Some(handle)
}

/// Hands `handle` to the clipboard as `format`; frees it when the
/// clipboard did not take it. Once SetClipboardData succeeds the clipboard
/// owns the block, and freeing it here would be a double free.
fn set_data(format: u32, handle: windows_sys::Win32::Foundation::HGLOBAL) -> bool {
    let placed = !unsafe { SetClipboardData(format, handle) }.is_null();
    if !placed {
        unsafe { GlobalFree(handle) };
    }
    placed
}

fn put(owner: HWND, text: &str, private: bool) -> bool {
    let encoded = wide(text);
    let bytes: Vec<u8> = encoded.iter().flat_map(|unit| unit.to_le_bytes()).collect();
    if unsafe { OpenClipboard(owner) } == 0 {
        return false;
    }
    let Some(handle) = global_copy(&bytes) else {
        unsafe { CloseClipboard() };
        return false;
    };
    unsafe { EmptyClipboard() };
    let mut placed = true;
    if private {
        for (name, value) in PRIVATE_FORMATS {
            let format = unsafe { RegisterClipboardFormatW(wide(name).as_ptr()) };
            let marked = format != 0
                && global_copy(&value.to_le_bytes()).is_some_and(|data| set_data(format, data));
            placed &= marked;
        }
    }
    if placed {
        placed = set_data(CF_UNICODETEXT as u32, handle);
    } else {
        unsafe { GlobalFree(handle) };
    }
    unsafe { CloseClipboard() };
    placed
}

/// The text on the clipboard, or None when it holds no text or could not
/// be opened. Only reads; the clipboard keeps everything it had.
pub fn text(owner: HWND) -> Option<String> {
    if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT as u32) } == 0 {
        return None;
    }
    if unsafe { OpenClipboard(owner) } == 0 {
        return None;
    }
    let handle = unsafe { GetClipboardData(CF_UNICODETEXT as u32) };
    let mut found = None;
    if !handle.is_null() {
        let source = unsafe { GlobalLock(handle) } as *const u16;
        if !source.is_null() {
            found = Some(unsafe { crate::core::from_wide_ptr(source) });
            unsafe { GlobalUnlock(handle) };
        }
    }
    unsafe { CloseClipboard() };
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_is_cleared_only_while_the_clipboard_still_holds_it() {
        assert!(still_ours(41, 41));
        assert!(!still_ours(42, 41), "something was copied since");
        assert!(!still_ours(0, 0), "a failed copy has no number");
    }
}
