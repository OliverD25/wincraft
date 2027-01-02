//! Which Claude chats have a window open now, and which of those wait for
//! the user, for Fleet. The waiting marks live on the host thread, so
//! the host writes this list there (on `HostRequest::FleetRefresh`)
//! and Fleet's window reads it on the UI thread.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use deck_engine::chats::{Ask, Wait};
use deck_engine::snapshot::Shown;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

use super::claude_sessions::{self, Popout, Session, ShownWindow};
use super::windows_list;

/// One open window of the Claude desktop app and the chat it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatWindow {
    pub hwnd: isize,
    /// The chat's `sessionId`.
    pub session_id: String,
    /// When a Claude Code hook said the chat waits, in Unix milliseconds.
    pub waiting_since: Option<u64>,
    /// The hook said the wait is a permission prompt, not a question.
    pub approval: bool,
}

impl ChatWindow {
    /// What the chat waits for, in the engine's words. The hook gives no
    /// text; the question itself is read from the transcript.
    pub fn wait(&self) -> Option<Wait> {
        self.waiting_since.map(|since| Wait {
            ask: match self.approval {
                true => Ask::Approval,
                false => Ask::Question,
            },
            text: None,
            since,
        })
    }
}

/// The open chat windows, then the chats that wait and have none, as the
/// engine takes them.
pub fn shown(windows: &[ChatWindow], windowless: &[ChatWindow]) -> Vec<Shown> {
    let of = |chat: &ChatWindow, window| Shown {
        chat: chat.session_id.as_str().into(),
        window,
        wait: chat.wait(),
    };
    windows
        .iter()
        .map(|chat| of(chat, Some(chat.hwnd.into())))
        .chain(windowless.iter().map(|chat| of(chat, None)))
        .collect()
}

/// Chats with no window whose last words Fleet shows now, by key.
static ROWS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Has the last words of these chats read, like those of the chats with a
/// window.
pub fn set_rows(ids: BTreeSet<String>) {
    if let Ok(mut rows) = ROWS.lock() {
        if *rows != ids {
            *rows = ids;
        }
    }
}

pub fn is_row(id: &str) -> bool {
    ROWS.lock().is_ok_and(|rows| rows.contains(id))
}

/// What one read of the open windows found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Open {
    pub windows: Vec<ChatWindow>,
    /// The main window of the Claude app, which is no chat's own. Another
    /// one than before means that the app restarted.
    pub main: Option<isize>,
}

struct Latest {
    open: Open,
    /// False before the first read: then no window in the list says nothing.
    read: bool,
}

static LATEST: Mutex<Latest> = Mutex::new(Latest {
    open: Open {
        windows: Vec::new(),
        main: None,
    },
    read: false,
});
/// Chats that wait by WinCraft's own hook and have no window of their own;
/// each has `hwnd` 0.
static WAITS: Mutex<Vec<ChatWindow>> = Mutex::new(Vec::new());
static WANTED: AtomicBool = AtomicBool::new(false);

/// Fleet's window opens (true) or closes (false). A refresh the host
/// takes after the close does nothing, so a closed window leaves no chats
/// to read behind.
pub fn set_wanted(on: bool) {
    WANTED.store(on, Ordering::Release);
}

pub fn wanted() -> bool {
    WANTED.load(Ordering::Acquire)
}

/// `read`: the chats were known, so a window missing here is not open.
pub fn publish(open: Open, read: bool) {
    if let Ok(mut latest) = LATEST.lock() {
        *latest = Latest { open, read };
    }
}

/// Nobody reads the windows from now on.
pub fn clear() {
    publish(Open::default(), false);
}

pub fn publish_waits(waits: Vec<ChatWindow>) {
    if let Ok(mut latest) = WAITS.lock() {
        *latest = waits;
    }
}

/// The windowless waits the host wrote last.
pub fn waits() -> Vec<ChatWindow> {
    WAITS.lock().map(|waits| waits.clone()).unwrap_or_default()
}

/// The list the host wrote last; empty before the first.
pub fn latest() -> Vec<ChatWindow> {
    LATEST
        .lock()
        .map(|latest| latest.open.windows.clone())
        .unwrap_or_default()
}

/// The same with the main window; None before the windows were read.
pub fn latest_read() -> Option<Open> {
    let latest = LATEST.lock().ok()?;
    latest.read.then(|| latest.open.clone())
}

/// The window in front now, to tell whether the user looked at a chat.
pub fn foreground() -> isize {
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize }
}

/// The window that shows this chat. A chat in two windows gives the one
/// listed first.
pub fn of<'a>(windows: &'a [ChatWindow], session_id: &str) -> Option<&'a ChatWindow> {
    windows
        .iter()
        .find(|window| window.session_id == session_id)
}

/// A Claude window as the matching sees it. A renamed window is matched by
/// the title the app gave it.
pub fn shown_window(hwnd: isize) -> ShownWindow {
    let handle = hwnd as HWND;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { GetWindowRect(handle, &mut rect) };
    ShownWindow {
        hwnd,
        title: windows_list::window_text(handle),
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
        scale: f64::from(unsafe { GetDpiForWindow(handle) }) / 96.0,
    }
}

/// The session a window shows: by its title, else by its size.
pub fn session_for<'a>(
    sessions: &'a [Session],
    popouts: &[Popout],
    by_size: &[(isize, String)],
    seen: &ShownWindow,
) -> Option<&'a Session> {
    claude_sessions::find(sessions, popouts, &seen.title).or_else(|| {
        let (_, id) = by_size.iter().find(|(hwnd, _)| *hwnd == seen.hwnd)?;
        sessions.iter().find(|s| &s.id == id)
    })
}

/// How `session_for` matched this window to `session`, for the log:
/// "title", "popout title", "old title" or "size".
pub fn matched_by(session: &Session, popouts: &[Popout], seen: &ShownWindow) -> &'static str {
    let title = seen.title.trim();
    if !title.is_empty() && session.title == title {
        "title"
    } else if popouts
        .iter()
        .any(|p| p.session_id == session.id && !p.title.is_empty() && p.title.trim() == title)
    {
        "popout title"
    } else if session.previous_titles.iter().any(|old| old == title) {
        "old title"
    } else {
        "size"
    }
}

/// The chat (its `sessionId`) each of these Claude app windows shows,
/// matched as Fleet matches them, from the session files read last.
/// Starts a new read when the last one is old; never waits, only reads.
/// QuickJump uses it to keep a pinned chat even when its window closes.
pub fn chats_of(hwnds: &[isize]) -> Vec<(isize, String)> {
    if hwnds.is_empty() {
        return Vec::new();
    }
    claude_sessions::read_soon();
    let (sessions, popouts) = claude_sessions::sessions();
    if sessions.is_empty() {
        return Vec::new();
    }
    let shown: Vec<ShownWindow> = hwnds.iter().map(|&hwnd| shown_window(hwnd)).collect();
    let by_size = claude_sessions::match_by_size(&shown, &sessions, &popouts);
    shown
        .iter()
        .filter_map(|seen| {
            let session = session_for(&sessions, &popouts, &by_size, seen)?;
            Some((seen.hwnd, session.id.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_deck_wants_nothing() {
        set_wanted(true);
        assert!(wanted());
        set_wanted(false);
        assert!(!wanted(), "a refresh after the close does nothing");
    }

    #[test]
    fn the_list_written_last_is_read_back() {
        let window = ChatWindow {
            hwnd: 7,
            session_id: "local_a".into(),
            waiting_since: Some(5),
            approval: false,
        };
        publish(
            Open {
                windows: vec![window.clone()],
                main: None,
            },
            true,
        );
        let latest = latest();
        assert_eq!(of(&latest, "local_a"), Some(&window));
        assert_eq!(of(&latest, "local_b"), None);
        clear();
        assert!(super::latest().is_empty());
    }
}
