//! The answer card's host-thread side: takes the questions and approvals
//! the hook holds (`core::claude_hold`), shows the newest on the answer
//! card, hears its mouse and keys, and hands the answer to the hook. While
//! a held question is on the card, the plain card waits.

use std::path::Path;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use crate::core::agents::{self, engine};
use crate::core::app::{app, Name};
use crate::core::claude_hold::{self, Reply, Request};
use crate::core::notice::listen::{Heard, Listener};
use crate::core::{clock, host, instance, other_app, processes};

use super::super::answer::card::{Hit, View};
use super::super::answer::form::{from_char, from_vk, Done, Key, VK_ESCAPE};
use super::super::answer::held::{held, End, Held, Press};
use super::super::answer::window::AnswerWindow;
use super::super::answer::IN_APP_BUTTON;
use super::super::Fleet;
use super::side::{open, waiting_now, LISTEN_CLASS, POST_ID};

pub(crate) static ANSWER_CLASS: Name = Name::new(|app| app.class("FleetAnswer"));
/// How long a chat answered from the card gets no plain card, while its
/// mark clears.
const HUSH_MS: u64 = 15_000;
/// One notch of the mouse wheel, and how far it scrolls the card.
const WHEEL_DELTA: f32 = 120.0;
const WHEEL_PX: f32 = 48.0;

/// The chat's name and its key, when an agent lists it; a terminal chat is
/// named by its folder.
fn chat_of(request: &Request) -> (String, Option<String>) {
    let known = engine()
        .chat_of(&request.session)
        .and_then(|chat| engine().find(|id| chat.key() == id, clock::now_ms()).pop());
    if let Some(known) = known {
        return (known.record.title, Some(known.record.id.to_string()));
    }
    let folder = Path::new(&request.cwd)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    (folder, None)
}

/// Says that the other app's hook was too old to hand on answers given on
/// the card, and what to do.
fn tell_lost(answers: usize) {
    let other = other_app::others().next();
    if let Some(other) = other.filter(|_| answers > 0) {
        log::warn!(
            "Fleet: {}'s hook is too old for {answers} answers",
            other.name
        );
        host::notify(app().list_name, &lost_words(answers, other.name));
    }
}

/// "may": the oldest version that hands them on does not say so.
pub(super) fn lost_words(answers: usize, other: &str) -> String {
    let answers = match answers {
        1 => "the answer".to_string(),
        many => format!("the {many} answers"),
    };
    format!(
        "The chat may ask again for {answers} you gave on the card. {other} passes them on, and it is an older version. Update {other}."
    )
}

impl Fleet {
    /// The card and the Waits for you tab use one board.
    pub(in crate::plugins::fleet) fn share_answers(&mut self) {
        if let Ok(state) = self.home.state.lock() {
            self.notice.answers = state.answers.clone();
        }
    }

    /// Tells the hook whether WinCraft holds questions now. Holding off
    /// lets every held one go to the app at once.
    pub(in crate::plugins::fleet) fn answer_policy(&mut self, on: bool) {
        let answer = self
            .shared
            .lock()
            .is_ok_and(|shared| shared.settings.answer);
        let hold = if on && answer { self.hold_s() } else { 0 };
        claude_hold::desk().set_hold(hold);
        if hold == 0 {
            self.pass_all();
        }
    }

    /// Every held question goes to the app now: the plugin stops, or
    /// "Answer from the card" was switched off.
    pub(in crate::plugins::fleet) fn pass_all(&mut self) {
        let now = clock::now_ms();
        if let Ok(mut board) = self.notice.answers.lock() {
            let open: Vec<String> = board.open().map(|held| held.id.clone()).collect();
            for id in open {
                board.finish(&id, Done::Reply(Reply::PASS), now);
            }
        }
        self.watch_front(false);
        self.close_answer();
    }

    /// The hook held new requests: they go on the board.
    pub(in crate::plugins::fleet) fn take_held(&mut self) {
        let ids = claude_hold::desk().take_new();
        if ids.is_empty() {
            return;
        }
        let now = clock::now_ms();
        let hold_s = claude_hold::desk().hold();
        if let Ok(mut board) = self.notice.answers.lock() {
            for dir in board.dirs() {
                claude_hold::sweep(dir, now);
            }
            for id in ids {
                let dir = board.dir_of(&id);
                let Some(request) = claude_hold::read_request(&dir, &id) else {
                    continue;
                };
                let hold_s = agents::hold_for(request.agent(), hold_s);
                match held(&request, chat_of(&request), now, hold_s, IN_APP_BUTTON) {
                    Some(held) => {
                        log::info!("Fleet: holds \"{}\" ({id})", held.headline());
                        board.add(held);
                    }
                    // Nothing WinCraft can show: the app asks at once.
                    None => {
                        claude_hold::answer(&dir, &id, &Reply::PASS);
                    }
                }
            }
        }
        self.answer_look();
    }

    /// One look at the held questions: ends the ones that ran out or were
    /// answered in the app, and shows the newest. Returns whether the
    /// answer card is up, so the plain card waits.
    pub(in crate::plugins::fleet) fn answer_look(&mut self) -> bool {
        self.front_check();
        let now = clock::now_ms();
        let Ok(mut board) = self.notice.answers.lock() else {
            return false;
        };
        board.tick(now, processes::alive, |session, since| {
            claude_hold::desk().answered_since(session, since)
        });
        let holding = board.open().next().is_some();
        for held in &mut board.held {
            tell_lost(std::mem::take(&mut held.lost));
        }
        for held in &board.held {
            let Some((end, at)) = held.end else {
                continue;
            };
            // A hold that ran out goes to the app, and the plain card may
            // say so.
            if end == End::TimedOut {
                continue;
            }
            for id in std::iter::once(&held.session).chain(held.chat.as_ref()) {
                if !self.notice.hushed.iter().any(|(hushed, _)| hushed == id) {
                    self.notice.hushed.push((id.clone(), at + HUSH_MS));
                }
            }
        }
        let shown = self.notice.answer_id.clone();
        let keep = shown
            .as_deref()
            .and_then(|id| board.get(id))
            .filter(|held| held.end.is_none_or(|(end, _)| end.words("").is_some()));
        let next = match keep {
            Some(held) => Some(held.clone()),
            None => board.newest().cloned(),
        };
        drop(board);
        self.watch_front(holding);
        let Some(held) = next else {
            self.close_answer();
            return false;
        };
        if self.notice.answer_id.as_deref() != Some(held.id.as_str()) {
            self.close_answer();
            self.show_answer(&held);
        } else {
            self.redraw_answer(&held);
        }
        self.notice.answer.is_some()
    }

    /// The chats that get no plain card now.
    pub(in crate::plugins::fleet) fn hushed(&mut self, now: u64) -> Vec<String> {
        self.notice.hushed.retain(|(_, until)| *until > now);
        self.notice
            .hushed
            .iter()
            .map(|(id, _)| id.clone())
            .collect()
    }

    fn view<'a>(&mut self, held: &'a Held, keys: &'a str) -> View<'a> {
        // Another question, or the next step of one, starts at the top.
        let step = (held.id.clone(), held.step());
        if self.notice.answer_step.as_ref() != Some(&step) {
            self.notice.answer_step = Some(step);
            self.notice.answer_scroll = 0.0;
        }
        View {
            held,
            now: clock::now_ms(),
            keyboard: self.notice.keyboard,
            hover: self.notice.answer_hover,
            scroll: self.notice.answer_scroll,
            follow: std::mem::take(&mut self.notice.answer_follow),
            keys,
        }
    }

    /// Keeps the scroll the card used, so the next picture starts there.
    fn keep_scroll(&mut self) {
        if let Some(card) = self.notice.answer.as_ref() {
            self.notice.answer_scroll = card.parts().scroll;
        }
    }

    fn show_answer(&mut self, held: &Held) {
        // The plain card makes room.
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
        let keys = self.notice.keys.clone();
        let view = self.view(held, &keys);
        let look = self.card_look();
        self.notice.answer =
            AnswerWindow::show(&view, look, &instance::name(&ANSWER_CLASS), target);
        self.keep_scroll();
        if self.notice.answer.is_some() {
            self.notice.answer_id = Some(held.id.clone());
            log::info!("Fleet: answer card for \"{}\"", held.headline());
        }
    }

    fn redraw_answer(&mut self, held: &Held) {
        let keys = self.notice.keys.clone();
        let view = self.view(held, &keys);
        if let Some(card) = self.notice.answer.as_mut() {
            card.redraw(&view);
        }
        self.keep_scroll();
    }

    fn redraw_shown(&mut self) {
        let held = self.shown_held();
        if let Some(held) = held {
            self.redraw_answer(&held);
        }
    }

    fn shown_held(&self) -> Option<Held> {
        let id = self.notice.answer_id.as_deref()?;
        self.notice.answers.lock().ok()?.get(id).cloned()
    }

    pub(in crate::plugins::fleet) fn close_answer(&mut self) {
        if self.notice.keyboard {
            self.give_keyboard_back();
        }
        self.notice.answer = None;
        self.notice.answer_id = None;
        self.notice.answer_hover = None;
    }

    /// Whether the answer card is the one the mouse and keys are for.
    pub(in crate::plugins::fleet) fn answer_up(&self) -> bool {
        self.notice.answer.is_some()
    }

    /// What the answer card heard.
    pub(in crate::plugins::fleet) fn on_answer_heard(&mut self, what: Heard) {
        match what {
            Heard::Hover(false) => {
                self.notice.answer_hover = None;
                self.redraw_shown();
            }
            Heard::Hover(true) => {}
            Heard::Move(x, y) => {
                let hit = self
                    .notice
                    .answer
                    .as_ref()
                    .map(|card| card.parts().hit(x, y));
                if hit != self.notice.answer_hover {
                    self.notice.answer_hover = hit;
                    self.redraw_shown();
                }
            }
            Heard::Click(x, y) => {
                let Some(hit) = self
                    .notice
                    .answer
                    .as_ref()
                    .map(|card| card.parts().hit(x, y))
                else {
                    return;
                };
                match hit {
                    // The × lets the question go to the app now, so the
                    // chat does not wait for a card that is gone.
                    Hit::Close => self.answer_done(Done::Reply(Reply::PASS), false),
                    Hit::Press(press) => self.press(press),
                    Hit::Body => {}
                }
            }
            Heard::Key(vk, _) if vk == VK_ESCAPE => {
                self.give_keyboard_back();
                self.redraw_shown();
            }
            Heard::Key(vk, with) => {
                if let Some(key) = from_vk(vk, with) {
                    self.notice.answer_follow = true;
                    self.key(key);
                }
            }
            Heard::Wheel(delta) => {
                let most = self
                    .notice
                    .answer
                    .as_ref()
                    .map_or(0.0, |card| card.parts().max_scroll);
                if most > 0.0 {
                    let step = delta as f32 / WHEEL_DELTA * WHEEL_PX;
                    self.notice.answer_scroll = (self.notice.answer_scroll - step).clamp(0.0, most);
                    self.redraw_shown();
                }
            }
            Heard::Char(c) => {
                if let Some(key) = from_char(c) {
                    self.notice.answer_follow = true;
                    self.key(key);
                }
            }
            Heard::Focus(on) => {
                if !on && self.notice.keyboard {
                    self.notice.keyboard = false;
                    self.notice.keyboard_before = 0;
                    self.redraw_shown();
                }
            }
        }
    }

    fn with_shown(&mut self, act: impl FnOnce(&mut Held) -> Done) -> Option<Done> {
        let id = self.notice.answer_id.clone()?;
        let mut board = self.notice.answers.lock().ok()?;
        let held = board.get_mut(&id).filter(|held| held.end.is_none())?;
        Some(act(held))
    }

    fn press(&mut self, press: Press) {
        let Some(done) = self.with_shown(|held| held.press(press)) else {
            return;
        };
        if press == Press::Other && !self.notice.keyboard {
            // Typing needs the keyboard.
            self.take_keyboard();
        }
        self.answer_done(done, true);
    }

    fn key(&mut self, key: Key) {
        if let Some(done) = self.with_shown(|held| held.key(key)) {
            self.answer_done(done, true);
        }
    }

    /// After a press or key: sends the answer when there is one. "Answer
    /// in the app" also opens the chat when `open_chat`.
    fn answer_done(&mut self, done: Done, open_chat: bool) {
        let Some(id) = self.notice.answer_id.clone() else {
            return;
        };
        if done == Done::Nothing {
            self.redraw_shown();
            return;
        }
        let end = self
            .notice
            .answers
            .lock()
            .ok()
            .and_then(|mut board| board.finish(&id, done, clock::now_ms()));
        if end == Some(End::InApp) {
            self.passed_to_app(&id);
            if open_chat {
                // The chat comes to the front: the window that had the
                // keyboard before the card must not take it back.
                self.notice.keyboard_before = 0;
                self.open_held_chat(&id);
            }
        }
        self.answer_look();
    }

    /// The user closed this question's card, or chose the app: the plain
    /// card does not bring the same question back.
    fn passed_to_app(&mut self, id: &str) {
        let held = self
            .notice
            .answers
            .lock()
            .ok()
            .and_then(|board| board.get(id).cloned());
        let Some(held) = held else {
            return;
        };
        let until = clock::now_ms() + HUSH_MS;
        for chat in std::iter::once(&held.session).chain(held.chat.as_ref()) {
            self.notice.rules.passed(chat, until);
        }
    }

    /// Opens the held question's chat, as the card's Open does.
    fn open_held_chat(&mut self, id: &str) {
        let Some(held) = self
            .notice
            .answers
            .lock()
            .ok()
            .and_then(|b| b.get(id).cloned())
        else {
            return;
        };
        let waiting = match self.home.state.lock() {
            Ok(state) => waiting_now(&state),
            Err(_) => Vec::new(),
        };
        if let Some(wait) = waiting.iter().find(|wait| held.shows(&wait.id)) {
            self.notice.rules.handled(wait);
            open(wait);
        }
    }

    /// The hotkey and palette command "Fleet: Answer on the card". With no
    /// question on the card it goes on to whatever else waits.
    pub(in crate::plugins::fleet) fn answer_on_card(&mut self) {
        self.answer_look();
        if self.notice.answer.is_none() {
            self.take_plain();
            return;
        }
        self.take_keyboard();
        self.redraw_shown();
    }

    fn take_keyboard(&mut self) {
        let Some(hwnd) = self.notice.answer.as_ref().map(AnswerWindow::hwnd) else {
            return;
        };
        let before = unsafe { GetForegroundWindow() } as isize;
        if before != hwnd as isize {
            self.notice.keyboard_before = before;
        }
        host::bring_to_front(hwnd);
        self.notice.keyboard = true;
    }

    /// Esc, or the answer was sent: the window that had the keyboard gets
    /// it back. A test copy never brings another window forward.
    fn give_keyboard_back(&mut self) {
        self.notice.keyboard = false;
        let before = std::mem::take(&mut self.notice.keyboard_before);
        let has = self
            .notice
            .answer
            .as_ref()
            .is_some_and(AnswerWindow::has_keyboard);
        if before != 0 && has && !instance::is_test() {
            host::bring_to_front(before as HWND);
        }
    }
}
