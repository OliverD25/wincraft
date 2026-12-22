//! The right tab of a Windows Terminal window. Nothing tells which tab
//! belongs to a console, and two tabs can have the same name. So the
//! console's title is a marker for a moment, the tab with that name is
//! switched to, and the title is put back. It is a best effort: a tab with
//! a fixed title never shows the marker.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows_sys::Win32::System::Console::{GetConsoleTitleW, SetConsoleTitleW};

use crate::core::app::app;
use crate::core::uia::{self, Automation};
use crate::core::{com, windows_list};

/// The class of Windows Terminal's window.
const TERMINAL_CLASS: &str = "CASCADIA_HOSTING_WINDOW_CLASS";
/// The whole search takes at most this long.
const MOST: Duration = Duration::from_secs(1);
/// Between two looks at the tabs. An agent that works writes its own title
/// again and again, so the marker is set before each look.
const LOOK_EVERY: Duration = Duration::from_millis(25);
const MOST_TITLE: usize = 4096;

/// The console's title while it is a marker. Closed for good when the time
/// is up: a late thread sets no marker any more.
#[derive(Default)]
struct Marked {
    before: Option<Vec<u16>>,
    closed: bool,
}

fn title() -> Vec<u16> {
    let mut text = vec![0u16; MOST_TITLE];
    let length = unsafe { GetConsoleTitleW(text.as_mut_ptr(), text.len() as u32) } as usize;
    text.truncate(length.min(MOST_TITLE - 1));
    text.push(0);
    text
}

/// Puts the title back when dropped, whatever happened.
struct Restore(Arc<Mutex<Marked>>);

impl Drop for Restore {
    fn drop(&mut self) {
        let mut marked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        marked.closed = true;
        if let Some(before) = marked.before.take() {
            unsafe { SetConsoleTitleW(before.as_ptr()) };
        }
    }
}

/// Sets the marker. False when the time is up.
fn mark(marked: &Mutex<Marked>, marker: &str) -> bool {
    let mut marked = marked.lock().unwrap_or_else(PoisonError::into_inner);
    if marked.closed {
        return false;
    }
    let wide = crate::core::wide(marker);
    let now = title();
    if now != wide {
        marked.before = Some(now);
        unsafe { SetConsoleTitleW(wide.as_ptr()) };
    }
    true
}

/// Looks for the marked tab until it is found or the time is up.
/// Runs on a thread of its own, which starts COM for itself.
fn find(window: isize, marker: &str, marked: &Mutex<Marked>) -> Result<(), String> {
    let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
    com::check(hr).map_err(|hr| format!("COM did not start ({})", com::hex(hr)))?;
    let found = find_with_com(window, marker, marked);
    unsafe { CoUninitialize() };
    found
}

fn find_with_com(window: isize, marker: &str, marked: &Mutex<Marked>) -> Result<(), String> {
    let automation = Automation::new()?;
    let root = automation.element_from_handle(window as HWND)?;
    if automation.find_type(&root, uia::CONTROL_TAB_ITEM).len() < 2 {
        return Ok(());
    }
    while mark(marked, marker) {
        let tabs = automation.find_all(&root, marker, Some(uia::CONTROL_TAB_ITEM));
        if let Some(tab) = tabs.first() {
            return uia::select(tab);
        }
        std::thread::sleep(LOOK_EVERY);
    }
    Err("no tab took the marker".to_string())
}

/// Switches the terminal's window to the tab of the console this process
/// holds. Takes at most `MOST`; the title is put back in every case.
pub fn select(window: isize) {
    if windows_list::class_name(window as HWND) != TERMINAL_CLASS {
        return;
    }
    let until = Instant::now() + MOST;
    let marked = Arc::new(Mutex::new(Marked::default()));
    let _restore = Restore(Arc::clone(&marked));
    let marker = format!("{} {}", app().name, std::process::id());
    let (send, done) = mpsc::channel();
    // UI Automation waits for the terminal's own process, which may hang.
    let started = std::thread::Builder::new().spawn(move || {
        let _ = send.send(find(window, &marker, &marked));
    });
    if started.is_err() {
        return;
    }
    match done.recv_timeout(until.saturating_duration_since(Instant::now())) {
        Ok(Ok(())) => {}
        Ok(Err(reason)) => eprintln!("{reason}"),
        Err(RecvTimeoutError::Timeout) => eprintln!("the tab was not found in time"),
        Err(RecvTimeoutError::Disconnected) => {}
    }
}
