//! WinCraft's side of a question or an approval that waits on Fleet's
//! card (`deck_engine::hold` has the files and the rules): which window is
//! in front, and the one `WM_COPYDATA` between the hook (`--claude-hook`)
//! and the running WinCraft. The hook sends `HOLD_CODE` with the request's
//! id as text; WinCraft answers `1 + seconds`, and 1 or 0 means no hold. The
//! requests are under `%LOCALAPPDATA%\WinCraft\claude-hook\holds\`, or in
//! Fleet's folder when the hook is Fleet's exe.
//!
//! The desk (what is held, who was answered) is a static, because the
//! `WM_COPYDATA` runs outside the plugins.

use std::path::{Path, PathBuf};

use deck_engine::agent::hook::Asks;
use deck_engine::agent::Agent;
use deck_engine::card::held::Asked;
use deck_engine::claude::AGENT;

pub use deck_engine::hold::*;

use crate::core::agents::{self, Pc};
use crate::core::app::app;
use crate::core::claude_hook;
use crate::core::claude_waits::{self, is_claude_app};

/// The `dwData` of the hook's "will you hold this?" copy.
pub const HOLD_CODE: usize = 0x5743_0004;
/// The `host::post_to_plugins` id that says a new request is held.
pub const POST_ID: usize = 0xC1A0_DEC5;

static DESK: Desk = Desk::new();

/// What the running WinCraft holds.
pub fn desk() -> &'static Desk {
    &DESK
}

/// The folders of the held questions, for either app's hook
/// (`claude_hook::state_dirs`).
pub fn folders() -> Vec<PathBuf> {
    let dirs = claude_hook::state_dirs();
    dirs.iter().map(|dir| dir_in(dir)).collect()
}

/// What a held request asks, in the words of the agent whose hook wrote it.
pub fn asked(request: &Request, in_app: bool) -> Option<Asked> {
    Asked::of(agent(request.agent())?, request, in_app)
}

/// What the hook prints for this reply (`held::Print`). The hook can be the
/// other app's, of another version, so the app that holds the question
/// decides the text.
pub fn printed(name: &str, asks: &Asks, reply: &Reply) -> Option<String> {
    let text = agent(name)?.answer(asks, reply, claude_hook::denied(app()));
    Some(text.unwrap_or_default())
}

fn agent(name: &str) -> Option<&'static dyn Agent> {
    if name == AGENT {
        return Some(&**agents::claude());
    }
    Some(&**agents::engine().named(name)?)
}

pub fn write_request(dir: &Path, request: &Request) -> Result<(), String> {
    deck_engine::hold::write_request(&Pc, dir, request)
}

/// Why WinCraft does not hold, for the log.
pub fn refusal_words(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Off => "off",
        Refusal::Away => "you are away from the PC",
        Refusal::ChatInFront => "the chat in front",
        Refusal::AgentAppInFront => "Claude in front",
        Refusal::Quiet => "Windows asks for quiet",
        Refusal::HookTooShort => "hook too short or off",
    }
}

/// The window in front now, as `front_now` sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontNow {
    pub front: Front,
    /// For a Claude app window: the chat it shows (Fleet's id), when
    /// WinCraft can tell.
    pub shows: Option<String>,
    /// The mouse pointer is over the window in front, or over another
    /// window of the chat it shows.
    pub mouse_on_it: bool,
}

/// The top-level window under the mouse pointer; 0 when none.
fn window_under_mouse() -> isize {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetCursorPos, WindowFromPoint, GA_ROOT,
    };
    let mut point = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut point) } == 0 {
        return 0;
    }
    (unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) }) as isize
}

/// The window in front now, sorted; `chat` are the asking chat's own
/// windows. It counts as the chat (`Front::Chat`) only with the mouse
/// pointer over one of them as well (`at_chat`). A window of the Claude app
/// counts as the agent's app only when `agent` is Claude Code: another
/// agent's question never shows there.
pub fn front_now(chat: &[isize], agent: &str) -> FrontNow {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    let hwnd = unsafe { GetForegroundWindow() };
    let mut pid = 0u32;
    if !hwnd.is_null() {
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    }
    let exe = if pid == 0 {
        String::new()
    } else {
        crate::core::windows_list::exe_path(pid)
    };
    let front_hwnd = hwnd as isize;
    let agent_app = agent == AGENT && is_claude_app(&exe);
    let under = window_under_mouse();
    let is_chat = at_chat(chat.contains(&front_hwnd), chat.contains(&under));
    let chat_of = |window: isize| {
        crate::core::claude_windows::chats_of(&[window])
            .into_iter()
            .next()
            .map(|(_, id)| id)
    };
    let shows = if !is_chat && agent_app {
        chat_of(front_hwnd)
    } else {
        None
    };
    let mouse_on_it = under != 0
        && (under == front_hwnd
            || chat.contains(&under)
            || shows.is_some() && chat_of(under) == shows);
    let front = with_mouse(
        front_kind(Seen {
            is_chat,
            own: pid != 0 && pid == std::process::id(),
            agent_app,
            shows_chat: shows.is_some(),
        }),
        mouse_on_it,
    );
    FrontNow {
        front: if crate::core::away::hold_any_time() {
            Front::Other
        } else {
            front
        },
        shows,
        mouse_on_it,
    }
}

/// The `WM_COPYDATA` result for a hold of `secs`.
pub fn reply_code(secs: u64) -> isize {
    secs.min(3600) as isize + 1
}

/// The hold the hook reads from that result; 0 for none, also from a
/// WinCraft too old to know the code (it answers 0).
pub fn secs_from(result: usize) -> u64 {
    result.saturating_sub(1).min(3600) as u64
}

/// The hook's side: asks the app with this host window to hold request
/// `id`. Returns the hold in seconds; 0 when it does not hold.
pub fn ask(hwnd: isize, id: &str) -> u64 {
    secs_from(claude_waits::send(hwnd, HOLD_CODE, id))
}

/// The log's detail for "the chat in front": which window was given to
/// the chat and how, whether the mouse is over it, and how long ago the
/// chat was last answered. So a refusal the user disputes explains itself.
pub fn chat_front_detail(
    hwnd: isize,
    title: &str,
    by: &str,
    mouse_over: bool,
    answered_ago_ms: Option<u64>,
) -> String {
    let mouse = if mouse_over {
        "mouse over it"
    } else {
        "mouse over another window"
    };
    let answered = answered_ago_ms.map_or_else(
        || "not answered lately".to_string(),
        |ago| format!("answered {} s ago", ago / 1000),
    );
    format!("window {hwnd:#x} \"{title}\" matched by {by}, {mouse}, {answered}")
}

#[cfg(test)]
mod tests;
