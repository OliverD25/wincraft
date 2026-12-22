//! The detailed log's window-in-front watcher, on one thread that exists
//! only while the log is on. It only reads; it changes no key or window.
//! It writes every change of the window in front (a WinEvent hook for
//! `EVENT_SYSTEM_FOREGROUND`) with class, program name, process id and
//! handle, never the window title, and says whether WinCraft asked for it
//! (see `note_ask`).

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::{GetCurrentThreadId, INFINITE};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetWindowThreadProcessId, MsgWaitForMultipleObjects, PeekMessageW,
    PostThreadMessageW, TranslateMessage, EVENT_SYSTEM_FOREGROUND, MSG, PM_NOREMOVE, PM_REMOVE,
    QS_ALLINPUT, WINEVENT_OUTOFCONTEXT, WM_QUIT,
};

use crate::core::app::app;
use crate::core::windows_list;

struct Running {
    thread_id: u32,
    thread: std::thread::JoinHandle<()>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

fn running() -> std::sync::MutexGuard<'static, Option<Running>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts the watcher thread, unless it runs.
pub fn start() {
    let mut slot = running();
    if slot.is_some() {
        return;
    }
    let (ready, answer) = std::sync::mpsc::channel();
    let thread = std::thread::Builder::new()
        .name("detailed watch".to_string())
        .spawn(move || run(ready));
    let Ok(thread) = thread else {
        log::warn!("detailed log: no watcher thread");
        return;
    };
    match answer.recv() {
        Ok(thread_id) => *slot = Some(Running { thread_id, thread }),
        Err(_) => {
            let _ = thread.join();
        }
    }
}

/// Ends the watcher thread and waits for it.
pub fn stop() {
    let Some(running) = running().take() else {
        return;
    };
    unsafe { PostThreadMessageW(running.thread_id, WM_QUIT, 0, 0) };
    let _ = running.thread.join();
}

fn run(ready: std::sync::mpsc::Sender<u32>) {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    // Makes the thread's message queue, so `stop` can always reach it.
    unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE) };
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
    if hook.is_null() {
        crate::detailed!("front: the window-in-front watcher could not start");
    }
    let _ = ready.send(unsafe { GetCurrentThreadId() });
    'outer: loop {
        unsafe { MsgWaitForMultipleObjects(0, std::ptr::null(), 0, INFINITE, QS_ALLINPUT) };
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if msg.message == WM_QUIT {
                break 'outer;
            }
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    if !hook.is_null() {
        unsafe { UnhookWinEvent(hook) };
    }
}

/// What WinCraft last did to bring a window to the front, for the line of
/// the change that follows.
struct Ask {
    hwnd: isize,
    at: Instant,
    how: String,
}

static LAST_ASK: Mutex<Option<Ask>> = Mutex::new(None);

/// A change to `hwnd` this soon after WinCraft asked for it counts as
/// asked for.
const ASK_COUNTS: Duration = Duration::from_secs(2);

/// WinCraft asked Windows to bring `hwnd` to the front, and `how` it went.
/// Only while the log is on.
pub fn note_ask(hwnd: HWND, how: &str) {
    if !super::on() {
        return;
    }
    *LAST_ASK.lock().unwrap_or_else(PoisonError::into_inner) = Some(Ask {
        hwnd: hwnd as isize,
        at: Instant::now(),
        how: how.to_string(),
    });
}

fn asked_for(hwnd: isize) -> Option<String> {
    let last = LAST_ASK.lock().unwrap_or_else(PoisonError::into_inner);
    last.as_ref()
        .filter(|ask| ask.hwnd == hwnd && ask.at.elapsed() < ASK_COUNTS)
        .map(|ask| {
            format!(
                "asked by {app} {} ms before ({})",
                ask.at.elapsed().as_millis(),
                ask.how,
                app = app().name
            )
        })
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    if !super::on() {
        return;
    }
    let mut pid = 0u32;
    let thread = unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    let exe = windows_list::exe_path(pid);
    let exe = exe.rsplit('\\').next().unwrap_or("");
    let asked = asked_for(hwnd as isize)
        .unwrap_or_else(|| app().words("not asked by WinCraft").into_owned());
    crate::detailed!(
        "front: {:#x} class \"{}\" exe \"{exe}\" pid {pid} thread {thread}; {asked}",
        hwnd as isize,
        windows_list::class_name(hwnd),
    );
}
