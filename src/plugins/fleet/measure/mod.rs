//! Measures Fleet from the inside, for `tools\measure-fleet.ps1`. A test
//! instance started with `--measure=<plan>:<file>` runs a fixed script in
//! its own window and writes a line of JSON per time into the file. The
//! script's keys and clicks go into the window's own frame input: Windows
//! is sent none, the window never becomes the one in front, and it stands
//! beside the monitors, where nobody sees it.
//!
//! Without the flag nothing here runs.

pub(super) mod meter;
pub(super) mod script;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use windows_sys::Win32::Foundation::{FILETIME, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{RedrawWindow, RDW_INTERNALPAINT};
use windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, GetProcessTimes,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetSystemMetrics, SetWindowPos, SetWindowsHookExW, HCBT_ACTIVATE, SM_CXSCREEN,
    SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE,
    SWP_NOZORDER, WH_CBT,
};

use crate::core::{clock, host};

use super::window::DeckUi;
use super::{Fleet, Handle, ACTION_OPEN};
use meter::Meter;

/// The `host::post_to_plugins` id of what the script asks the host thread.
pub(super) const POST_ID: usize = 0xC1A0_DEC7;
/// The window's size in points, the one Fleet is drawn and tested at.
const SIZE: [i32; 2] = [1463, 1598];
/// How much of the window a run on screen shows, in pixels.
const CORNER: i32 = 300;

/// What a run does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The whole script; else only the start and the first opening.
    pub whole: bool,
    /// There are no chats, so an empty list is what the window shows.
    pub no_chats: bool,
    /// A corner of the window is on the screen.
    pub corner: bool,
    /// Where the times go.
    pub file: PathBuf,
}

/// `first:<file>` or `whole:<file>`, with the words `none` (no chats) and
/// `corner` after a comma: `first,corner:C:\times.txt`.
pub fn parse(value: &str) -> Option<Plan> {
    let (words, file) = value.split_once(':')?;
    let mut plan = Plan {
        whole: false,
        no_chats: false,
        corner: false,
        file: PathBuf::from(file.trim()),
    };
    for word in words.split(',') {
        match word {
            "first" => {}
            "whole" => plan.whole = true,
            "none" => plan.no_chats = true,
            "corner" => plan.corner = true,
            _ => return None,
        }
    }
    (!file.trim().is_empty()).then_some(plan)
}

static PLAN: OnceLock<Plan> = OnceLock::new();

#[cfg(test)]
pub fn on() -> bool {
    PLAN.get().is_some()
}

/// Turns the measuring on. Only the scene flags of a test instance call it.
pub fn set(plan: &str) {
    if let Some(plan) = parse(plan) {
        let _ = PLAN.set(plan);
    }
}

/// What the script asks the host thread to do.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Ask {
    Nothing,
    /// The app runs: start the script.
    Begin,
    Show,
    Hide,
    /// The list of the switcher, drawn and not shown.
    Switch,
}

/// How long the host thread took for `Ask::Switch`, in milliseconds.
static SWITCHED: Mutex<Option<Vec<f64>>> = Mutex::new(None);

static ASK: AtomicU8 = AtomicU8::new(Ask::Nothing as u8);

fn ask(what: Ask) {
    ASK.store(what as u8, Ordering::Release);
    host::post_to_plugins(POST_ID);
}

/// From the plugin's `init`: the script begins with the message loop, when
/// the tray icon is there and the hotkeys are registered.
pub(super) fn start() {
    if PLAN.get().is_some() {
        ask(Ask::Begin);
    }
}

/// On the host thread, where the open key and the tray menu are answered.
pub(super) fn on_post(fleet: &mut Fleet) {
    let Some(plan) = PLAN.get() else {
        return;
    };
    match ASK.swap(Ask::Nothing as u8, Ordering::AcqRel) {
        what if what == Ask::Begin as u8 => {
            let ran_ms = own_times().0;
            let meter = meter(&fleet.shared, &fleet.home.state);
            let started = std::thread::Builder::new()
                .name("fleet-measure".into())
                .spawn(move || script::run(plan, &meter, ran_ms));
            if let Err(err) = started {
                log::error!("Fleet: the measuring could not start: {err}");
            }
        }
        what if what == Ask::Show as u8 => {
            // As after an update: the keyboard stays where the user has it.
            if let Ok(mut shared) = fleet.shared.lock() {
                shared.after_update = true;
            }
            super::WinCraftPlugin::on_hotkey(fleet, ACTION_OPEN);
        }
        what if what == Ask::Hide as u8 => {
            if let Ok(mut shared) = fleet.shared.lock() {
                shared.home.hide_wanted = true;
            }
            fleet.open();
        }
        what if what == Ask::Switch as u8 => {
            let took = fleet.switch_measured();
            if let Ok(mut switched) = SWITCHED.lock() {
                *switched = Some(took);
            }
        }
        _ => {}
    }
}

fn meter(shared: &Handle, state: &Arc<Mutex<DeckUi>>) -> Arc<Meter> {
    static METER: OnceLock<Arc<Meter>> = OnceLock::new();
    Arc::clone(METER.get_or_init(|| Arc::new(Meter::new(shared, state))))
}

/// On each main frame of an open window: the meter joins egui once, and
/// from then on no window of this thread can come to the front.
pub(super) fn attach(ctx: &egui::Context, shared: &Handle, state: &Arc<Mutex<DeckUi>>) {
    thread_local! {
        static DONE: Cell<bool> = const { Cell::new(false) };
    }
    if PLAN.get().is_none() || DONE.replace(true) {
        return;
    }
    let thread = unsafe { GetCurrentThreadId() };
    let hook = unsafe { SetWindowsHookExW(WH_CBT, Some(stay_back), std::ptr::null_mut(), thread) };
    if hook.is_null() {
        log::warn!("Fleet: the measured window could take the keyboard");
    }
    meter(shared, state).join(ctx);
}

/// Refuses every activation, so the user's keys never go to the test.
unsafe extern "system" fn stay_back(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_ACTIVATE as i32 {
        return 1;
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

/// Puts the window beside all monitors before it shows, or all but a corner
/// of it below the main one.
pub(super) fn place(window: isize) {
    let Some(plan) = PLAN.get() else {
        return;
    };
    let metric = |index| unsafe { GetSystemMetrics(index) };
    let (x, y) = if plan.corner {
        (metric(SM_CXSCREEN) - CORNER, metric(SM_CYSCREEN) - CORNER)
    } else {
        let right = metric(SM_XVIRTUALSCREEN) + metric(SM_CXVIRTUALSCREEN);
        (right + 100, metric(SM_YVIRTUALSCREEN))
    };
    // The first move may change the scale; the second one has the size for it.
    for _ in 0..2 {
        let dpi = unsafe { GetDpiForWindow(window as HWND) }.max(96) as i32;
        let [width, height] = SIZE.map(|points| points * dpi / 96);
        let how = SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe {
            SetWindowPos(
                window as HWND,
                std::ptr::null_mut(),
                x,
                y,
                width,
                height,
                how,
            )
        };
    }
}

/// Windows asks a window that comes on screen to paint itself, but not one
/// that no monitor shows. Then the next frame never comes: egui waits for a
/// paint it asked for while the window was hidden. So the message is sent
/// here.
pub(super) fn shown(window: isize) {
    if PLAN.get().is_some() {
        let (none, no_part) = (std::ptr::null(), std::ptr::null_mut());
        unsafe { RedrawWindow(window as HWND, none, no_part, RDW_INTERNALPAINT) };
    }
}

/// How long ago the user touched the PC. While measuring it is always now,
/// as the marks stand still when nobody is there.
pub(super) fn input_idle_ms() -> u64 {
    match PLAN.get() {
        Some(_) => 0,
        None => clock::input_idle_ms(),
    }
}

/// How long this process exists, and how long it kept a processor busy, in
/// milliseconds.
fn own_times() -> (f64, f64) {
    const NONE: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let ticks =
        |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    let (mut made, mut ended, mut system, mut user, mut now) = (NONE, NONE, NONE, NONE, NONE);
    unsafe {
        GetSystemTimeAsFileTime(&mut now);
        GetProcessTimes(
            GetCurrentProcess(),
            &mut made,
            &mut ended,
            &mut system,
            &mut user,
        )
    };
    let ms = |ticks: u64| ticks as f64 / 10_000.0;
    (
        ms(ticks(now).saturating_sub(ticks(made))),
        ms(ticks(system) + ticks(user)),
    )
}

/// The file that tells the script to go on after its phase `used`.
fn go_on_file(file: &Path) -> PathBuf {
    file.with_extension("go")
}
