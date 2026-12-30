//! The card's host-thread side: the timer that looks at the waiting
//! chats, the card on screen, its clicks, and the palette command.

use std::sync::Mutex;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, KillTimer, SetTimer, WM_TIMER,
};

use crate::core::agents::engine;
use crate::core::app::{app, Name};
use crate::core::notice::card::{CardNotice, Part};
use crate::core::notice::listen::{Heard, Listener};
use crate::core::notice::quiet;
use crate::core::{
    claude_app, claude_hold, claude_sessions, claude_windows, host, instance, window_actions,
};

use super::super::answer::card::Hit;
use super::super::answer::held::Handle;
use super::super::answer::window::AnswerWindow;
use super::super::inbox;
use super::super::model::Chat;
use super::super::open_app::{self, OpenWay};
use super::super::select::waits;
use super::super::servers;
use super::super::window::{self, DeckUi};
use super::super::{may_activate, Fleet};
use super::{card, collect, run_command, unanswered, Look, Rules, Step, Waiting, Way, NONE_WAITS};

const TIMER_ID: usize = 0xC1A0_DEC4;
pub(super) const POST_ID: usize = 0xC1A0_DEC4;
const EVERY_MS: u32 = 1000;
pub(crate) static LISTEN_CLASS: Name = Name::new(|app| app.class("FleetNoticeListen"));
pub(crate) static CARD_CLASS: Name = Name::new(|app| app.class("FleetNotice"));

/// The plugin's side of the card, on the host thread.
#[derive(Default)]
pub(in crate::plugins::fleet) struct NoticeSide {
    pub(super) rules: Rules,
    pub(super) card: Option<CardNotice>,
    pub(super) listener: Option<Listener>,
    timer: bool,
    pub(super) hover: bool,
    /// The held questions and approvals, shared with the Inbox.
    pub(in crate::plugins::fleet) answers: Handle,
    /// The answer card, and the held question it shows.
    pub(super) answer: Option<AnswerWindow>,
    pub(super) answer_id: Option<String>,
    pub(super) answer_hover: Option<Hit>,
    /// How far the card's middle part is scrolled (logical pixels), for
    /// which question and step; a key asks it to follow the keys.
    pub(super) answer_scroll: f32,
    pub(super) answer_step: Option<(String, usize)>,
    pub(super) answer_follow: bool,
    /// The answer card has the keyboard, and the window that had it.
    pub(super) keyboard: bool,
    pub(super) keyboard_before: isize,
    /// The keys of "Answer on the card", as both cards name them.
    pub(in crate::plugins::fleet) keys: String,
    /// Chats answered from the card: no plain card for them until this
    /// time, while their mark clears.
    pub(super) hushed: Vec<(String, u64)>,
}

/// The waiting chats as read last; None when the list is busy now.
fn gather(state: &Mutex<DeckUi>) -> Option<Vec<Waiting>> {
    // Never waits: the UI thread may hold the lock for a whole frame.
    let state = state.try_lock().ok()?;
    Some(waiting_now(&state))
}

/// The chats that wait. Runs each second, also while Fleet is
/// hidden, so it copies only the chats that wait, not every chat and
/// every server's replies.
pub(super) fn waiting_now(state: &DeckUi) -> Vec<Waiting> {
    let wait = |chat: &Chat| waits(chat.mark);
    let waiting = collect(
        &window::listed_where(state, wait),
        &state.servers.views_with(wait),
        &state.saved.hidden,
    );
    if waiting.is_empty() {
        return waiting;
    }
    unanswered(waiting, &answered_chats())
}

/// The chats the hook said were answered, by session id and by their key in
/// the list, and when.
fn answered_chats() -> Vec<(String, u64)> {
    let mut chats = claude_hold::desk().answered();
    let keys: Vec<(String, u64)> = chats
        .iter()
        .filter_map(|(session, at)| Some((engine().chat_of(session)?.to_string(), *at)))
        .collect();
    chats.extend(keys);
    chats
}

/// Opens a waiting chat as Enter on its row does. A test copy only says
/// so (Principle 1).
pub(super) fn open(wait: &Waiting) {
    if instance::is_test() {
        log::info!(
            "read-only test instance: opening \"{}\" skipped",
            wait.title
        );
        return;
    }
    match &wait.way {
        Way::App(window) => open_here(*window, &wait.id, &wait.title),
        Way::Server { server, folder } => servers::open_terminal(server, folder.as_deref()),
    }
}

/// Opens a chat of this PC from the host thread, as Enter on its row does.
/// A test copy only says so.
pub(in crate::plugins::fleet) fn open_here(window: Option<isize>, id: &str, title: &str) {
    if instance::is_test() {
        log::info!("read-only test instance: opening \"{title}\" skipped");
        return;
    }
    match open_app::open_way(window, id) {
        OpenWay::Window(hwnd) => {
            if may_activate(hwnd, &claude_windows::latest(), false) {
                window_actions::activate(hwnd as HWND);
            }
        }
        way => {
            // This thread got the hotkey or the click, so Windows lets
            // it bring the window forward at once; the tab comes after.
            let known = window.filter(|_| way == OpenWay::Terminal);
            if let Some(hwnd) = known {
                if may_activate(hwnd, &claude_windows::latest(), false) {
                    window_actions::activate(hwnd as HWND);
                }
            }
            open_app::open_without_window(id, title);
        }
    }
}

impl Fleet {
    fn notify_on(&self) -> bool {
        self.shared
            .lock()
            .is_ok_and(|shared| shared.settings.notify)
    }

    /// The setting changed or the plugin started: the timer runs while
    /// the setting is on.
    pub(in crate::plugins::fleet) fn notice_settings_changed(&mut self) {
        let on = self.notify_on() && self.home_hwnd() != 0;
        if on != self.notice.timer {
            self.notice.timer = on;
            let hwnd = self.home_hwnd() as HWND;
            unsafe {
                if on {
                    SetTimer(hwnd, TIMER_ID, EVERY_MS, None);
                } else {
                    KillTimer(hwnd, TIMER_ID);
                }
            }
        }
        if !on {
            self.close_card();
        }
        self.answer_policy(on);
    }

    pub(in crate::plugins::fleet) fn notice_stop(&mut self) {
        if self.notice.timer {
            unsafe { KillTimer(self.home_hwnd() as HWND, TIMER_ID) };
            self.notice.timer = false;
        }
        self.answer_policy(false);
        self.close_card();
        self.notice.listener = None;
    }

    fn close_card(&mut self) {
        self.notice.card = None;
        self.notice.hover = false;
        self.notice.rules.closed();
    }

    pub(in crate::plugins::fleet) fn on_notice_message(&mut self, msg: u32, wparam: usize) {
        if msg == WM_TIMER && wparam == TIMER_ID {
            self.notice_look();
        }
        if msg == host::PLUGIN_POST && wparam == claude_hold::POST_ID {
            self.take_held();
        }
        if msg == host::PLUGIN_POST && wparam == super::held_front::FRONT_POST_ID {
            self.answer_look();
        }
        if msg == host::PLUGIN_POST && wparam == POST_ID {
            let heard = self
                .notice
                .listener
                .as_ref()
                .map(Listener::take)
                .unwrap_or_default();
            for what in heard {
                self.on_heard(what);
            }
        }
    }

    fn notice_look(&mut self) {
        // A held question on the answer card comes first; the plain card
        // waits until it is gone.
        if self.answer_look() {
            return;
        }
        let Some(waiting) = gather(&self.home.state) else {
            return;
        };
        let hushed = self.hushed(claude_sessions::now_ms());
        let front = claude_windows::foreground();
        let home = claude_app::home_chat();
        let look = Look {
            on: self.notify_on(),
            now: claude_sessions::now_ms(),
            front,
            home: home.as_ref().map(|(hwnd, id)| (*hwnd, id.as_str())),
            hover: self.notice.hover,
            hushed: &hushed,
        };
        match self.notice.rules.step(&waiting, &look, quiet::now) {
            Step::Nothing => {}
            Step::Show(wait, others) => self.show_card(&wait, others),
            Step::More(others) => {
                let wait = self.notice.rules.shown().cloned();
                if let Some(wait) = wait {
                    self.show_card(&wait, others);
                }
            }
            Step::Close => {
                self.notice.card = None;
                self.notice.hover = false;
            }
        }
    }

    fn show_card(&mut self, wait: &Waiting, others: usize) {
        self.notice.card = None;
        self.notice.hover = false;
        if self.notice.listener.is_none() {
            match Listener::new(&instance::name(&LISTEN_CLASS), POST_ID) {
                Ok(listener) => self.notice.listener = Some(listener),
                Err(reason) => log::warn!("the Fleet card cannot hear the mouse: {reason}"),
            }
        }
        let Some(target) = self.notice.listener.as_ref().map(Listener::hwnd) else {
            return;
        };
        self.notice.card = CardNotice::show(
            card(wait, others, &self.notice.keys),
            &instance::name(&CARD_CLASS),
            target,
        );
        log::info!("Fleet: card for \"{}\" ({others} more)", wait.title);
    }

    fn on_heard(&mut self, what: Heard) {
        if self.answer_up() {
            self.on_answer_heard(what);
            return;
        }
        match what {
            Heard::Hover(on) => {
                self.notice.hover = on;
                if let Some(card) = self.notice.card.as_mut() {
                    card.set_hover(on);
                }
            }
            Heard::Click(x, y) => {
                let Some(part) = self.notice.card.as_ref().map(|card| card.hit(x, y)) else {
                    return;
                };
                let shown = self.notice.rules.shown().cloned();
                let first_other = match part {
                    Part::Link => gather(&self.home.state).and_then(|waiting| {
                        self.notice
                            .rules
                            .first_other(&waiting)
                            .map(|wait| wait.id.clone())
                    }),
                    _ => None,
                };
                self.close_card();
                match part {
                    Part::Close => {}
                    Part::Button | Part::Body => {
                        if let Some(wait) = shown {
                            open(&wait);
                        }
                    }
                    Part::Link => self.open_with_pick(first_other),
                }
            }
            // Only the answer card tells where the mouse is and the keys.
            Heard::Move(..)
            | Heard::Key(..)
            | Heard::Char(_)
            | Heard::Focus(_)
            | Heard::Wheel(_) => {}
        }
    }

    /// The hotkey of the cards while no question is held: opens the chat on
    /// the plain card, else shows what waits, else says that nothing does.
    pub(super) fn take_plain(&mut self) {
        let shown = self.notice.rules.shown().cloned();
        if let Some(wait) = shown.filter(|_| self.notice.card.is_some()) {
            self.close_card();
            open(&wait);
            return;
        }
        let waits = match self.home.state.lock() {
            Ok(state) => inbox::count(&state) > 0 || !waiting_now(&state).is_empty(),
            Err(_) => false,
        };
        if !waits {
            host::notify(app().list_name, &app().list_words(NONE_WAITS));
            return;
        }
        let before = unsafe { GetForegroundWindow() } as isize;
        if let Ok(mut shared) = self.shared.lock() {
            shared.by_hotkey = Some(before);
            shared.waits_wanted = true;
            shared.keep_open = true;
        }
        self.open();
    }

    /// Opens Fleet with this chat picked.
    fn open_with_pick(&mut self, id: Option<String>) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.pick_wanted = id;
            shared.keep_open = true;
        }
        self.open();
    }

    /// The palette command and its hotkey: opens the newest chat that
    /// waits, and closes the card.
    pub(in crate::plugins::fleet) fn open_waiting(&mut self) {
        let waiting = match self.home.state.lock() {
            Ok(state) => waiting_now(&state),
            Err(_) => Vec::new(),
        };
        self.close_card();
        run_command(&mut self.notice.rules, &waiting, open, |text| {
            host::notify(app().list_name, &app().list_words(text));
        });
    }
}
