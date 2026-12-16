//! The questions and approvals WinCraft holds now, shared by the card (on
//! the host thread) and the Waits for you tab (on the UI thread): what
//! the user picked so far, when each goes to the app, and how it ended.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::approval::Approval;
use super::form::{questions, Done, Focus, Form, Key};
use crate::core::claude_hold::{self, Release, Reply, Request, Sent};

/// How long the card says how a held question ended, in ms.
pub const ENDED_SHOW_MS: u64 = 3000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Question(Form),
    Approval(Approval),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The answer went to the chat.
    Sent,
    /// "Answer in the app".
    InApp,
    /// The hook stopped waiting: the user answered in the app.
    AnsweredInApp,
    /// The answer came after the hook stopped waiting.
    TooLate,
    /// The hold time ran out; the app asks now.
    TimedOut,
}

impl End {
    /// What the card says before it closes; None closes it at once.
    pub fn words(self) -> Option<&'static str> {
        match self {
            End::AnsweredInApp => Some("Answered in the app"),
            End::TooLate => Some("Too late: the question went to the app"),
            End::Sent | End::InApp | End::TimedOut => None,
        }
    }
}

/// A part of the card or the tab's panel that can be pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Option(usize),
    Other,
    Back,
    Next,
    InApp,
    Allow,
    Deny,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: String,
    /// Claude Code's session id.
    pub session: String,
    /// ClaudeDeck's id of the chat, when it lists it.
    pub chat: Option<String>,
    pub title: String,
    pub asked: Asked,
    /// When WinCraft took it and when it goes to the app, in Unix ms.
    pub started: u64,
    pub ends: u64,
    /// The hook's process.
    pub pid: u32,
    /// How it ended and when.
    pub end: Option<(End, u64)>,
}

impl Held {
    /// None for a question card with no question WinCraft can show.
    pub fn new(
        request: &Request,
        (title, chat): (String, Option<String>),
        now: u64,
        hold_s: u64,
        in_app: bool,
    ) -> Option<Self> {
        let asked = if request.approval {
            Asked::Approval(Approval::new(
                &request.tool_name,
                &request.tool_input,
                in_app,
            ))
        } else {
            let questions = questions(&request.tool_input);
            if questions.is_empty() {
                return None;
            }
            Asked::Question(Form::new(questions, in_app))
        };
        Some(Self {
            id: request.id.clone(),
            session: request.session.clone(),
            chat,
            title,
            asked,
            started: now,
            ends: now + hold_s * 1000,
            pid: request.pid,
            end: None,
        })
    }

    pub fn approval(&self) -> bool {
        matches!(self.asked, Asked::Approval(_))
    }

    /// The card's semibold line, naming the chat.
    pub fn headline(&self) -> String {
        let name = if self.title.trim().is_empty() {
            "A chat"
        } else {
            self.title.trim()
        };
        if self.approval() {
            format!("{name} needs your approval")
        } else {
            format!("{name} asks you")
        }
    }

    /// Whether this is the chat ClaudeDeck lists with this id.
    pub fn shows(&self, chat_id: &str) -> bool {
        self.chat.as_deref() == Some(chat_id) || self.session == chat_id
    }

    /// Which question of several shows now; 0 for an approval.
    pub fn step(&self) -> usize {
        match &self.asked {
            Asked::Question(form) => form.step,
            Asked::Approval(_) => 0,
        }
    }

    pub fn focus(&self) -> Focus {
        match &self.asked {
            Asked::Question(form) => form.focus,
            Asked::Approval(approval) => approval.focus,
        }
    }

    pub fn press(&mut self, press: Press) -> Done {
        match (&mut self.asked, press) {
            (_, Press::InApp) => Done::Reply(Reply::Pass),
            (Asked::Question(form), Press::Option(at)) => form.click_option(at),
            (Asked::Question(form), Press::Other) => {
                form.click_other();
                Done::Nothing
            }
            (Asked::Question(form), Press::Back) => {
                form.back();
                Done::Nothing
            }
            (Asked::Question(form), Press::Next) => form.next(),
            (Asked::Approval(approval), Press::Allow) => approval.click_allow(),
            (Asked::Approval(approval), Press::Deny) => approval.click_deny(),
            _ => Done::Nothing,
        }
    }

    pub fn key(&mut self, key: Key) -> Done {
        match &mut self.asked {
            Asked::Question(form) => form.key(key),
            Asked::Approval(approval) => approval.key(key),
        }
    }
}

/// "Goes to the app in 1:40".
pub fn countdown(ends: u64, now: u64) -> String {
    let left = ends.saturating_sub(now).div_ceil(1000);
    format!("Goes to the app in {}:{:02}", left / 60, left % 60)
}

/// Every held question and approval.
#[derive(Debug, Default)]
pub struct Board {
    pub held: Vec<Held>,
    /// The hold folder; None is the real one.
    dir: Option<PathBuf>,
}

pub type Handle = Arc<Mutex<Board>>;

impl Board {
    /// A board on another folder, for tests.
    #[cfg(test)]
    pub fn with_dir(dir: PathBuf) -> Self {
        Self {
            held: Vec::new(),
            dir: Some(dir),
        }
    }

    pub fn dir(&self) -> PathBuf {
        self.dir
            .clone()
            .unwrap_or_else(|| claude_hold::dir_in(&crate::core::claude_hook::state_dir()))
    }

    pub fn add(&mut self, held: Held) {
        self.held.retain(|old| old.id != held.id);
        self.held.push(held);
    }

    /// The ones still waiting for the user.
    pub fn open(&self) -> impl Iterator<Item = &Held> {
        self.held.iter().filter(|held| held.end.is_none())
    }

    /// The newest one still waiting.
    pub fn newest(&self) -> Option<&Held> {
        self.open().max_by_key(|held| held.started)
    }

    /// The open ones the window in front lets go to the app.
    pub fn released(&self, release: &Release) -> Vec<String> {
        self.open()
            .filter(|held| match release {
                Release::Nothing => false,
                Release::All => true,
                Release::Chat(chat) => held.shows(chat),
            })
            .map(|held| held.id.clone())
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<&Held> {
        self.held.iter().find(|held| held.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Held> {
        self.held.iter_mut().find(|held| held.id == id)
    }

    /// Hands what a press or key did to the hook. Returns how it ended,
    /// or None when nothing was sent (or the file could not be written).
    pub fn finish(&mut self, id: &str, done: Done, now: u64) -> Option<End> {
        let Done::Reply(reply) = done else {
            return None;
        };
        let dir = self.dir();
        let held = self.get_mut(id).filter(|held| held.end.is_none())?;
        let sent = claude_hold::answer(&dir, id, &reply);
        let end = match (sent, &reply) {
            (Sent::Failed, _) => {
                log::warn!("ClaudeDeck: the answer to {id} could not be written");
                return None;
            }
            (_, Reply::Pass) => End::InApp,
            (Sent::Taken | Sent::Already, _) => End::Sent,
            (Sent::TooLate, _) => End::TooLate,
        };
        log::info!("ClaudeDeck: {id} ended: {end:?}");
        held.end = Some((end, now));
        Some(end)
    }

    /// One look each second: a hold that ran out goes to the app; one the
    /// hook stopped waiting for, or whose chat was answered, was answered
    /// in the app. Ended ones go after the card said so.
    pub fn tick(
        &mut self,
        now: u64,
        alive: impl Fn(u32) -> bool,
        answered: impl Fn(&str, u64) -> bool,
    ) {
        let dir = self.dir();
        for held in self.held.iter_mut().filter(|held| held.end.is_none()) {
            let end = if now >= held.ends {
                End::TimedOut
            } else if !claude_hold::waiting(&dir, &held.id)
                || !alive(held.pid)
                || answered(&held.session, held.started)
            {
                End::AnsweredInApp
            } else {
                continue;
            };
            log::info!("ClaudeDeck: {} ended: {end:?}", held.id);
            held.end = Some((end, now));
        }
        self.held
            .retain(|held| held.end.is_none_or(|(_, at)| at + ENDED_SHOW_MS > now));
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub mod tests_support {
    //! Held questions and approvals for the card's and the tab's tests.

    use super::*;
    use serde_json::json;

    /// A question with three options, Blue, Red and Green; `count`
    /// questions like it, each with its own text.
    pub fn question_held(multi: bool, count: usize) -> Held {
        let questions: Vec<serde_json::Value> = (0..count)
            .map(|at| {
                json!({
                    "question": format!("Which colour {}?", at + 1),
                    "multiSelect": multi,
                    "options": [
                        {"label": "Blue", "description": "Calm"},
                        {"label": "Red", "description": "Loud"},
                        {"label": "Green"}
                    ]
                })
            })
            .collect();
        let request = Request {
            id: "toolu_q".into(),
            session: "cli-q".into(),
            tool_name: "AskUserQuestion".into(),
            tool_input: json!({ "questions": questions }),
            ..Request::default()
        };
        Held::new(
            &request,
            ("Fix the build".into(), Some("a2".into())),
            1000,
            120,
            true,
        )
        .expect("a question")
    }

    pub fn approval_held(command: &str) -> Held {
        let request = Request {
            id: "perm_1".into(),
            session: "cli-p".into(),
            approval: true,
            tool_name: "Bash".into(),
            tool_input: json!({ "command": command }),
            ..Request::default()
        };
        Held::new(
            &request,
            ("Fix the build".into(), Some("a2".into())),
            1000,
            120,
            true,
        )
        .expect("an approval")
    }
}
