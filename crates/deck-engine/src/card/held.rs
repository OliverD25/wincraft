//! The questions and approvals the app holds now: what the user picked so
//! far, when each goes to the agent's app, and how it ended.

use std::path::{Path, PathBuf};

use super::approval::Approval;
use super::form::{Done, Focus, Form, Key};
use crate::agent::hook::Asks;
use crate::agent::Agent;
use crate::hold::{self, Release, Reply, Request, Sent};

/// How long the card says how a held question ended, in ms.
pub const ENDED_SHOW_MS: u64 = 3000;

/// The hook's own wait starts a moment before the card's, and what it gets
/// after its end is lost. So answers already given go to it this long before
/// the hold runs out, in ms. The app looks once a second.
const BEFORE_END_MS: u64 = 2000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Question(Form),
    Approval(Approval),
}

impl Asked {
    /// What the request asks, as its agent reads it. `in_app`: the card has
    /// the button "Answer in the app". None for a question card with no
    /// question the app can show.
    pub fn of(agent: &dyn Agent, request: &Request, in_app: bool) -> Option<Asked> {
        if request.approval {
            let wants = agent.wants(&request.tool_name, &request.tool_input);
            return Some(Asked::Approval(Approval::new(
                agent.shown_tool(&request.tool_name),
                wants,
                in_app,
            )));
        }
        let questions = agent.questions(&request.tool_input);
        (!questions.is_empty()).then(|| Asked::Question(Form::new(questions, in_app)))
    }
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
    /// What the card says before it closes; None closes it at once. `place`
    /// is where the chat runs: "the app" or "the terminal".
    pub fn words(self, place: &str) -> Option<String> {
        match self {
            End::AnsweredInApp => Some(format!("Answered in {place}")),
            End::TooLate => Some(format!("Too late: the question went to {place}")),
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
    /// The short name of the agent that asks.
    pub agent: String,
    /// The agent's session id.
    pub session: String,
    /// The chat's key, when the deck lists it.
    pub chat: Option<String>,
    pub title: String,
    pub asked: Asked,
    /// When the app took it and when it goes to the app, in Unix ms.
    pub started: u64,
    pub ends: u64,
    /// The hook's process.
    pub pid: u32,
    /// How it ended and when.
    pub end: Option<(End, u64)>,
    /// What the hook was asked, for the text it prints.
    asks: Asks,
    /// The hook prints the text the app writes for it (`Request::prints`).
    prints: bool,
    /// How many answers of the card went to a hook of another app that is
    /// too old to hand them on: the chat asks those questions again.
    pub lost: usize,
}

impl Held {
    /// `chat` is its name, and its key when the deck lists it.
    pub fn new(
        request: &Request,
        asked: Asked,
        (title, chat): (String, Option<String>),
        now: u64,
        hold_s: u64,
    ) -> Self {
        Self {
            id: request.id.clone(),
            agent: request.agent().to_string(),
            session: request.session.clone(),
            chat,
            title,
            asked,
            started: now,
            ends: now + hold_s * 1000,
            pid: request.pid,
            end: None,
            asks: request.asks(),
            prints: request.prints,
            lost: 0,
        }
    }

    pub fn approval(&self) -> bool {
        matches!(self.asked, Asked::Approval(_))
    }

    /// The card's semibold line, naming the chat.
    pub fn headline(&self) -> String {
        let (name, ending) = self.headline_parts();
        format!("{name}{ending}")
    }

    /// The chat's name, and what it wants: a card with little room cuts the
    /// name and never the ending.
    pub fn headline_parts(&self) -> (&str, &'static str) {
        let name = match self.title.trim() {
            "" => "A chat",
            name => name,
        };
        let ending = match self.approval() {
            true => " needs your approval",
            false => " asks you",
        };
        (name, ending)
    }

    /// Whether this is the chat the deck lists with this key.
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

    /// What the hook gets when the agent's app asks instead of the card,
    /// whichever way that came: the answers given so far are kept.
    fn pass(&self) -> Reply {
        match &self.asked {
            Asked::Question(form) => Reply::Pass {
                given: form.given(),
            },
            Asked::Approval(_) => Reply::PASS,
        }
    }

    /// How far the card came, for the log: "; 2 of 4 answered, question 3
    /// showed, 2 went along". `sent` is what reached the hook. Never the
    /// text of a question or an answer. Empty for an approval.
    fn tally(&self, sent: Option<&Reply>) -> String {
        let Asked::Question(form) = &self.asked else {
            return String::new();
        };
        let answered = form
            .questions
            .iter()
            .zip(&form.picks)
            .filter(|(question, pick)| pick.answer(question).is_some())
            .count();
        let along = match sent {
            Some(Reply::Answers { answers }) => answers.len(),
            Some(Reply::Pass { given }) => given.len(),
            _ => 0,
        };
        format!(
            "; {answered} of {} answered, question {} showed, {along} went along",
            form.questions.len(),
            form.step + 1
        )
    }

    /// Writes the reply for the hook that waits in `dir`; `own` says it is
    /// this app's hook, which is never older than the app.
    fn send(&mut self, dir: &Path, own: bool, reply: &Reply, print: Option<Print>) -> Sent {
        let text = print.and_then(|print| print(&self.agent, &self.asks, reply));
        let sent = hold::answer_with(dir, &self.id, reply, text.as_deref());
        if let (Sent::Taken, Reply::Pass { given }, false, false) = (sent, reply, own, self.prints)
        {
            self.lost = given.len();
        }
        sent
    }

    pub fn press(&mut self, press: Press) -> Done {
        match (&mut self.asked, press) {
            (_, Press::InApp) => Done::Reply(Reply::PASS),
            (Asked::Question(form), Press::Option(at)) => form.click_option(at),
            (Asked::Question(form), Press::Other) => {
                form.click_other();
                Done::Nothing
            }
            (Asked::Question(form), Press::Back) => {
                form.back();
                Done::Nothing
            }
            (Asked::Question(form), Press::Next) => form.go_on(),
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
pub fn countdown(place: &str, ends: u64, now: u64) -> String {
    let left = ends.saturating_sub(now).div_ceil(1000);
    format!("Goes to {place} in {}:{:02}", left / 60, left % 60)
}

/// The text a hook prints for this agent's question and the user's reply,
/// empty for none. None when the agent is not known here.
pub type Print = fn(&str, &Asks, &Reply) -> Option<String>;

/// Every held question and approval.
#[derive(Debug)]
pub struct Board {
    pub held: Vec<Held>,
    /// The folders of the holds: this app's own hook's first, then those of
    /// other apps the hook may belong to.
    dirs: Vec<PathBuf>,
    print: Option<Print>,
}

impl Board {
    pub fn new(dir: PathBuf) -> Self {
        Self::over(vec![dir])
    }

    /// Over more than one folder; there is at least one.
    pub fn over(dirs: Vec<PathBuf>) -> Self {
        Self {
            held: Vec::new(),
            dirs,
            print: None,
        }
    }

    /// The same board, which also writes what the hook prints.
    pub fn printing(self, print: Print) -> Self {
        Self {
            print: Some(print),
            ..self
        }
    }

    pub fn dirs(&self) -> &[PathBuf] {
        &self.dirs
    }

    /// The folder of this request, or the first when it is in none.
    pub fn dir_of(&self, id: &str) -> PathBuf {
        hold::folder_of(&self.dirs, id)
            .or(self.dirs.first())
            .cloned()
            .unwrap_or_default()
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

    /// The open ones of `agent` that its app's window in front lets go to
    /// that app. Another agent's questions are not in it.
    pub fn released(&self, release: &Release, agent: &str) -> Vec<String> {
        self.open()
            .filter(|held| held.agent == agent)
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
        let dir = self.dir_of(id);
        let own = self.dirs.first() == Some(&dir);
        let print = self.print;
        let held = self.get_mut(id).filter(|held| held.end.is_none())?;
        let reply = match reply {
            Reply::Pass { .. } => held.pass(),
            reply => reply,
        };
        let sent = held.send(&dir, own, &reply, print);
        let end = match (sent, &reply) {
            (Sent::Failed, _) => {
                log::warn!("Fleet: the answer to {id} could not be written");
                return None;
            }
            (_, Reply::Pass { .. }) => End::InApp,
            (Sent::Taken | Sent::Already, _) => End::Sent,
            (Sent::TooLate, _) => End::TooLate,
        };
        let tally = held.tally((sent == Sent::Taken).then_some(&reply));
        log::info!("Fleet: {id} ended: {end:?}{tally}");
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
        let dirs = self.dirs.clone();
        let print = self.print;
        for held in self.held.iter_mut().filter(|held| held.end.is_none()) {
            let mut sent = None;
            let end = if now >= held.ends {
                End::TimedOut
            } else if hold::folder_of(&dirs, &held.id).is_none()
                || !alive(held.pid)
                || answered(&held.session, held.started)
            {
                End::AnsweredInApp
            } else if now + BEFORE_END_MS >= held.ends && held.pass() != Reply::PASS {
                if let Some(dir) = hold::folder_of(&dirs, &held.id) {
                    let own = dirs.first() == Some(dir);
                    let reply = held.pass();
                    let taken = held.send(dir, own, &reply, print) == Sent::Taken;
                    sent = taken.then_some(reply);
                }
                End::TimedOut
            } else {
                continue;
            };
            let tally = held.tally(sent.as_ref());
            log::info!("Fleet: {} ended: {end:?}{tally}", held.id);
            held.end = Some((end, now));
        }
        self.held
            .retain(|held| held.end.is_none_or(|(_, at)| at + ENDED_SHOW_MS > now));
    }
}

#[cfg(test)]
mod tests;
