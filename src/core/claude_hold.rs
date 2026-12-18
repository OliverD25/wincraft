//! A question or an approval that waits on ClaudeDeck's card: the channel
//! between WinCraft's Claude Code hook (`--claude-hook`) and the running
//! WinCraft.
//!
//! 1. The hook writes the request, `<id>.ask.json`, under
//!    `%LOCALAPPDATA%\WinCraft\claude-hook\holds\`, and asks the running
//!    WinCraft with one `WM_COPYDATA` (`HOLD_CODE`, the id as text)
//!    whether it holds it. WinCraft answers `1 + seconds`; 1 or 0 means
//!    no hold, and the hook exits at once with no output, as before.
//! 2. WinCraft shows the card. The user's answer is written once, with
//!    create-new, to `<id>.reply.json`: the first answer wins.
//! 3. The hook waits for the reply up to the hold time. It takes the reply
//!    by renaming it, so WinCraft can tell a reply it took from one it
//!    did not (`answer`). Then it removes the request: a missing request
//!    tells WinCraft the hook is done.
//!
//! The policy, the new requests and the answered chats live in statics,
//! because the `WM_COPYDATA` runs outside the plugins.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::config;

/// The `dwData` of the hook's "will you hold this?" copy.
pub const HOLD_CODE: usize = 0x5743_0004;
/// The `host::post_to_plugins` id that says a new request is held.
pub const POST_ID: usize = 0xC1A0_DEC5;
/// Requests older than this are left over from a hook that was stopped.
const STALE_MS: u64 = 60 * 60 * 1000;

/// What the hook hands to WinCraft.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Request {
    pub id: String,
    /// Claude Code's session id.
    pub session: String,
    /// A permission request; else a question (AskUserQuestion).
    pub approval: bool,
    pub tool_name: String,
    pub tool_input: Value,
    pub cwd: String,
    /// The hook's process, so WinCraft sees when it ended.
    pub pid: u32,
    /// When the hook wrote it, in Unix ms.
    pub at: u64,
}

/// The user's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "snake_case")]
pub enum Reply {
    /// Each question's exact text and the answer to it.
    Answers {
        answers: Vec<(String, String)>,
    },
    Allow,
    Deny,
    /// "Answer in the app": the hook stops waiting and prints nothing.
    Pass,
}

/// What became of an answer WinCraft wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The hook has it.
    Taken,
    /// The hook stopped waiting first: the question went to the app.
    TooLate,
    /// Another answer was written first.
    Already,
    /// The file could not be written.
    Failed,
}

/// Only letters, digits, `-` and `_`, so an id is a safe file name.
pub fn safe_id(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(120)
        .collect()
}

pub fn dir_in(state_dir: &Path) -> PathBuf {
    state_dir.join("holds")
}

pub fn ask_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{}.ask.json", safe_id(id)))
}

pub fn reply_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{}.reply.json", safe_id(id)))
}

fn taken_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{}.taken.json", safe_id(id)))
}

pub fn write_request(dir: &Path, request: &Request) -> Result<(), String> {
    let text = serde_json::to_string(request).map_err(|err| err.to_string())?;
    config::write_atomic(&ask_path(dir, &request.id), &text)
}

pub fn read_request(dir: &Path, id: &str) -> Option<Request> {
    let text = std::fs::read_to_string(ask_path(dir, id)).ok()?;
    serde_json::from_str(config::strip_bom(&text)).ok()
}

/// Whether the hook still waits for this request.
pub fn waiting(dir: &Path, id: &str) -> bool {
    ask_path(dir, id).exists()
}

/// WinCraft's side: writes the user's answer, once. The hook takes it
/// within a moment, or has stopped waiting.
pub fn answer(dir: &Path, id: &str, reply: &Reply) -> Sent {
    if !waiting(dir, id) {
        return Sent::TooLate;
    }
    let Ok(text) = serde_json::to_string(reply) else {
        return Sent::Failed;
    };
    let path = reply_path(dir, id);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    let mut file = match file {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => return Sent::Already,
        Err(_) => return Sent::Failed,
    };
    use std::io::Write;
    if file.write_all(text.as_bytes()).is_err() {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Sent::Failed;
    }
    drop(file);
    // The hook may have stopped between the check and the write: a reply
    // it never took is taken back, so the card does not claim it went.
    if !waiting(dir, id) && std::fs::remove_file(&path).is_ok() {
        return Sent::TooLate;
    }
    Sent::Taken
}

/// The hook's side: takes the reply if there is one. The rename is the
/// moment it is taken.
pub fn take_reply(dir: &Path, id: &str) -> Option<Reply> {
    let taken = taken_path(dir, id);
    std::fs::rename(reply_path(dir, id), &taken).ok()?;
    let text = std::fs::read_to_string(&taken).ok();
    let _ = std::fs::remove_file(&taken);
    serde_json::from_str(config::strip_bom(&text?)).ok()
}

/// The hook's side: waits for the reply up to `hold`, looking every
/// `every`, then stops waiting. None when nobody answered in time.
pub fn wait(dir: &Path, id: &str, hold: Duration, every: Duration) -> Option<Reply> {
    let start = Instant::now();
    loop {
        if let Some(reply) = take_reply(dir, id) {
            finish(dir, id);
            return Some(reply);
        }
        if start.elapsed() >= hold || !waiting(dir, id) {
            break;
        }
        std::thread::sleep(every.min(hold.saturating_sub(start.elapsed())));
    }
    // The request goes first, so an answer written after this is taken
    // back by `answer`; one written before it is still taken here.
    let _ = std::fs::remove_file(ask_path(dir, id));
    let reply = take_reply(dir, id);
    finish(dir, id);
    reply
}

/// Removes every file of a request.
pub fn finish(dir: &Path, id: &str) {
    for path in [ask_path(dir, id), reply_path(dir, id), taken_path(dir, id)] {
        let _ = std::fs::remove_file(path);
    }
}

/// Removes the files of requests older than an hour, left by a hook that
/// was stopped before it could.
pub fn sweep(dir: &Path, now: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(id) = name.strip_suffix(".ask.json") else {
            continue;
        };
        let old = read_request(dir, id).is_none_or(|request| request.at + STALE_MS < now);
        if old {
            finish(dir, id);
        }
    }
}

/// What the window in front is, when WinCraft decides about a hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// The chat's own window.
    Chat,
    /// A window of the Claude desktop app whose chat WinCraft cannot tell
    /// (the main window titled "Claude"). The user may be looking at the
    /// asking chat there; the app greys a held question out, so WinCraft
    /// lets it be.
    ClaudeApp,
    /// A window of the Claude desktop app that shows another chat, known
    /// by its title or size. The user is busy with that chat, so the
    /// question can wait on the card (2026-12-16: a question asked while
    /// another chat was in front showed only "needs you").
    OtherChat,
    /// One of WinCraft's own windows, the answer card among them.
    Own,
    Other,
}

/// Sorts the window in front: `is_chat` when it is the chat's own
/// window, `shows_chat` when it shows a chat WinCraft can name, `pid` its
/// process, `exe` that process's program path.
pub fn front_kind(is_chat: bool, shows_chat: bool, pid: u32, own_pid: u32, exe: &str) -> Front {
    if is_chat {
        Front::Chat
    } else if pid != 0 && pid == own_pid {
        Front::Own
    } else if crate::core::claude_waits::is_claude_app(exe) {
        if shows_chat {
            Front::OtherChat
        } else {
            Front::ClaudeApp
        }
    } else {
        Front::Other
    }
}

/// Whether the user is at the asking chat: one of its windows has the
/// keyboard and the mouse pointer is over one of its windows too. The
/// keyboard alone stays on a chat after the user answered there, while
/// they read another chat without clicking it (2026-12-16: every "the
/// chat in front" refusal came seconds after an answer in that chat).
pub fn at_chat(has_keyboard: bool, mouse_over_chat: bool) -> bool {
    has_keyboard && mouse_over_chat
}

/// The window in front now, as `front_now` sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontNow {
    pub front: Front,
    /// For a Claude app window: the chat it shows (ClaudeDeck's id), when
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
/// pointer over one of them as well (`at_chat`).
pub fn front_now(chat: &[isize]) -> FrontNow {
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
    let under = window_under_mouse();
    let is_chat = at_chat(chat.contains(&front_hwnd), chat.contains(&under));
    let chat_of = |window: isize| {
        crate::core::claude_windows::chats_of(&[window])
            .into_iter()
            .next()
            .map(|(_, id)| id)
    };
    let shows = if !is_chat && crate::core::claude_waits::is_claude_app(&exe) {
        chat_of(front_hwnd)
    } else {
        None
    };
    let mouse_on_it = under != 0
        && (under == front_hwnd
            || chat.contains(&under)
            || shows.is_some() && chat_of(under) == shows);
    let front = with_mouse(
        front_kind(is_chat, shows.is_some(), pid, std::process::id(), &exe),
        mouse_on_it,
    );
    FrontNow {
        front,
        shows,
        mouse_on_it,
    }
}

/// A Claude app window whose chat WinCraft cannot tell counts only while
/// the mouse is on it too (decided 2026-12-17: switching windows with
/// Alt+Tab ended 15 of 19 cards early); without the mouse it is any other
/// window.
pub fn with_mouse(front: Front, mouse_on_it: bool) -> Front {
    if front == Front::ClaudeApp && !mouse_on_it {
        Front::Other
    } else {
        front
    }
}

/// Why WinCraft does not hold; None when it holds. It holds only when the
/// user switched it on, neither the chat's own window nor a Claude app
/// window that may show it is in front (one that shows another chat is
/// fine), Windows does not ask for quiet, the user is not away from the PC
/// (a held question would never reach the Claude app on their phone), and
/// the hook's timeout in settings.json leaves room for the hold.
pub fn refusal(
    hold_s: u64,
    front: Front,
    quiet: bool,
    hook_fits: bool,
    away: bool,
) -> Option<&'static str> {
    if hold_s == 0 {
        Some("off")
    } else if away {
        Some("you are away from the PC")
    } else if front == Front::Chat {
        Some("the chat in front")
    } else if front == Front::ClaudeApp {
        Some("Claude in front")
    } else if quiet {
        Some("Windows asks for quiet")
    } else if !hook_fits {
        Some("hook too short or off")
    } else {
        None
    }
}

/// WinCraft's answer to a hold copy: how long it holds, in seconds (0:
/// no hold). See `refusal`.
pub fn agree(hold_s: u64, front: Front, quiet: bool, hook_fits: bool, away: bool) -> u64 {
    if refusal(hold_s, front, quiet, hook_fits, away).is_some() {
        0
    } else {
        hold_s
    }
}

/// Which held questions the window in front lets go to the app at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Release {
    Nothing,
    /// A Claude app window whose chat WinCraft cannot tell: the user may
    /// be looking at any of them.
    All,
    /// A Claude app window that shows this chat (ClaudeDeck's id): only
    /// its questions go.
    Chat(String),
}

/// While questions are held: which ones the window in front (`front_now`
/// with no chat windows) lets go to the app. Only the Claude app does;
/// WinCraft's own card taking the keyboard never does. A window that
/// shows a held chat lets its questions go only with the mouse pointer on
/// it too (`at_chat`), so a chat that kept the keyboard after an answer
/// does not close its next question's card.
pub fn releases(front: Front, shows: Option<String>, mouse_on_it: bool) -> Release {
    match (front, shows) {
        (Front::ClaudeApp, _) | (Front::OtherChat, None) if mouse_on_it => Release::All,
        (Front::OtherChat, Some(chat)) if mouse_on_it => Release::Chat(chat),
        _ => Release::Nothing,
    }
}

/// Which held questions the user being away lets go to the app at once:
/// all of them, so they show in the Claude app on the phone.
pub fn away_releases(away: bool) -> Release {
    if away {
        Release::All
    } else {
        Release::Nothing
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

/// The hook's side: asks the running WinCraft to hold request `id`.
/// Returns the hold in seconds; 0 when no WinCraft runs or it does not
/// hold.
pub fn ask_wincraft(id: &str) -> u64 {
    crate::core::claude_waits::send(HOLD_CODE, id).map_or(0, secs_from)
}

// The running WinCraft's side.

/// The hold time while "Answer from the card" is on; 0 while it is off.
static HOLD_S: AtomicU64 = AtomicU64::new(0);
/// Requests WinCraft agreed to hold that the plugin has not taken yet.
static NEW: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// When each chat (Claude Code session id) was last answered, in Unix ms.
static ANSWERED: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

/// ClaudeDeck sets the hold time; 0 switches holding off.
pub fn set_hold(secs: u64) {
    HOLD_S.store(secs, Ordering::Relaxed);
}

pub fn hold() -> u64 {
    HOLD_S.load(Ordering::Relaxed)
}

/// A request WinCraft agreed to hold.
pub fn push_new(id: &str) {
    if let Ok(mut new) = NEW.lock() {
        new.push(id.to_string());
    }
}

/// The requests held since the last call.
pub fn take_new() -> Vec<String> {
    NEW.lock()
        .map(|mut new| std::mem::take(&mut *new))
        .unwrap_or_default()
}

/// The hook said this chat was answered.
pub fn note_answered(session: &str, now: u64) {
    if let Ok(mut answered) = ANSWERED.lock() {
        let map = answered.get_or_insert_with(HashMap::new);
        map.retain(|_, at| at.saturating_add(STALE_MS) >= now);
        map.insert(session.to_string(), now);
    }
}

/// When this chat was last answered, in Unix ms.
pub fn answered_at(session: &str) -> Option<u64> {
    ANSWERED
        .lock()
        .ok()
        .and_then(|answered| answered.as_ref()?.get(session).copied())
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

/// Whether this chat was answered at `since` or later.
pub fn answered_since(session: &str, since: u64) -> bool {
    ANSWERED.lock().is_ok_and(|answered| {
        answered
            .as_ref()
            .and_then(|map| map.get(session))
            .is_some_and(|at| *at >= since)
    })
}

#[cfg(test)]
mod tests;
