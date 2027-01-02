//! Custom WindowDeck: the host gives every window of the Claude desktop app
//! its Claude card (status and age) before the strip is sent, the same way
//! it fills in `attention`. The session files are read by
//! `core::claude_sessions` on a thread of its own; this only looks at what
//! was read last, so opening WindowDeck never waits for the disk.
//!
//! Fleet asks for the same matching of windows to chats, and gets it
//! written to `core::claude_windows` for its window on the UI thread.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

use deck_engine::chats::ChatId;
use deck_engine::terminal::is_terminal;

use super::*;
use crate::core::agents::{self, engine};
use crate::core::claude_sessions::{self, Popout, Session, ShownWindow};
use crate::core::claude_waits::Ask;
use crate::core::claude_windows::{self, session_for, shown_window, ChatWindow};
use crate::core::ui_bridge::ArrangeWindow;
use crate::core::{claude_app, claude_waits, server_jobs, terminal_window, windows_list};

/// Fleet reads the background jobs only of chats active this recently,
/// so a long list of old chats never has its transcripts read.
const JOBS_WITHIN_MS: u64 = 24 * 60 * 60 * 1000;

/// Fills `claude` on each window of a Claude group. Other groups are left
/// alone, and nothing is read when no Claude group is open.
pub(super) fn fill_claude_cards(groups: &mut [ArrangeGroup]) {
    let mut windows: Vec<&mut ArrangeWindow> = groups
        .iter_mut()
        .filter(|group| claude_waits::is_claude_app(&group.key))
        .flat_map(|group| group.windows.iter_mut())
        .collect();
    if windows.is_empty() {
        return;
    }
    claude_sessions::read_soon();
    let (sessions, popouts) = claude_sessions::sessions();
    let shown: Vec<ShownWindow> = windows
        .iter()
        .map(|window| shown_window(window.hwnd))
        .collect();
    let by_size = claude_sessions::match_by_size(&shown, &sessions, &popouts);
    let now = claude_sessions::now_ms();
    let sessions_shown: Vec<Option<&Session>> = shown
        .iter()
        .map(|seen| session_for(&sessions, &popouts, &by_size, seen))
        .collect();
    // Two windows can show the same chat.
    let ids: BTreeSet<&str> = sessions_shown
        .iter()
        .flatten()
        .map(|session| session.id.as_str())
        .collect();
    let ids: Vec<ChatId> = ids.into_iter().map(ChatId::from).collect();
    let chats = engine().find(|key| ids.iter().any(|id| id.key() == key), now);
    ATTENTION.with(|attention| {
        let attention = attention.borrow();
        for (window, session) in windows.iter_mut().zip(&sessions_shown) {
            let waiting = attention.waiting_since(window.hwnd).or_else(|| {
                let cli = &session.as_ref()?.cli_session_id;
                attention.session_waiting(cli).map(|(since, _)| since)
            });
            let id = session.map(|session| session.id.as_str());
            let chat = id.and_then(|id| chats.iter().find(|chat| chat.record.id == id));
            let card = claude_sessions::card_after(chat, waiting);
            window.claude = Some(server_jobs::with_job(card, id));
        }
    });
    engine().watch_windows(&ids);
}

/// Fleet's window is open: starts a read of the session files (at most
/// every few seconds), names the chats whose jobs it shows, and writes
/// which chats have a window and which of those wait. Only reads windows.
pub(super) fn publish_chat_windows() {
    if !claude_windows::wanted() {
        return;
    }
    engine().read_soon();
    let (sessions, popouts) = claude_sessions::sessions();
    let shown = claude_windows_now();
    // A window whose chat is not known yet must not count as no window.
    let some_read = || {
        let changes = engine().changes();
        changes.is_none_or(|changes| changes.iter().any(|count| *count > 0))
    };
    let read = shown.is_empty() || !sessions.is_empty() || some_read();
    let by_size = claude_sessions::match_by_size(&shown, &sessions, &popouts);
    let (windows, waits) = ATTENTION.with(|attention| {
        let attention = attention.borrow();
        let mut windows: Vec<ChatWindow> = shown
            .iter()
            .filter_map(|seen| {
                let session = session_for(&sessions, &popouts, &by_size, seen)?;
                let by_chat = attention.session_waiting(&session.cli_session_id);
                let (waiting_since, approval) = match attention.waiting_since(seen.hwnd) {
                    Some(since) => (Some(since), attention.waits_for_approval(seen.hwnd)),
                    None => (
                        by_chat.map(|(since, _)| since),
                        by_chat.is_some_and(|(_, ask)| ask == Ask::Approval),
                    ),
                };
                Some(ChatWindow {
                    hwnd: seen.hwnd,
                    session_id: session.id.clone(),
                    waiting_since,
                    approval,
                })
            })
            .collect();
        let mut waits = windowless_waits(&sessions, &windows, |cli| attention.session_waiting(cli));
        for chat in terminal_chats(|session| attention.session_waiting(session)) {
            if chat.hwnd != 0 {
                windows.push(chat);
            } else if chat.waiting_since.is_some() {
                waits.push(chat);
            }
        }
        let known: BTreeSet<String> = windows
            .iter()
            .chain(&waits)
            .map(|chat| chat.session_id.clone())
            .collect();
        waits.extend(
            other_waits(&attention)
                .into_iter()
                .filter(|wait| !known.contains(&wait.session_id)),
        );
        (windows, waits)
    });
    engine().watch_shown(
        |chat| claude_windows::of(&windows, chat).is_some() || claude_windows::is_row(chat.key()),
        claude_sessions::now_ms(),
        JOBS_WITHIN_MS,
    );
    let main = shown
        .iter()
        .find(|seen| claude_app::is_main_title(&seen.title))
        .map(|seen| seen.hwnd);
    claude_windows::publish(claude_windows::Open { windows, main }, read);
    claude_windows::publish_waits(waits);
    // The window may have closed while this ran: its close cleared the
    // lists first, so clear what was just written.
    if !claude_windows::wanted() {
        engine().watch(&[]);
        claude_windows::clear();
        claude_windows::publish_waits(Vec::new());
    }
}

/// The sessions in a terminal, each with the window of its terminal (0 when
/// it is not known) and its wait. Tabs of one window give it more than once.
fn terminal_chats(waiting: impl Fn(&str) -> Option<(u64, Ask)>) -> Vec<ChatWindow> {
    engine()
        .terminals()
        .into_iter()
        .map(|(chat, running)| {
            let wait = waiting(&running.session);
            ChatWindow {
                hwnd: terminal_window::window_of(&running.console),
                session_id: chat.to_string(),
                waiting_since: wait.map(|(since, _)| since),
                approval: wait.is_some_and(|(_, ask)| ask == Ask::Approval),
            }
        })
        .collect()
}

/// The waiting chats of the agents with no app that WinCraft can match
/// windows of. Such a chat may run where no terminal is known.
fn other_waits(attention: &crate::core::attention::Attention) -> Vec<ChatWindow> {
    attention
        .sessions()
        .filter_map(|session| {
            let chat = engine().chat_of(session)?;
            if agents::in_an_app(&chat) || is_terminal(&chat) {
                return None;
            }
            let (since, ask) = attention.session_waiting(session)?;
            Some(ChatWindow {
                hwnd: 0,
                session_id: chat.to_string(),
                waiting_since: Some(since),
                approval: ask == Ask::Approval,
            })
        })
        .collect()
}

thread_local! {
    /// Each visible window's process, and whether that is the Claude app.
    /// Windows gives a number again only after its window or process is gone,
    /// never both at once.
    static OWNERS: RefCell<HashMap<isize, (u32, bool)>> = RefCell::default();
}

/// The visible windows of the Claude app, as the matching sees them. Runs
/// every few seconds, so every other app's window is only asked whether it
/// shows and whose it is.
fn claude_windows_now() -> Vec<ShownWindow> {
    let windows = windows_list::top_windows();
    let visible = windows
        .into_iter()
        .filter(|hwnd| unsafe { IsWindowVisible(*hwnd) } != 0);
    let known = OWNERS.take();
    let mut owners = HashMap::new();
    let mut found = Vec::new();
    for hwnd in visible {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        let claude = match known.get(&(hwnd as isize)) {
            Some((owner, claude)) if *owner == pid => *claude,
            _ => claude_waits::is_claude_app(&windows_list::exe_path(pid)),
        };
        owners.insert(hwnd as isize, (pid, claude));
        if claude && windows_list::is_app_window(&windows_list::read(hwnd, &|_| true)) {
            found.push(shown_window(hwnd as isize));
        }
    }
    OWNERS.set(owners);
    found
}

/// The chats that wait by WinCraft's own hook but have no window of their
/// own, for Fleet's rows. `hwnd` is 0: there is no window to show.
fn windowless_waits(
    sessions: &[Session],
    windows: &[ChatWindow],
    waiting: impl Fn(&str) -> Option<(u64, Ask)>,
) -> Vec<ChatWindow> {
    sessions
        .iter()
        .filter(|s| !s.cli_session_id.is_empty() && claude_windows::of(windows, &s.id).is_none())
        .filter_map(|s| {
            let (since, ask) = waiting(&s.cli_session_id)?;
            Some(ChatWindow {
                hwnd: 0,
                session_id: s.id.clone(),
                waiting_since: Some(since),
                approval: ask == Ask::Approval,
            })
        })
        .collect()
}

/// The windows that show the chat with this Claude Code session id now,
/// matched the way Fleet matches them, from what was read last.
pub(super) fn windows_of_session(cli_session_id: &str) -> Vec<isize> {
    windows_of_session_how(cli_session_id)
        .into_iter()
        .map(|matched| matched.hwnd)
        .collect()
}

/// A window `windows_of_session` gave the chat, with its title and how it
/// was matched, for the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Matched {
    pub hwnd: isize,
    pub title: String,
    pub by: &'static str,
}

/// The window of the terminal this session runs in, while it is on screen.
pub(super) fn terminal_of_session(session: &str) -> Option<Matched> {
    let terminals = engine().terminals();
    let (_, running) = terminals.iter().find(|(_, r)| r.session == session)?;
    let hwnd = terminal_window::window_of(&running.console);
    (hwnd != 0).then(|| Matched {
        hwnd,
        title: windows_list::window_text(hwnd as HWND),
        by: "terminal",
    })
}

/// `windows_of_session`, with how each window was matched.
pub(super) fn windows_of_session_how(cli_session_id: &str) -> Vec<Matched> {
    claude_sessions::read_soon();
    let (sessions, popouts) = claude_sessions::sessions();
    showing_how(&sessions, &popouts, &claude_windows_now(), cli_session_id)
}

#[cfg(test)]
fn showing(
    sessions: &[Session],
    popouts: &[Popout],
    shown: &[ShownWindow],
    cli_session_id: &str,
) -> Vec<isize> {
    showing_how(sessions, popouts, shown, cli_session_id)
        .into_iter()
        .map(|matched| matched.hwnd)
        .collect()
}

fn showing_how(
    sessions: &[Session],
    popouts: &[Popout],
    shown: &[ShownWindow],
    cli_session_id: &str,
) -> Vec<Matched> {
    let Some(wanted) = sessions
        .iter()
        .find(|s| !cli_session_id.is_empty() && s.cli_session_id == cli_session_id)
    else {
        return Vec::new();
    };
    let by_size = claude_sessions::match_by_size(shown, sessions, popouts);
    shown
        .iter()
        .filter(|seen| {
            session_for(sessions, popouts, &by_size, seen).is_some_and(|s| s.id == wanted.id)
        })
        .map(|seen| Matched {
            hwnd: seen.hwnd,
            title: seen.title.trim().to_string(),
            by: claude_windows::matched_by(wanted, popouts, seen),
        })
        .collect()
}

#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod tests;
