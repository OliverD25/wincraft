//! Windows that want attention: the ones whose taskbar button Windows shows
//! in orange, because the app flashed it (a chat message, a finished
//! download). The host hears of them through the shell hook messages, so no
//! code runs inside Explorer. A window stays marked until it is activated,
//! as the taskbar's orange does, not merely until it stops flashing.
//! The marks are kept across a restart of WinCraft (`saved`), but a window
//! that flashed while WinCraft was off cannot be known.
//!
//! A second kind of mark comes from outside: a Claude Code hook says "the
//! session with this title waits for you" (`wincraft.exe --waiting`). Such a
//! mark stays through activation, until the hook says the session was
//! answered, the window closes, or the user marks all as seen.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::core::claude_sessions::now_ms;
use crate::core::claude_waits::Ask;

mod lines;
mod quiet;
pub mod saved;

pub use lines::{marked_line, palette_subtitle, UNDONE_LINE};

use windows_sys::Win32::UI::WindowsAndMessaging::{
    FlashWindowEx, FLASHWINFO, FLASHW_STOP, HSHELL_HIGHBIT, HSHELL_REDRAW, HSHELL_WINDOWACTIVATED,
    HSHELL_WINDOWDESTROYED,
};

/// A window flashes its taskbar button.
const HSHELL_FLASH: u32 = HSHELL_REDRAW | HSHELL_HIGHBIT;
/// A window was activated while a full-screen app was in front, or on
/// Windows 10 and 11 for most activations.
const HSHELL_RUDEAPPACTIVATED: u32 = HSHELL_WINDOWACTIVATED | HSHELL_HIGHBIT;

/// This many different windows flashing within `BURST_TIME` is a burst:
/// an app that starts or gets its windows moved (Chrome after a sign-in
/// restore flashed all 24 of its windows twice), not news for the user.
const BURST_WINDOWS: usize = 4;
const BURST_TIME: Duration = Duration::from_secs(3);

#[derive(Debug, Default)]
pub struct Attention {
    windows: HashSet<isize>,
    /// Windows a burst made flash without a mark; see `quiet`.
    quiet: HashSet<isize>,
    /// Windows due for a second stop after "Mark all as seen".
    stop_again: HashSet<isize>,
    /// The flashes of the last `BURST_TIME`: when, which window, and
    /// whether that flash set its mark.
    recent: Vec<(Instant, isize, bool)>,
    /// Flashes until then still belong to the burst and mark nothing.
    burst_until: Option<Instant>,
    /// Windows a hook said wait for an answer, with the session title and
    /// when the mark was set (Unix ms): the deck knows a wait by this time,
    /// so it is read from the clock once and never worked out again.
    waiting: HashMap<isize, (String, u64)>,
    /// The waiting marks the last `clear_all` took, so its undo can bring
    /// them back as waiting marks.
    cleared_waiting: HashMap<isize, (String, u64)>,
    /// Waiting windows whose hook said a permission prompt blocks them.
    /// Counts only while the window also waits.
    approvals: HashSet<isize>,
    /// Chats WinCraft's own hook said wait (`session:<id>`), by Claude Code
    /// session id, with the time and the kind. Kept by chat, so a window
    /// that shows the chat later, or ClaudeDeck's row of a chat with no
    /// window of its own, still shows the wait.
    sessions: HashMap<String, (u64, Ask)>,
}

impl Attention {
    /// Takes one shell hook message: `code` is its wParam, `hwnd` its
    /// lParam, and `foreground` the window in front, which a flash does not
    /// mark since the user is already in it. Returns whether the marks
    /// changed, or whether there are quiet windows at all.
    pub fn shell_message(&mut self, code: usize, hwnd: isize, foreground: isize) -> bool {
        self.shell_message_at(code, hwnd, foreground, Instant::now())
    }

    /// `shell_message` at a given time.
    pub fn shell_message_at(
        &mut self,
        code: usize,
        hwnd: isize,
        foreground: isize,
        now: Instant,
    ) -> bool {
        let had_quiet = self.has_quiet();
        let changed = match (code & 0xFFFF) as u32 {
            HSHELL_FLASH => {
                self.stop_again.remove(&hwnd);
                hwnd != 0 && hwnd != foreground && self.flash(hwnd, now)
            }
            HSHELL_WINDOWACTIVATED | HSHELL_RUDEAPPACTIVATED => {
                self.quiet.remove(&hwnd);
                self.windows.remove(&hwnd)
            }
            HSHELL_WINDOWDESTROYED => {
                self.quiet.remove(&hwnd);
                self.stop_again.remove(&hwnd);
                let flashed = self.windows.remove(&hwnd);
                self.waiting.remove(&hwnd).is_some() || flashed
            }
            _ => false,
        };
        changed || had_quiet != self.has_quiet()
    }

    /// One flash. In a burst, the marks the burst set are taken back and
    /// later flashes of the burst set none; those windows are quiet then.
    /// Returns whether the marks changed.
    fn flash(&mut self, hwnd: isize, now: Instant) -> bool {
        self.recent
            .retain(|(at, _, _)| now.saturating_duration_since(*at) <= BURST_TIME);
        let before = self.windows.len();
        let set = self.windows.insert(hwnd);
        match self
            .recent
            .iter_mut()
            .find(|(_, window, _)| *window == hwnd)
        {
            // A repeat flash can set the mark the burst took back.
            Some((_, _, was_set)) => *was_set |= set,
            None => self.recent.push((now, hwnd, set)),
        }
        let in_burst = self.burst_until.is_some_and(|until| now <= until);
        if !in_burst && self.recent.len() < BURST_WINDOWS {
            self.quiet.remove(&hwnd);
            return set;
        }
        if !in_burst {
            log::info!(
                "attention: {} windows flashed within {} s, so none of them is marked",
                self.recent.len(),
                BURST_TIME.as_secs()
            );
        }
        self.burst_until = Some(now + BURST_TIME);
        for (_, window, was_set) in &mut self.recent {
            if std::mem::take(was_set) && self.windows.remove(window) {
                self.quiet.insert(*window);
            }
        }
        self.windows.len() != before
    }

    /// Marks a window as if it had flashed, for a test scene.
    pub fn mark(&mut self, hwnd: isize) {
        self.windows.insert(hwnd);
    }

    /// Marks these windows as waiting for an answer in the session `title`.
    /// Returns how many were not marked as waiting before. A window that
    /// already waited keeps the time of its first mark.
    pub fn wait(&mut self, windows: &[isize], title: &str) -> usize {
        let now = now_ms();
        windows
            .iter()
            .filter(|hwnd| {
                let since = self.waiting.get(*hwnd).map_or(now, |(_, since)| *since);
                self.waiting
                    .insert(**hwnd, (title.to_string(), since))
                    .is_none()
            })
            .count()
    }

    /// The same as `wait`, saying what the session waits for. The last
    /// hook's word wins: a question after a permission prompt is a question.
    pub fn wait_as(&mut self, windows: &[isize], title: &str, ask: Ask) -> usize {
        let added = self.wait(windows, title);
        for hwnd in windows {
            match ask {
                Ask::Approval => self.approvals.insert(*hwnd),
                Ask::Question => self.approvals.remove(hwnd),
            };
        }
        let waiting = &self.waiting;
        self.approvals.retain(|hwnd| waiting.contains_key(hwnd));
        added
    }

    /// Whether this window waits for a permission prompt.
    pub fn waits_for_approval(&self, hwnd: isize) -> bool {
        self.waiting.contains_key(&hwnd) && self.approvals.contains(&hwnd)
    }

    /// Since when (Unix ms) a hook has said this window waits for an answer.
    pub fn waiting_since(&self, hwnd: isize) -> Option<u64> {
        self.waiting.get(&hwnd).map(|(_, since)| *since)
    }

    /// The session `title` was answered: every window waiting for it, and
    /// the given windows (the ones that show that title now), lose both
    /// kinds of mark. Returns those windows, in a fixed order, so their
    /// taskbar buttons can stop flashing.
    pub fn answered(&mut self, title: &str, windows: &[isize]) -> Vec<isize> {
        let mut cleared: Vec<isize> = self
            .waiting
            .iter()
            .filter(|(hwnd, (waits_for, _))| waits_for.as_str() == title || windows.contains(hwnd))
            .map(|(hwnd, _)| *hwnd)
            .collect();
        for hwnd in &cleared {
            self.waiting.remove(hwnd);
            self.windows.remove(hwnd);
        }
        for hwnd in windows {
            if self.windows.remove(hwnd) {
                cleared.push(*hwnd);
            }
        }
        cleared.sort_unstable();
        cleared.dedup();
        self.quiet.retain(|hwnd| !cleared.contains(hwnd));
        cleared
    }

    /// The chat with this Claude Code session id waits. A chat that
    /// already waited keeps the time of its first mark; the kind is the
    /// last one said.
    pub fn session_wait(&mut self, session: &str, ask: Ask) {
        let since = self
            .sessions
            .get(session)
            .map_or_else(now_ms, |(since, _)| *since);
        self.sessions.insert(session.to_string(), (since, ask));
    }

    /// The chat was answered. Returns whether it waited.
    pub fn session_answered(&mut self, session: &str) -> bool {
        self.sessions.remove(session).is_some()
    }

    /// The session ids of the chats that wait.
    pub fn sessions(&self) -> impl Iterator<Item = &str> {
        self.sessions.keys().map(String::as_str)
    }

    /// Since when (Unix ms) the chat waits, and for what.
    pub fn session_waiting(&self, session: &str) -> Option<(u64, Ask)> {
        self.sessions.get(session).copied()
    }

    pub fn wants(&self, hwnd: isize) -> bool {
        self.windows.contains(&hwnd) || self.waiting.contains_key(&hwnd)
    }

    pub fn count(&self) -> usize {
        self.windows.len()
            + self
                .waiting
                .keys()
                .filter(|hwnd| !self.windows.contains(hwnd))
                .count()
    }

    /// Forgets every mark of both kinds. Returns the windows that were
    /// marked, in a fixed order, so the user can take the marks back.
    pub fn clear_all(&mut self) -> Vec<isize> {
        let mut windows: Vec<isize> = self.windows.drain().collect();
        windows.extend(self.waiting.keys().copied());
        windows.sort_unstable();
        windows.dedup();
        self.cleared_waiting = std::mem::take(&mut self.waiting);
        self.sessions.clear();
        windows
    }

    /// Marks exactly these windows again, as after `clear_all`: a window
    /// that waited for an answer waits again. Others stay as they are.
    pub fn restore(&mut self, windows: &[isize]) {
        for hwnd in windows {
            match self.cleared_waiting.get(hwnd) {
                Some(mark) => {
                    self.waiting.insert(*hwnd, mark.clone());
                }
                None => {
                    self.windows.insert(*hwnd);
                    self.quiet.remove(hwnd);
                }
            }
        }
    }
}

/// Tells Windows these windows stopped flashing, so their taskbar buttons
/// lose the orange. A test copy of WinCraft never does it: it must not
/// change the user's real windows (Principle 1). Returns how many windows
/// it was called for.
pub fn stop_flashing(windows: &[isize], test_copy: bool) -> usize {
    stop_flashing_with(windows, test_copy, |hwnd| {
        let info = FLASHWINFO {
            cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
            hwnd: hwnd as _,
            dwFlags: FLASHW_STOP,
            uCount: 0,
            dwTimeout: 0,
        };
        unsafe { FlashWindowEx(&info) };
    })
}

fn stop_flashing_with(windows: &[isize], test_copy: bool, mut stop: impl FnMut(isize)) -> usize {
    if test_copy {
        return 0;
    }
    for hwnd in windows {
        stop(*hwnd);
    }
    windows.len()
}

#[cfg(test)]
mod burst_tests;
#[cfg(test)]
mod session_tests;

#[cfg(test)]
mod tests {
    use super::*;

    const FLASH: usize = 0x8006;
    const ACTIVATED: usize = 4;
    const RUDE_ACTIVATED: usize = 0x8004;
    const DESTROYED: usize = 2;

    #[test]
    fn a_burst_of_flashes_marks_no_window() {
        let mut attention = Attention::default();
        let start = Instant::now();
        // A window marked before the burst keeps its mark.
        attention.shell_message_at(FLASH, 1, 99, start);
        let later = start + Duration::from_secs(10);
        let after = |ms: u64| later + Duration::from_millis(ms);
        for (i, hwnd) in [10, 11, 12].into_iter().enumerate() {
            attention.shell_message_at(FLASH, hwnd, 99, after(i as u64 * 100));
        }
        assert!(attention.wants(10), "three flashes are no burst yet");
        assert!(attention.shell_message_at(FLASH, 13, 99, after(300)));
        for hwnd in [10, 11, 12, 13] {
            assert!(!attention.wants(hwnd), "window {hwnd} is part of the burst");
        }
        // A flash while the burst goes on marks nothing either, even of a
        // window that flashed before it, and the first mark stays.
        attention.shell_message_at(FLASH, 1, 99, after(2_000));
        attention.shell_message_at(FLASH, 14, 99, after(4_000));
        assert!(!attention.wants(14));
        assert!(attention.wants(1));
    }

    #[test]
    fn a_flash_long_after_a_burst_marks_again() {
        let mut attention = Attention::default();
        let start = Instant::now();
        for hwnd in 10..15 {
            attention.shell_message_at(FLASH, hwnd, 99, start);
        }
        let later = start + Duration::from_secs(20);
        assert!(attention.shell_message_at(FLASH, 10, 99, later));
        assert!(attention.wants(10));
    }

    #[test]
    fn a_flash_marks_the_window_until_it_is_activated() {
        let mut attention = Attention::default();
        assert!(attention.shell_message(FLASH, 10, 99));
        assert!(attention.wants(10));
        // Flashing again changes nothing.
        assert!(!attention.shell_message(FLASH, 10, 99));
        // Another window coming to the front leaves the mark.
        assert!(!attention.shell_message(RUDE_ACTIVATED, 11, 0));
        assert!(attention.wants(10));
        assert!(attention.shell_message(RUDE_ACTIVATED, 10, 0));
        assert!(!attention.wants(10));

        attention.shell_message(FLASH, 10, 99);
        assert!(attention.shell_message(ACTIVATED, 10, 0));
        assert!(!attention.wants(10));
    }

    #[test]
    fn a_closed_window_is_dropped_and_others_are_untouched() {
        let mut attention = Attention::default();
        attention.shell_message(FLASH, 10, 0);
        attention.shell_message(FLASH, 20, 0);
        assert!(attention.shell_message(DESTROYED, 10, 0));
        assert!(!attention.wants(10));
        assert!(attention.wants(20));
        assert!(!attention.wants(30));
    }

    #[test]
    fn the_window_in_front_and_other_messages_mark_nothing() {
        let mut attention = Attention::default();
        assert!(!attention.shell_message(FLASH, 10, 10));
        assert!(!attention.shell_message(FLASH, 0, 10));
        // A plain redraw, without the high bit, is not a flash.
        assert!(!attention.shell_message(6, 10, 0));
        assert!(!attention.shell_message(1, 10, 0));
        assert!(!attention.wants(10));
        attention.mark(10);
        assert!(attention.wants(10));
    }

    #[test]
    fn clear_all_returns_the_marked_windows_and_empties_the_set() {
        let mut attention = Attention::default();
        assert!(attention.clear_all().is_empty());
        attention.mark(30);
        attention.mark(10);
        attention.mark(20);
        assert_eq!(attention.count(), 3);
        assert_eq!(attention.clear_all(), [10, 20, 30]);
        assert_eq!(attention.count(), 0);
        assert!(!attention.wants(10));
        assert!(attention.clear_all().is_empty());
    }

    #[test]
    fn restore_marks_only_the_given_windows() {
        let mut attention = Attention::default();
        attention.mark(5);
        attention.restore(&[10, 20]);
        assert!(attention.wants(5) && attention.wants(10) && attention.wants(20));
        assert!(!attention.wants(30));
        let mut other = Attention::default();
        other.restore(&[]);
        assert_eq!(other.count(), 0);
    }

    #[test]
    fn a_waiting_mark_keeps_the_time_it_was_first_set() {
        let mut attention = Attention::default();
        assert_eq!(attention.waiting_since(10), None);
        attention.wait(&[10], "Chat");
        let first = attention.waiting_since(10).expect("marked");
        attention.wait(&[10], "Chat");
        assert_eq!(attention.waiting_since(10), Some(first));
        // A flash alone is not a waiting mark.
        attention.mark(20);
        assert_eq!(attention.waiting_since(20), None);
        attention.answered("Chat", &[]);
        assert_eq!(attention.waiting_since(10), None);
    }

    #[test]
    fn a_permission_prompt_is_kept_apart_until_a_question_or_an_answer() {
        let mut attention = Attention::default();
        attention.wait_as(&[10], "Chat", Ask::Approval);
        attention.wait(&[20], "Other");
        assert!(attention.waits_for_approval(10));
        assert!(!attention.waits_for_approval(20));
        // A question in the same chat is a question again.
        attention.wait_as(&[10], "Chat", Ask::Question);
        assert!(!attention.waits_for_approval(10));
        attention.wait_as(&[10], "Chat", Ask::Approval);
        attention.answered("Chat", &[]);
        assert!(!attention.waits_for_approval(10));
        // A window that only flashed never waits for approval.
        attention.mark(30);
        assert!(!attention.waits_for_approval(30));
    }

    #[test]
    fn a_waiting_mark_survives_activation_until_answered() {
        let mut attention = Attention::default();
        assert_eq!(attention.wait(&[10, 20], "Fix the build"), 2);
        assert_eq!(attention.wait(&[10], "Fix the build"), 0);
        assert!(!attention.shell_message(ACTIVATED, 10, 0));
        assert!(!attention.shell_message(RUDE_ACTIVATED, 10, 0));
        assert!(attention.wants(10) && attention.wants(20));
        assert_eq!(attention.count(), 2);
        // The answer clears every window waiting for that title, nothing else.
        attention.wait(&[30], "Other chat");
        assert_eq!(attention.answered("Fix the build", &[]), [10, 20]);
        assert!(!attention.wants(10) && !attention.wants(20));
        assert!(attention.wants(30));
        assert!(attention.answered("Fix the build", &[]).is_empty());
    }

    #[test]
    fn an_answer_also_clears_the_flash_mark_of_the_windows_it_names() {
        let mut attention = Attention::default();
        // WinCraft's own flash comes back as a shell flash on the same window.
        attention.wait(&[10], "Chat");
        attention.shell_message(FLASH, 10, 0);
        attention.shell_message(FLASH, 40, 0);
        assert_eq!(attention.count(), 2);
        // A window that took the title since the mark is cleared too.
        attention.shell_message(FLASH, 50, 0);
        assert_eq!(attention.answered("Chat", &[50]), [10, 50]);
        assert!(!attention.wants(10) && !attention.wants(50));
        assert!(attention.wants(40));
    }

    #[test]
    fn a_closed_waiting_window_drops_its_mark() {
        let mut attention = Attention::default();
        attention.wait(&[10, 20], "Chat");
        assert!(attention.shell_message(DESTROYED, 10, 0));
        assert!(!attention.wants(10));
        assert!(attention.wants(20));
        assert!(!attention.shell_message(DESTROYED, 10, 0));
    }

    #[test]
    fn mark_all_as_seen_clears_waiting_marks_and_undo_brings_back_each_kind() {
        let mut attention = Attention::default();
        attention.wait(&[10], "Chat");
        attention.mark(20);
        attention.mark(10);
        assert_eq!(attention.clear_all(), [10, 20]);
        assert_eq!(attention.count(), 0);
        attention.restore(&[10, 20]);
        assert!(attention.wants(10) && attention.wants(20));
        // 10 waits again: activation leaves it, and only the answer clears it.
        attention.shell_message(ACTIVATED, 10, 0);
        attention.shell_message(ACTIVATED, 20, 0);
        assert!(attention.wants(10));
        assert!(!attention.wants(20));
        assert_eq!(attention.answered("Chat", &[]), [10]);
    }

    #[test]
    fn a_test_copy_never_stops_a_real_window_flashing() {
        let mut called = Vec::new();
        assert_eq!(stop_flashing_with(&[1, 2], true, |h| called.push(h)), 0);
        assert!(called.is_empty());
        assert_eq!(stop_flashing_with(&[1, 2], false, |h| called.push(h)), 2);
        assert_eq!(called, [1, 2]);
    }
}
