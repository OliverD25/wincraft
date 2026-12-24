//! Claude Code as the engine sees it. A chat's id is its session file's
//! `local_` id. Its transcript, its hook events and its tokens go by
//! another id, the `cliSessionId`; that link stays inside this adapter.

use std::sync::Arc;

use serde_json::Value;

use super::sessions::{activity, Session};
use super::terminals::Listed;
use super::turns::{context, Turn};
use super::{card, hook, links, tail, terminals, tools, Claude, AGENT};
use crate::agent::event::Event;
use crate::agent::hook::{Asks, HookCall};
use crate::agent::session::SessionBook;
use crate::agent::tokens::TokenCount;
use crate::agent::{Agent, AgentChat, Command, Last, Launch, Open, Reply, SessionEnd, Told};
use crate::card::approval::Wants;
use crate::card::form::Question;
use crate::chats::{ChatRecord, Fork};
use crate::hold::Reply as Answer;
use crate::terminal::{Program, Running, PREFIX as TERMINAL};

impl From<Turn> for Last {
    fn from(turn: Turn) -> Last {
        Last {
            end: turn.end,
            text: turn.text,
            question: turn.question,
            tool: turn.tool.as_deref().map(tools::words),
            ssh: turn.ssh,
        }
    }
}

/// What the files tell about a chat beyond its record: its last turn, its
/// running jobs (how many, the oldest's start) and the user's compaction
/// setting.
pub fn told(
    session: &Session,
    turn: Option<Turn>,
    jobs: (usize, Option<u64>),
    setting: Option<u64>,
    now: u64,
) -> Told {
    let transcript = turn.as_ref().map(Turn::transcript).unwrap_or_default();
    Told {
        activity: activity(session, jobs, transcript.at(now)),
        context: turn.as_ref().and_then(|turn| {
            context::fill(&turn.context, setting, session.lineage.model.as_deref())
        }),
        last: turn.map(Last::from),
        asked_at: session.latest_user,
        turned_at: session.last_turn_edge,
        focused_at: session.lineage.last_focused,
        fork: session.fork(),
        terminal: None,
    }
}

/// The app writes a chat's branch once, when it starts; the transcript names
/// the one it is on now.
fn record(session: &Session, turn: Option<&Turn>) -> ChatRecord {
    let mut record = session.record();
    let folder = session.lineage.cwd.as_deref().unwrap_or_default();
    if let Some(branch) = turn.and_then(|turn| turn.branch_in(folder)) {
        record.branch = Some(branch.to_string());
    }
    record
}

impl Claude {
    fn chat(&self, session: &Session, setting: Option<u64>, now: u64) -> AgentChat {
        let cli = &session.cli_session_id;
        let turn = self.transcripts.turn(cli);
        AgentChat {
            record: record(session, turn.as_ref()),
            told: told(
                session,
                turn,
                self.transcripts.running(cli, now),
                setting,
                now,
            ),
        }
    }

    /// A session in a terminal. Only what the hook saw is told: a session
    /// that ended no turn yet has nothing to be done with.
    fn terminal_chat(&self, listed: &Listed, setting: Option<u64>, now: u64) -> AgentChat {
        let mut chat = self.chat(&listed.session, setting, now);
        chat.told.turned_at = listed.terminal.turned;
        chat.told.asked_at = listed.terminal.asked;
        let folder = listed.terminal.folder.clone();
        chat.told.terminal = Some(folder.unwrap_or_default());
        chat
    }
}

impl Agent for Claude {
    fn name(&self) -> &'static str {
        AGENT
    }

    fn shown_name(&self) -> &'static str {
        "Claude Code"
    }

    fn read_soon(self: Arc<Self>) {
        Claude::read_soon(&self);
    }

    fn read_now(&self) {
        Claude::read_now(self);
    }

    fn stop(&self) {
        Claude::stop(self);
    }

    fn changes(&self) -> Option<u64> {
        Some(self.changes.load(std::sync::atomic::Ordering::SeqCst))
    }

    fn unwatched(&self, on: bool) {
        self.unwatched
            .store(on, std::sync::atomic::Ordering::SeqCst);
    }

    fn chats(&self, now: u64) -> Vec<AgentChat> {
        let setting = self.compact_setting();
        let (sessions, _) = self.sessions();
        sessions
            .iter()
            .map(|session| self.chat(session, setting, now))
            .chain(
                self.terminals
                    .all()
                    .iter()
                    .map(|listed| self.terminal_chat(listed, setting, now)),
            )
            .collect()
    }

    fn find(&self, wanted: &dyn Fn(&str) -> bool, now: u64) -> Vec<AgentChat> {
        let setting = self.compact_setting();
        self.sessions_where(|session| wanted(&session.id))
            .iter()
            .map(|session| self.chat(session, setting, now))
            .chain(
                self.terminals
                    .all()
                    .iter()
                    .filter(|listed| wanted(&listed.session.id))
                    .map(|listed| self.terminal_chat(listed, setting, now)),
            )
            .collect()
    }

    fn archived_subs(&self) -> Vec<ChatRecord> {
        self.sessions_where(|session| session.archived && session.lineage.parent().is_some())
            .iter()
            .map(Session::record)
            .collect()
    }

    fn watch(&self, ids: &[&str]) {
        let wanted = ids.iter().filter_map(|id| self.cli_of(id)).collect();
        self.transcripts.want_for_deck(wanted);
    }

    fn watch_windows(&self, ids: &[&str]) {
        let wanted = ids.iter().filter_map(|id| self.cli_of(id)).collect();
        self.transcripts.want(wanted);
    }

    /// The desktop app's own ids. A chat on a server (`<server>/<file>`), a
    /// session in a terminal (`terminal/<id>`) and a fork the app started in
    /// one (`fork/<id>`) are not in its files.
    fn is_here(&self, id: &str) -> bool {
        id.starts_with(links::PREFIX)
    }

    fn chat_of(&self, session: &str) -> Option<String> {
        let (sessions, _) = self.sessions();
        sessions
            .iter()
            .rev()
            .find(|known| !session.is_empty() && known.cli_session_id == session)
            .map(|known| known.id.clone())
            .or_else(|| {
                let all = self.terminals.all();
                let listed = all.iter().find(|l| l.terminal.session == session)?;
                Some(listed.session.id.clone())
            })
    }

    fn replies(&self, id: &str) -> Option<Arc<Vec<Reply>>> {
        self.transcripts.replies(&self.cli_of(id)?)
    }

    fn launches(&self, id: &str) -> Option<Arc<Vec<Launch>>> {
        self.transcripts.launches(&self.cli_of(id)?)
    }

    fn session_end(&self, session: &str) -> Option<SessionEnd> {
        tail::session_end(self.places.projects.as_deref()?, session)
    }

    fn tokens(&self) -> Option<Arc<dyn TokenCount>> {
        let reader = Claude::tokens(self)?;
        Some(reader)
    }

    fn sessions(&self) -> Option<Arc<dyn SessionBook>> {
        let book = self.session_book()?;
        Some(book)
    }

    fn short_model<'a>(&self, model: &'a str) -> &'a str {
        model.strip_prefix("claude-").unwrap_or(model)
    }

    fn event(&self, input: &str) -> Option<Event> {
        hook::call(input).map(|call| call.event)
    }

    fn hook(&self, input: &str) -> Option<HookCall> {
        hook::call(input)
    }

    fn in_terminal(&self, _event: &Event, variable: &dyn Fn(&str) -> Option<String>) -> bool {
        terminals::in_terminal(variable)
    }

    fn is_program(&self, program: &Program) -> bool {
        terminals::is_program(program)
    }

    fn terminals(&self) -> Vec<Running> {
        self.terminals.running()
    }

    fn turn_asks(&self, event: &Event) -> bool {
        hook::turn_asks(event)
    }

    fn answer(&self, asks: &Asks, answer: &Answer, denied: &str) -> Option<String> {
        hook::output(asks, answer, denied)
    }

    fn questions(&self, input: &Value) -> Vec<Question> {
        card::questions(input)
    }

    fn wants(&self, tool: &str, input: &Value) -> Wants {
        card::wants(tool, input)
    }

    fn open(&self, id: &str) -> Option<Open> {
        if id.starts_with(TERMINAL) {
            let running = self.terminals.running();
            let found = running.into_iter().find(|running| running.id == id)?;
            return Some(Open::Terminal(found.console));
        }
        links::chat_link(id).map(Open::Link)
    }

    fn fork(&self, fork: &Fork, new_session: &str) -> Option<Command> {
        Some(links::fork(fork, new_session))
    }
}

#[cfg(test)]
mod tests;
