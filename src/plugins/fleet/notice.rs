//! "Notify when a chat needs you": a card above the taskbar the moment a
//! chat gets Asks you or Needs approval. The Claude app's own notification
//! opens its main window; a click on this card opens the chat itself, as
//! Enter on its row does. Approved in the design on 2026-12-02 (section 20).
//!
//! The rules, and why:
//! - Every chat Fleet lists counts: app, terminal and server chats.
//! - One card per question: a wait is known by its chat and since when it
//!   waits, and it never shows twice.
//! - Quiet: no card when the chat's own window is in front (the user is
//!   there), while Windows asks for quiet (`core::notice::quiet`), and for
//!   waits that began before Fleet started watching (an update restart
//!   does not show them again). Such waits count as handled.
//! - One card, for the newest wait; the others are "N more". While the
//!   mouse rests on the card nothing changes under it.
//! - A question the user sent to the app from the answer card (× or Answer
//!   in the app) counts as handled: it gets no card later.
//! - A question answered after its wait began is over at once, also while
//!   the list, read every few seconds, still shows the chat as waiting.
//! - The card goes when it is clicked or closed, when its chat no longer
//!   waits, or when the chat's window comes to the front.
//! - It reads only what the list or the tray timer read last: while
//!   nothing reads (the window closed and Live in the tray off), no card.

use std::collections::{BTreeSet, HashSet};

use crate::core::app::app;
use crate::core::canvas::{Area, Canvas};
use crate::core::notice::card::Card;
use crate::core::theme::Tokens;
use crate::core::traits::{Hotkey, HotkeyAction, PaletteCommand, Risk};

use super::model::{Chat, Mark};
use super::select::waits;
use super::servers::HostView;

pub(super) const KEY: &str = "notify_waiting";
pub(super) const LABEL: &str = "Notify when a chat needs you";
pub(super) const HELP: &str = "A card above the taskbar when a chat asks you something or waits for your approval. A click opens the chat. Needs the Claude Code hook.";
pub(super) const COMMAND: &str = "Fleet: Open the chat that needs you";
pub(super) const NONE_WAITS: &str = "Fleet: no chat needs you now.";
pub(super) const ACTION: u32 = 5;
pub(super) const COMMAND_ID: u32 = 6;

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
            id: chat.id.to_string(),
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
        .map(|chat| Waiting::from_chat(chat, Way::App(chat.window.map(isize::from))));
    let server = views.iter().flat_map(|(server, view)| {
        view.chats
            .iter()
            .filter(|chat| waits(chat.mark) && !hidden.contains(chat.id.key()))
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

/// The waits nobody answered yet. `answered` has the chats and when each was
/// last answered, as the hook said it; the list the waits come from is
/// older.
pub fn unanswered(mut waiting: Vec<Waiting>, answered: &[(String, u64)]) -> Vec<Waiting> {
    waiting.retain(|wait| {
        !answered
            .iter()
            .any(|(chat, at)| *chat == wait.id && wait.since.is_some_and(|since| since < *at))
    });
    waiting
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
    /// Chats answered from the card a moment ago: no card for them yet.
    pub hushed: &'a [String],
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
    /// Chats whose question the user sent to the app from the answer card,
    /// until when their waits count as that question.
    passed: Vec<(String, u64)>,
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
        self.passed.retain(|(_, until)| *until > look.now);
        for wait in waiting {
            if self.passed.iter().any(|(id, _)| *id == wait.id) {
                self.seen.insert(wait.key());
            }
        }
        let hushed = |wait: &Waiting| look.hushed.contains(&wait.id);
        let mut close = false;
        if let Some(shown) = &self.shown {
            let gone = !keys.contains(&shown.key()) || hushed(shown);
            if !look.on || gone || shown.in_front(look.front, look.home) {
                self.shown = None;
                close = true;
            }
        }
        let fresh: Vec<&Waiting> = waiting
            .iter()
            .filter(|wait| !hushed(wait) && !self.seen.contains(&wait.key()))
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
        let others = waiting
            .iter()
            .filter(|wait| !hushed(wait))
            .count()
            .saturating_sub(1);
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

    /// The user sent this chat's question to the app from the answer card:
    /// what the chat waits for until then is that question.
    pub fn passed(&mut self, chat: &str, until: u64) {
        self.passed.push((chat.to_string(), until));
    }

    /// A wait opened another way (the command) does not show a card later.
    pub fn handled(&mut self, wait: &Waiting) {
        self.seen.insert(wait.key());
    }
}

/// Paints Asks you: the speech bubble with a "?".
pub(super) fn asks_mark(canvas: &mut Canvas, square: Area, tokens: &Tokens) {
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
pub(super) fn approval_mark(canvas: &mut Canvas, square: Area, tokens: &Tokens) {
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

/// The card for a wait, with this many others waiting. `keys` open it.
pub fn card(wait: &Waiting, others: usize, keys: &str) -> Card {
    Card {
        app: app().list_name,
        mark: Some(if wait.approval {
            approval_mark
        } else {
            asks_mark
        }),
        title: wait.headline(),
        detail: wait.text.clone(),
        button: "Open",
        link: more_text(others),
        keys: Some(keys.to_string()).filter(|keys| !keys.is_empty()),
    }
}

/// The palette command; it is also a hotkey with no keys.
pub(super) fn command() -> PaletteCommand {
    PaletteCommand {
        id: COMMAND_ID,
        name: "open-waiting-chat",
        risk: Risk::Medium,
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

mod held_front;
pub(super) mod held_side;
pub(super) mod side;
pub(super) use side::NoticeSide;

#[cfg(test)]
mod tests;
