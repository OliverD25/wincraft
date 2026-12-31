//! The real list window and its hotkeys, 50 times. It needs a desktop of its
//! own that nobody sees (`CreateDesktopW`, `STARTUPINFO.lpDesktop`); on the
//! user's it does nothing. Run there:
//! `<test exe> switch_real --ignored --nocapture --test-threads=1`.

use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetGuiResources, GetProcessHandleCount, GR_GDIOBJECTS, GR_USEROBJECTS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowW, GetForegroundWindow, IsWindowVisible, PeekMessageW, MSG,
    PM_REMOVE,
};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};

use super::*;
use crate::core::{instance, wide};

/// Handles, GDI objects, windows and hotkeys, and private bytes.
fn held() -> (u32, u32, u32, usize) {
    let mut handles = 0;
    let mut memory: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    unsafe {
        let own = GetCurrentProcess();
        GetProcessHandleCount(own, &mut handles);
        K32GetProcessMemoryInfo(own, &mut memory, size);
        let gdi = GetGuiResources(own, GR_GDIOBJECTS);
        let user = GetGuiResources(own, GR_USEROBJECTS);
        (handles, gdi, user, memory.PagefileUsage)
    }
}

fn pump() {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
        unsafe { DispatchMessageW(&msg) };
    }
}

fn list_window() -> HWND {
    let class = wide(&instance::name(&LIST_CLASS));
    unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) }
}

/// How many of the list's hotkeys nobody has.
fn free(hold: Hold) -> usize {
    let none: HWND = std::ptr::null_mut();
    let take = |key: &Hotkey| unsafe { RegisterHotKey(none, 1, key.modifiers, key.vk) } != 0;
    let others = hold.others().into_iter();
    others
        .filter(|key| take(key) && unsafe { UnregisterHotKey(none, 1) } != 0)
        .count()
}

#[test]
#[ignore = "needs a desktop of its own"]
fn switch_real() {
    if key_state::is_ours() {
        println!("not run: this is the user's desktop");
        return;
    }
    // Keys nobody has, so the user's own Fleet is not in the way.
    let hold = hold("Ctrl+Alt+Shift+F24");
    let rows = demo_rows();
    let all = free(hold);
    assert!(all > 10, "{all}");
    let mut early = None;
    for turn in 1..=50 {
        let mut list =
            List::new(hold, rows.len(), super::super::list::monitor(false)).expect("a list");
        let mut walk = Walk::new(rows.len(), true, list.fits, NOW);
        assert!(list.draw(&rows, &walk, NOW));
        let window = list_window();
        assert!(!window.is_null() && unsafe { IsWindowVisible(window) } == 0);
        list.show();
        pump();
        assert!(unsafe { IsWindowVisible(window) } != 0);
        assert!(unsafe { GetForegroundWindow() } != window);
        walk.step(Step::Next);
        assert!(list.draw(&rows, &walk, NOW));
        assert_eq!(free(hold), 0, "the list has them all");
        drop(list);
        pump();
        assert!(list_window().is_null());
        assert_eq!(free(hold), all, "they are free again");
        // The icons come from a worker.
        std::thread::sleep(std::time::Duration::from_millis(100));
        emoji::came();
        if [1, 5, 20].contains(&turn) {
            println!("after {turn}: {:?}", held());
        }
        if turn == 5 {
            early = Some(held());
        }
    }
    let (early, late) = (early.expect("five"), held());
    println!("after 50: {late:?}");
    assert!(late.0 <= early.0 + 2, "handles");
    assert!(late.1 <= early.1 && late.2 <= early.2, "GDI and windows");
    assert!(late.3 <= early.3 + 2_000_000, "memory");
}
