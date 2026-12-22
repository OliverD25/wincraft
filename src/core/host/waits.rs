//! The running side of `wincraft.exe --waiting` / `--answered`: a Claude
//! Code session waits for the user, or was answered. Runs without the Host
//! borrow, like the shell hook, because the marks live outside Host.

use super::*;
use crate::core::claude_waits::{self, Ask, Kind};
use crate::core::{attention, claude_hold, clock};
use crate::core::{other_app, windows_list};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::UI::WindowsAndMessaging::{FlashWindowEx, FLASHWINFO, FLASHW_TRAY};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetCursorPos, WindowFromPoint, GA_ROOT,
};

/// How often WinCraft flashes a waiting window's taskbar button. After the
/// last flash the button stays orange until the window is activated.
const FLASH_COUNT: u32 = 3;
/// The plugin the marks are for.
const DECK_ID: &str = "claude_deck";

/// Takes one `WM_COPYDATA`. Returns 0 for a copy that is not ours, else
/// `claude_waits::reply_for` the number of windows it touched.
pub(super) fn copy_data(lparam: LPARAM) -> LRESULT {
    let Some(data) = (unsafe { (lparam as *const COPYDATASTRUCT).as_ref() }) else {
        return 0;
    };
    let bytes = if data.lpData.is_null() || data.cbData == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) }
    };
    if data.dwData == claude_hold::HOLD_CODE {
        return hold(bytes);
    }
    let Some((kind, ask, title)) = claude_waits::decode_ask(data.dwData, bytes) else {
        return 0;
    };
    let matched = match claude_waits::session_target(&title) {
        Some(session) => {
            ATTENTION.with(|attention| {
                let mut attention = attention.borrow_mut();
                match kind {
                    Kind::Waiting => attention.session_wait(session, ask),
                    Kind::Answered => {
                        attention.session_answered(session);
                        claude_hold::desk().note_answered(session, clock::now_ms());
                    }
                }
            });
            super::claude::windows_of_session(session)
        }
        None => session_windows(&title),
    };
    let touched = match kind {
        Kind::Waiting => mark_waiting(&title, &matched, ask),
        Kind::Answered => clear_answered(&title, &matched),
    };
    claude_waits::reply_for(touched)
}

/// The hook asks whether WinCraft holds a question or an approval on
/// ClaudeDeck's card. Answers `claude_hold::reply_code` of the seconds;
/// 1 is no hold.
fn hold(bytes: &[u8]) -> LRESULT {
    let hold_s = claude_hold::desk().hold();
    let request = claude_waits::decode_text(bytes).and_then(|id| {
        let folders = claude_hold::folders();
        claude_hold::read_request(claude_hold::folder_of(&folders, &id)?, &id)
    });
    let Some(request) = request.filter(|_| hold_s > 0) else {
        return claude_hold::reply_code(0);
    };
    let mut matched = super::claude::windows_of_session_how(&request.session);
    matched.extend(super::claude::terminal_of_session(&request.session));
    let hwnds: Vec<isize> = matched.iter().map(|window| window.hwnd).collect();
    let front = claude_hold::front_now(&hwnds).front;
    let fits = crate::core::claude_hook::settings::settings_path().is_some_and(|path| {
        crate::core::claude_hook::settings::status_of(&path, hold_s).connected()
    });
    let quiet = crate::core::notice::quiet::now();
    let away = crate::core::away::user_away();
    let secs = claude_hold::agree(hold_s, front, quiet, fits, away);
    let why = claude_hold::refusal(hold_s, front, quiet, fits, away)
        .map_or("held", claude_hold::refusal_words);
    let detail = chat_in_front(&matched, &request.session);
    log::info!("claude hold: {} for {} s ({why}{detail})", request.id, secs);
    if secs > 0 {
        claude_hold::desk().push_new(&request.id);
        crate::core::host::post_to_plugins(claude_hold::POST_ID);
    }
    claude_hold::reply_code(secs)
}

/// ": window ... matched by title, ..." when a window of the asking chat
/// has the keyboard, held or not.
fn chat_in_front(matched: &[super::claude::Matched], session: &str) -> String {
    let front = unsafe { GetForegroundWindow() } as isize;
    let Some(window) = matched.iter().find(|window| window.hwnd == front) else {
        return String::new();
    };
    let mut point = POINT { x: 0, y: 0 };
    let under = if unsafe { GetCursorPos(&mut point) } != 0 {
        (unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) }) as isize
    } else {
        0
    };
    let ago = claude_hold::desk()
        .answered_at(session)
        .map(|at| clock::now_ms().saturating_sub(at));
    format!(
        ": {}",
        claude_hold::chat_front_detail(window.hwnd, &window.title, window.by, under == front, ago)
    )
}

/// The visible Claude windows whose app title is `title`, or the one named
/// by `hwnd:<number>`.
fn session_windows(title: &str) -> Vec<isize> {
    windows_list::app_window_records(&|_| true)
        .into_iter()
        .filter(|(hwnd, record)| {
            if let Some(wanted) = claude_waits::window_handle(title) {
                let mut pid = 0u32;
                unsafe { GetWindowThreadProcessId(*hwnd, &mut pid) };
                return *hwnd as isize == wanted
                    && claude_waits::is_claude_app(&windows_list::exe_path(pid));
            }
            if record.title.trim() != title {
                return false;
            }
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(*hwnd, &mut pid) };
            claude_waits::shows_session(&windows_list::exe_path(pid), &record.title, title)
        })
        .map(|(hwnd, _)| hwnd as isize)
        .collect()
}

fn mark_waiting(title: &str, windows: &[isize], ask: Ask) -> usize {
    let added = ATTENTION.with(|attention| attention.borrow_mut().wait_as(windows, title, ask));
    let foreground = unsafe { GetForegroundWindow() } as isize;
    // While Fleet runs the deck it flashes for both, or a window would flash
    // twice as long.
    let flashed = if instance::is_test() || other_app::alone(DECK_ID).is_some_and(other_app::runs) {
        0
    } else {
        windows
            .iter()
            .filter(|hwnd| **hwnd != foreground)
            .map(|hwnd| flash(*hwnd))
            .count()
    };
    log::info!(
        "attention: Claude session \"{title}\" waits: {} windows matched, {added} newly marked, {flashed} taskbar buttons flashed",
        windows.len()
    );
    if added > 0 {
        refresh_arrange();
    }
    windows.len()
}

fn clear_answered(title: &str, windows: &[isize]) -> usize {
    let cleared = ATTENTION.with(|attention| attention.borrow_mut().answered(title, windows));
    marks::changed();
    let stopped = attention::stop_flashing(&cleared, instance::is_test());
    log::info!(
        "attention: Claude session \"{title}\" answered: {} windows matched, {} marks cleared, {stopped} taskbar buttons told to stop",
        windows.len(),
        cleared.len()
    );
    if !cleared.is_empty() {
        refresh_arrange();
    }
    cleared.len()
}

fn flash(hwnd: isize) {
    let info = FLASHWINFO {
        cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
        hwnd: hwnd as HWND,
        dwFlags: FLASHW_TRAY,
        uCount: FLASH_COUNT,
        dwTimeout: 0,
    };
    unsafe { FlashWindowEx(&info) };
}
