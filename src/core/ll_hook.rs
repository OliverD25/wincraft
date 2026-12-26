//! A low-level keyboard or mouse hook on a thread of its own.
//!
//! Windows waits for a low-level hook before any key or click goes on. When
//! the hook is late it hands the input to Windows without asking it, and
//! after too many late answers it removes the hook without a word. The host
//! thread can be busy for a good part of a second (reading the taskbar's
//! buttons, building the strip), so a hook there can miss keys it should
//! keep. On this thread the hook only decides and posts; the work happens
//! where the post arrives.
//!
//! The hooks are put in and taken out on their own thread, which runs the
//! message loop Windows calls them from. It is a thread of the pool: some
//! hooks come and go with every change of the window in front, and each new
//! thread would cost memory for good (`deck_engine::workers`).

use std::cell::Cell;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, PeekMessageW, PostThreadMessageW, SetTimer,
    SetWindowsHookExW, UnhookWindowsHookEx, HOOKPROC, MSG, PM_NOREMOVE, WINDOWS_HOOK_ID, WM_QUIT,
};

/// How often the watchdog timer should run on a hook thread.
const WATCHDOG_EVERY: Duration = Duration::from_millis(50);
/// A gap between two timer ticks this long means the thread could not run:
/// a key that came meanwhile may have gone on without the hook.
const WATCHDOG_LATE: Duration = Duration::from_millis(150);

thread_local! {
    static LAST_TICK: Cell<Option<Instant>> = const { Cell::new(None) };
    static THREAD_NAME: Cell<&'static str> = const { Cell::new("hook") };
}

unsafe extern "system" fn watchdog(_: HWND, _: u32, _: usize, _: u32) {
    let now = Instant::now();
    let last = LAST_TICK.with(|cell| cell.replace(Some(now)));
    if let Some(last) = last {
        let gap = now.saturating_duration_since(last);
        if gap >= WATCHDOG_LATE {
            log::warn!(
                "{}: the hook thread could not run for {} ms; keys in that time may have gone on without the hook",
                THREAD_NAME.with(|name| name.get()),
                gap.as_millis()
            );
        }
    }
}

/// A thread with hooks in. `stop` takes them out; dropping it without
/// `stop` does too.
pub struct HookThread {
    thread_id: u32,
    /// Hears nothing until the hooks are out, then that nobody sends.
    out: Option<mpsc::Receiver<()>>,
}

impl HookThread {
    /// Puts `hooks` in on a thread, called `name` in the log, each a hook kind
    /// (`WH_KEYBOARD_LL`, `WH_MOUSE_LL`) and its procedure. The first must go
    /// in; the others are put in when Windows allows. None when the thread
    /// could not start or Windows refused the first hook.
    pub fn start(
        name: &'static str,
        hooks: Vec<(WINDOWS_HOOK_ID, HOOKPROC)>,
    ) -> Option<HookThread> {
        let (ready, answer) = mpsc::channel();
        let (running, out) = mpsc::channel::<()>();
        deck_engine::workers::run(move || {
            // Dropped when the hooks are out, also after a panic.
            let _running = running;
            run(name, hooks, ready);
        })
        .ok()?;
        let thread_id = answer.recv().ok().flatten()?;
        Some(HookThread {
            thread_id,
            out: Some(out),
        })
    }

    /// Takes the hooks out and waits until they are. The hook
    /// procedures must not wait for anything the caller holds meanwhile.
    pub fn stop(mut self) {
        self.end();
    }

    fn end(&mut self) {
        let Some(out) = self.out.take() else {
            return;
        };
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
        let _ = out.recv();
    }
}

impl Drop for HookThread {
    fn drop(&mut self) {
        self.end();
    }
}

fn run(
    name: &'static str,
    hooks: Vec<(WINDOWS_HOOK_ID, HOOKPROC)>,
    ready: mpsc::Sender<Option<u32>>,
) {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    // Makes the thread's message queue, so `stop` can always reach it.
    unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE) };
    THREAD_NAME.with(|cell| cell.set(name));
    // The thread may have had hooks before.
    LAST_TICK.with(|cell| cell.set(None));
    let timer = unsafe {
        SetTimer(
            std::ptr::null_mut(),
            0,
            WATCHDOG_EVERY.as_millis() as u32,
            Some(watchdog),
        )
    };
    let module = unsafe { GetModuleHandleW(std::ptr::null()) };
    let mut handles = Vec::new();
    let mut refused = false;
    for (index, (kind, procedure)) in hooks.into_iter().enumerate() {
        let handle = unsafe { SetWindowsHookExW(kind, procedure, module, 0) };
        if !handle.is_null() {
            handles.push(handle);
        } else if index == 0 {
            refused = true;
            break;
        }
    }
    let thread = unsafe { GetCurrentThreadId() };
    let _ = ready.send((!refused).then_some(thread));
    while !refused && unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe { DispatchMessageW(&msg) };
    }
    for handle in handles {
        unsafe { UnhookWindowsHookEx(handle) };
    }
    if timer != 0 {
        unsafe { KillTimer(std::ptr::null_mut(), timer) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{CallNextHookEx, WH_KEYBOARD_LL};

    /// Lets every key through, so the test never keeps one from the user.
    unsafe extern "system" fn pass(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    #[test]
    fn a_hook_thread_starts_and_ends_cleanly() {
        let thread = HookThread::start("test hook", vec![(WH_KEYBOARD_LL, Some(pass))])
            .expect("Windows refused a pass-through keyboard hook");
        assert_ne!(thread.thread_id, 0);
        // Returns only once the thread has taken the hook out.
        thread.stop();
    }

    #[test]
    fn hooks_that_come_and_go_start_no_new_threads() {
        let hooks = || vec![(WH_KEYBOARD_LL, Some(pass as _))];
        let mut threads = std::collections::BTreeSet::new();
        for _ in 0..30 {
            let thread = HookThread::start("test hook", hooks()).expect("the hook");
            threads.insert(thread.thread_id);
            thread.stop();
            // The thread is back in the pool a moment after its hooks are out.
            std::thread::sleep(Duration::from_millis(2));
        }
        // Other tests use the pool at the same time.
        assert!(threads.len() < 15, "{} threads for 30 hooks", threads.len());
    }

    #[test]
    fn a_refused_first_hook_starts_nothing() {
        // No procedure: Windows refuses the hook.
        assert!(HookThread::start("test hook", vec![(WH_KEYBOARD_LL, None)]).is_none());
    }
}
