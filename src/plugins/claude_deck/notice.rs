//! "Notify when a chat needs you": a card above the taskbar the moment a
//! chat gets Asks you or Needs approval. The Claude app's own notification
//! opens its main window; a click on this card opens the chat itself, as
//! Enter on its row does. Approved in the design on 2026-12-02 (section 20).
//!
//! The rules, and why:
//! - Every chat ClaudeDeck lists counts: app, terminal and server chats.
//! - One card per question: a wait is known by its chat and since when it
//!   waits, and it never shows twice.
//! - Quiet: no card when the chat's own window is in front (the user is
//!   there), while Windows asks for quiet (`core::notice::quiet`), and for
//!   waits that began before ClaudeDeck started watching (an update restart
//!   does not show them again). Such waits count as handled.
//! - One card, for the newest wait; the others are "N more". While the
//!   mouse rests on the card nothing changes under it.
//! - The card goes when it is clicked or closed, when its chat no longer
//!   waits, or when the chat's window comes to the front.
//! - It reads only what the list or the tray timer read last: while
//!   nothing reads (the window closed and Live in the tray off), no card.

use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer, WM_TIMER};

use crate::core::canvas::{Area, Canvas};
use crate::core::notice::card::{Card, CardNotice, Part};
use crate::core::notice::listen::{Heard, Listener};
use crate::core::notice::quiet;
use crate::core::theme::Tokens;
use crate::core::traits::{Hotkey, HotkeyAction, PaletteCommand};
use crate::core::{claude_app, claude_sessions, claude_windows, host, instance, window_actions};

use super::model::{Chat, Mark};
use super::open_app::{self, OpenWay};
use super::select::waits;
use super::servers::{self, HostView};
use super::window::{self, DeckUi};
use super::{may_activate, ClaudeDeck};

pub(super) const KEY: &str = "notify_waiting";
pub(super) const LABEL: &str = "Notify when a chat needs you";
pub(super) const HELP: &str = "A card above the taskbar when a chat asks you something or waits for your approval. A click opens the chat. Needs the Claude Code hook.";
pub(super) const COMMAND: &str = "ClaudeDeck: Open the chat that needs you";
pub(super) const NONE_WAITS: &str = "ClaudeDeck: no chat needs you now.";
pub(super) const ACTION: u32 = 5;
pub(super) const COMMAND_ID: u32 = 6;

const TIMER_ID: usize = 0xC1A0_DEC4;
const POST_ID: usize = 0xC1A0_DEC4;
const EVERY_MS: u32 = 1000;
const LISTEN_CLASS: &str = "WinCraftClaudeDeckNoticeListen";
const CARD_CLASS: &str = "WinCraftClaudeDeckNotice";
/// Waits seen this soon after the watch starts count as old.
const SETTLE_MS: u64 = 10_000;

/// How a waiting chat is opened: as Enter on its row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// A Claude app or terminal chat, with its window if it has one.
    App(Option<isize>),
    /// A chat on a homelab server.
    Server {
        server: String,
        folder: Option<String>,
    },
}

/// A chat that waits for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub id: String,
    pub title: String,
    pub approval: bool,
    pub since: Option<u64>,
    /// The question, or the command to approve.
    pub text: Option<String>,
    pub way: Way,
}

impl Waiting {
    fn from_chat(chat: &Chat, way: Way) -> Self {
        let approval = chat.mark == Mark::NeedsApproval;
        // The row's line names the command to approve; the hover text has
        // the whole question.
        let text = if approval {
            chat.text.clone().or_else(|| chat.full.clone())
        } else {
            chat.full.clone().or_else(|| chat.text.clone())
        };
        Self {
            id: chat.id.clone(),
            title: chat.title.trim().to_string(),
            approval,
            since: chat.since,
            text: text.filter(|text| !text.trim().is_empty()),
            way,
        }
    }

    /// One question: the chat, since when it waits, and what for.
    pub fn key(&self) -> String {
        let since = self.since.map_or_else(
            || self.text.clone().unwrap_or_default(),
            |at| at.to_string(),
        );
        format!("{}|{}|{since}", self.id, self.approval)
    }

    /// The card's semibold line.
    pub fn headline(&self) -> String {
        let name = if self.title.is_empty() {
            "A chat"
        } else {
            &self.title
        };
        if self.approval {
            format!("{name} needs your approval")
        } else {
            format!("{name} asks you")
        }
    }

    fn in_front(&self, front: isize, home: Option<(isize, &str)>) -> bool {
        front != 0
            && (self.way == Way::App(Some(front))
                || home.is_some_and(|(hwnd, id)| hwnd == front && id == self.id))
    }
}

/// The words at the card's bottom left for this many other waiting chats.
pub fn more_text(others: usize) -> Option<String> {
    match others {
        0 => None,
        1 => Some("1 more chat needs you".to_string()),
        n => Some(format!("{n} more chats need you")),
    }
}

/// The chats that wait now: the listed chats and the servers' chats, but
/// not the ones the user hid.
pub fn collect(
    chats: &[Chat],
    views: &[(String, HostView)],
    hidden: &BTreeSet<String>,
) -> Vec<Waiting> {
    let app = chats
        .iter()
        .filter(|chat| waits(chat.mark))
        .map(|chat| Waiting::from_chat(chat, Way::App(chat.window)));
    let server = views.iter().flat_map(|(server, view)| {
        view.chats
            .iter()
            .filter(|chat| waits(chat.mark) && !hidden.contains(&chat.id))
            .map(move |chat| {
                let way = Way::Server {
                    server: server.clone(),
                    folder: chat.folder.clone(),
                };
                Waiting::from_chat(chat, way)
            })
    });
    app.chain(server).collect()
}

/// The newest wait.
pub fn newest(waiting: &[Waiting]) -> Option<&Waiting> {
    waiting.iter().max_by_key(|wait| wait.since.unwrap_or(0))
}

/// What the rules see on one look.
pub struct Look<'a> {
    /// The setting is on.
    pub on: bool,
    /// Unix ms now.
    pub now: u64,
    pub front: isize,
    /// The Claude app's main window and the chat it shows.
    pub home: Option<(isize, &'a str)>,
    /// The mouse rests on the card.
    pub hover: bool,
}

/// What the plugin does with the card after a look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    /// Show a card for this chat, with this many other chats waiting.
    Show(Waiting, usize),
    /// The card stays; the number of other waiting chats changed.
    More(usize),
    Close,
}

/// Which waits were handled and which one the card shows.
#[derive(Default)]
pub struct Rules {
    seen: HashSet<String>,
    shown: Option<Waiting>,
    others: usize,
    /// When the watch started, in Unix ms.
    started: Option<u64>,
}

impl Rules {
    /// One look at the waiting chats. `quiet` is asked only when a new
    /// wait could show.
    pub fn step(&mut self, waiting: &[Waiting], look: &Look, quiet: impl FnOnce() -> bool) -> Step {
        let started = *self.started.get_or_insert(look.now);
        if look.hover && self.shown.is_some() {
            return Step::Nothing;
        }
        let keys: HashSet<String> = waiting.iter().map(Waiting::key).collect();
        self.seen.retain(|key| keys.contains(key));
        let mut close = false;
        if let Some(shown) = &self.shown {
            let gone = !keys.contains(&shown.key());
            if !look.on || gone || shown.in_front(look.front, look.home) {
                self.shown = None;
                close = true;
            }
        }
        let fresh: Vec<&Waiting> = waiting
            .iter()
            .filter(|wait| !self.seen.contains(&wait.key()))
            .collect();
        for wait in &fresh {
            self.seen.insert(wait.key());
        }
        let settling = look.now < started + SETTLE_MS;
        let mut new: Vec<&Waiting> = fresh
            .into_iter()
            .filter(|wait| {
                look.on
                    && !settling
                    && wait.since.is_none_or(|since| since >= started)
                    && !wait.in_front(look.front, look.home)
            })
            .collect();
        if !new.is_empty() && quiet() {
            new.clear();
        }
        let others = waiting.len().saturating_sub(1);
        let newest = new.into_iter().max_by_key(|wait| wait.since.unwrap_or(0));
        if let Some(wait) = newest {
            self.shown = Some(wait.clone());
            self.others = others;
            return Step::Show(wait.clone(), others);
        }
        if close {
            return Step::Close;
        }
        if self.shown.is_some() && others != self.others {
            self.others = others;
            return Step::More(others);
        }
        Step::Nothing
    }

    /// The card is gone: clicked, closed, or opened by the command.
    pub fn closed(&mut self) {
        self.shown = None;
    }

    pub fn shown(&self) -> Option<&Waiting> {
        self.shown.as_ref()
    }

    /// The other chat the "more" words pick: the one that has waited
    /// longest.
    pub fn first_other<'a>(&self, waiting: &'a [Waiting]) -> Option<&'a Waiting> {
        let shown = self.shown.as_ref().map(Waiting::key);
        waiting
            .iter()
            .filter(|wait| Some(wait.key()) != shown)
            .min_by_key(|wait| wait.since.unwrap_or(u64::MAX))
    }

    /// A wait opened another way (the command) does not show a card later.
    pub fn handled(&mut self, wait: &Waiting) {
        self.seen.insert(wait.key());
    }
}

/// Paints Asks you: the speech bubble with a "?".
fn asks_mark(canvas: &mut Canvas, square: Area, tokens: &Tokens) {
    let s = square.w / 14.0;
    let at = |x: f32, y: f32| (square.x + x * s, square.y + y * s);
    let r = 5.2 * s;
    let (cx, cy) = at(7.0, 6.5);
    canvas.fill(
        Area::new(cx - r, cy - r, 2.0 * r, 2.0 * r),
        r,
        tokens.warning,
    );
    canvas.convex(
        &[at(2.6, 8.8), at(4.8, 10.9), at(1.6, 12.4)],
        tokens.warning,
    );
    let curve: Vec<(f32, f32)> = [
        (5.3, 1.4),
        (5.7, 0.5),
        (6.5, 0.0),
        (7.6, 0.0),
        (8.5, 0.6),
        (8.6, 1.6),
        (7.9, 2.4),
        (7.0, 3.0),
        (7.0, 3.9),
    ]
    .iter()
    .map(|(x, y)| at(*x, 3.6 + y))
    .collect();
    canvas.polyline(&curve, 1.4 * s, tokens.elevated_bg);
    let (dx, dy) = at(7.0, 9.1);
    canvas.fill(
        Area::new(dx - 0.8 * s, dy - 0.8 * s, 1.6 * s, 1.6 * s),
        0.8 * s,
        tokens.elevated_bg,
    );
}

/// Paints Needs approval: the triangle with a "!".
fn approval_mark(canvas: &mut Canvas, square: Area, tokens: &Tokens) {
    let s = square.w / 14.0;
    let at = |x: f32, y: f32| (square.x + x * s, square.y + y * s);
    canvas.convex(
        &[at(7.0, 1.2), at(13.0, 12.3), at(1.0, 12.3)],
        tokens.warning,
    );
    let (x, y) = at(6.2, 4.6);
    canvas.fill(
        Area::new(x, y, 1.6 * s, 4.0 * s),
        0.6 * s,
        tokens.elevated_bg,
    );
    let (x, y) = at(6.2, 9.5);
    canvas.fill(
        Area::new(x, y, 1.6 * s, 1.6 * s),
        0.6 * s,
        tokens.elevated_bg,
    );
}

/// The card for a wait, with this many others waiting.
pub fn card(wait: &Waiting, others: usize) -> Card {
    Card {
        app: "ClaudeDeck",
        mark: Some(if wait.approval {
            approval_mark
        } else {
            asks_mark
        }),
        title: wait.headline(),
        detail: wait.text.clone(),
        button: "Open",
        link: more_text(others),
    }
}

/// The palette command; it is also a hotkey with no keys.
pub(super) fn command() -> PaletteCommand {
    PaletteCommand {
        id: COMMAND_ID,
        label: COMMAND,
        hint: "The newest chat that asks you or waits for your approval",
        words: "notice waiting question approval asks",
        confirm: "",
        list: false,
        toggle: None,
    }
}

pub(super) fn hotkey() -> HotkeyAction {
    HotkeyAction {
        id: ACTION,
        name: "open_waiting",
        label: COMMAND,
        default: Hotkey::NONE,
    }
}

/// The palette command: opens the newest waiting chat, which then shows
/// no card, or says that none waits.
pub fn run_command(
    rules: &mut Rules,
    waiting: &[Waiting],
    open: impl FnOnce(&Waiting),
    say: impl FnOnce(&str),
) {
    match newest(waiting) {
        Some(wait) => {
            rules.handled(wait);
            open(wait);
        }
        None => say(NONE_WAITS),
    }
}

/// The plugin's side of the card, on the host thread.
#[derive(Default)]
pub(super) struct NoticeSide {
    rules: Rules,
    card: Option<CardNotice>,
    listener: Option<Listener>,
    timer: bool,
    hover: bool,
}

/// The waiting chats as read last; None when the list is busy now.
fn gather(state: &Mutex<DeckUi>) -> Option<Vec<Waiting>> {
    // Never waits: the UI thread may hold the lock for a whole frame.
    let state = state.try_lock().ok()?;
    let chats = window::listed(&state);
    let views = state.servers.views();
    Some(collect(&chats, &views, &state.saved.hidden))
}

/// Opens a waiting chat as Enter on its row does. A test copy only says
/// so (Principle 1).
fn open(wait: &Waiting) {
    if instance::is_test() {
        log::info!(
            "read-only test instance: opening \"{}\" skipped",
            wait.title
        );
        return;
    }
    match &wait.way {
        Way::App(window) => match open_app::open_way(*window, &wait.id) {
            OpenWay::Window(hwnd) => {
                if may_activate(hwnd, &claude_windows::latest(), false) {
                    window_actions::activate(hwnd as HWND);
                }
            }
            _ => open_app::open_without_window(&wait.id, &wait.title),
        },
        Way::Server { server, folder } => servers::open_terminal(server, folder.as_deref()),
    }
}

impl ClaudeDeck {
    fn notify_on(&self) -> bool {
        self.shared
            .lock()
            .is_ok_and(|shared| shared.settings.notify)
    }

    /// The setting changed or the plugin started: the timer runs while
    /// the setting is on.
    pub(super) fn notice_settings_changed(&mut self) {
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
    }

    pub(super) fn notice_stop(&mut self) {
        if self.notice.timer {
            unsafe { KillTimer(self.home_hwnd() as HWND, TIMER_ID) };
            self.notice.timer = false;
        }
        self.close_card();
        self.notice.listener = None;
    }

    fn close_card(&mut self) {
        self.notice.card = None;
        self.notice.hover = false;
        self.notice.rules.closed();
    }

    pub(super) fn on_notice_message(&mut self, msg: u32, wparam: usize) {
        if msg == WM_TIMER && wparam == TIMER_ID {
            self.notice_look();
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
        let Some(waiting) = gather(&self.home.state) else {
            return;
        };
        let front = claude_windows::foreground();
        let home = claude_app::home_chat();
        let look = Look {
            on: self.notify_on(),
            now: claude_sessions::now_ms(),
            front,
            home: home.as_ref().map(|(hwnd, id)| (*hwnd, id.as_str())),
            hover: self.notice.hover,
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
            match Listener::new(&instance::name(LISTEN_CLASS), POST_ID) {
                Ok(listener) => self.notice.listener = Some(listener),
                Err(reason) => log::warn!("the ClaudeDeck card cannot hear the mouse: {reason}"),
            }
        }
        let Some(target) = self.notice.listener.as_ref().map(Listener::hwnd) else {
            return;
        };
        self.notice.card =
            CardNotice::show(card(wait, others), &instance::name(CARD_CLASS), target);
        log::info!("ClaudeDeck: card for \"{}\" ({others} more)", wait.title);
    }

    fn on_heard(&mut self, what: Heard) {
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
        }
    }

    /// Opens ClaudeDeck with this chat picked.
    fn open_with_pick(&mut self, id: Option<String>) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.pick_wanted = id;
            shared.keep_open = true;
        }
        self.open();
    }

    /// The palette command and its hotkey: opens the newest chat that
    /// waits, and closes the card.
    pub(super) fn open_waiting(&mut self) {
        let waiting = match self.home.state.lock() {
            Ok(state) => collect(
                &window::listed(&state),
                &state.servers.views(),
                &state.saved.hidden,
            ),
            Err(_) => Vec::new(),
        };
        self.close_card();
        run_command(&mut self.notice.rules, &waiting, open, |text| {
            host::notify("ClaudeDeck", text);
        });
    }
}

#[cfg(test)]
mod tests;
