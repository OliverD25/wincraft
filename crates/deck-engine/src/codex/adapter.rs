//! Codex as the engine sees it. A chat's id is its session id.

use std::sync::Arc;

use serde_json::Value;

use super::store::Chat;
use super::terminals::Terminals;
use super::{hook, terminals, Codex, AGENT, LISTED_MOST};
use crate::agent::event::Event;
use crate::agent::hook::{Asks, HookCall};
use crate::agent::End;
use crate::agent::{Agent, AgentChat, Command, Last, Open, Reply, Told};
use crate::card::approval::Wants;
use crate::chats::{valid_id, Activity, ChatId, ChatRecord, Doing, Fork};
use crate::hold::Reply as Answer;
use crate::host::Host;
use crate::list::chat::Fill;
use crate::terminal::{Process, Program, Running};

/// Where a repository keeps its worktrees. Codex's own worktrees lie
/// elsewhere, and its files do not say which repository they belong to.
const WORKTREES: [&str; 2] = ["/.claude/worktrees/", "\\.claude\\worktrees\\"];

/// The folder a chat counts for. The separators stay as written, for this
/// runs on Windows and on Linux.
fn repository(cwd: &str) -> Option<String> {
    let cwd = cwd.trim();
    let lower = cwd.to_ascii_lowercase();
    let cut = WORKTREES
        .iter()
        .find_map(|mark| lower.find(mark))
        .unwrap_or(cwd.len());
    let folder = cwd[..cut].trim_end_matches(['/', '\\']);
    (!folder.is_empty()).then(|| folder.to_string())
}

fn record(id: &str, chat: &Chat) -> ChatRecord {
    let rollout = &chat.rollout;
    ChatRecord {
        id: ChatId::new(AGENT, id),
        title: rollout.title.clone().unwrap_or_default(),
        folder: rollout.cwd.as_deref().and_then(repository),
        branch: rollout.branch.clone(),
        model: rollout.model.clone(),
        parent: rollout
            .forked_from
            .as_deref()
            .map(|parent| ChatId::new(AGENT, parent)),
        started: false,
        created: rollout.created,
        archived: chat.archived,
        last_activity: Some(chat.last_activity()),
    }
}

fn told(id: &str, chat: &Chat, terminals: &Terminals, now: u64) -> Told {
    let terminal = terminals.of(id).map(|terminal| {
        let folder = terminal.folder.or_else(|| chat.rollout.cwd.clone());
        folder.unwrap_or_default()
    });
    let rollout = &chat.rollout;
    let fork = Fork::new(id, rollout.cwd.as_deref());
    if !chat.caught_up {
        return Told {
            fork,
            terminal,
            ..Told::default()
        };
    }
    let works = chat.works(now) && !terminals.ended_after(id, chat.last_activity());
    let doing = rollout.working.map(|_| match works {
        true => Doing::Working,
        false => Doing::Idle,
    });
    let last = (rollout.end != End::Unknown || rollout.text.is_some()).then(|| Last {
        end: rollout.end,
        text: rollout.text.clone(),
        tool: rollout
            .pending
            .as_ref()
            .filter(|_| works)
            .map(|(_, tool)| tool.clone()),
        ..Last::default()
    });
    Told {
        activity: Activity {
            doing,
            since: rollout.started.filter(|_| works),
            jobs: 0,
        },
        last,
        asked_at: rollout.asked_at,
        turned_at: rollout.turned_at,
        focused_at: None,
        context: rollout
            .tokens
            .zip(rollout.window)
            .map(|(tokens, limit)| Fill {
                tokens,
                limit,
                compactions: rollout.compactions,
            }),
        fork,
        terminal,
    }
}

impl Codex {
    fn chat(&self, id: &str, chat: &Chat, now: u64) -> AgentChat {
        AgentChat {
            record: record(id, chat),
            told: told(id, chat, &self.terminals, now),
        }
    }
}

/// `codex <verb> <id>` in the chat's folder.
fn command(verb: &str, session: &str, folder: Option<String>) -> Command {
    Command {
        program: "codex".to_string(),
        args: vec![verb.to_string(), session.to_string()],
        folder,
    }
}

impl Agent for Codex {
    fn name(&self) -> &'static str {
        AGENT
    }

    fn shown_name(&self) -> &'static str {
        "Codex"
    }

    fn read_soon(self: Arc<Self>) {
        self.start_read();
    }

    fn read_now(&self) {
        self.pass(u64::MAX);
    }

    fn stop(&self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    fn changes(&self) -> Option<u64> {
        Some(self.changes.load(std::sync::atomic::Ordering::SeqCst))
    }

    fn unwatched(&self, on: bool) {
        self.unwatched
            .store(on, std::sync::atomic::Ordering::SeqCst);
    }

    fn chats(&self, now: u64) -> Vec<AgentChat> {
        let published = self.store.published();
        let running = self.terminals.all();
        let mut rows: Vec<(&String, &Arc<Chat>)> = published
            .chats
            .iter()
            .filter(|(id, chat)| {
                chat.listed(now) || running.iter().any(|known| known.session == **id)
            })
            .collect();
        rows.sort_by(|a, b| {
            b.1.last_activity()
                .cmp(&a.1.last_activity())
                .then(a.0.cmp(b.0))
        });
        rows.iter()
            .take(LISTED_MOST)
            .map(|(id, known)| self.chat(id, known, now))
            .collect()
    }

    fn find(&self, wanted: &dyn Fn(&str) -> bool, now: u64) -> Vec<AgentChat> {
        let published = self.store.published();
        published
            .known
            .iter()
            .filter(|id| wanted(id))
            .filter_map(|id| {
                self.store.ask(id);
                let known = published.chats.get(id)?;
                (!known.rollout.subagent).then(|| self.chat(id, known, now))
            })
            .collect()
    }

    fn archived_subs(&self) -> Vec<ChatRecord> {
        let published = self.store.published();
        let chats = published.chats.iter();
        chats
            .filter(|(_, chat)| chat.archived && !chat.rollout.subagent)
            .filter(|(_, chat)| chat.rollout.forked_from.is_some())
            .map(|(id, chat)| record(id, chat))
            .collect()
    }

    /// Not before the first read, and not while the chat's file is there
    /// and not read: it would look gone.
    fn is_here(&self, id: &str) -> bool {
        let published = self.store.published();
        published.read
            && valid_id(id)
            && (!published.known.contains(id) || published.chats.contains_key(id))
    }

    fn chat_of(&self, session: &str) -> Option<String> {
        let published = self.store.published();
        let subagent = published
            .chats
            .get(session)
            .is_some_and(|chat| chat.rollout.subagent);
        (published.known.contains(session) && !subagent).then(|| session.to_string())
    }

    fn replies(&self, id: &str) -> Option<Arc<Vec<Reply>>> {
        let published = self.store.published();
        let chat = published.chats.get(id)?;
        chat.caught_up.then(|| Arc::clone(&chat.replies))
    }

    fn short_model<'a>(&self, model: &'a str) -> &'a str {
        model.strip_prefix("gpt-").unwrap_or(model)
    }

    fn event(&self, input: &str) -> Option<Event> {
        hook::read(input).map(|hook| hook.event)
    }

    fn hook(&self, input: &str) -> Option<HookCall> {
        hook::call(input)
    }

    /// Codex goes on with its turn, and even ends it, while an approval
    /// waits (0.179: a command that takes over 30 s goes to the background).
    fn hook_holds_approval(&self) -> bool {
        true
    }

    /// Codex's hook says "Bash" for every shell, PowerShell too.
    fn shown_tool<'a>(&self, tool: &'a str) -> &'a str {
        match tool {
            "Bash" => "Command",
            tool => tool,
        }
    }

    fn in_terminal(&self, event: &Event, _variable: &dyn Fn(&str) -> Option<String>) -> bool {
        terminals::in_terminal(event.transcript.as_deref())
    }

    fn is_program(&self, program: &Program) -> bool {
        terminals::is_program(program)
    }

    fn terminal_process(
        &self,
        event: &Event,
        taken: &[Process],
        host: &dyn Host,
    ) -> Option<Process> {
        terminals::process_of(event, taken, host)
    }

    fn terminals(&self) -> Vec<Running> {
        self.terminals.running()
    }

    /// Codex shows its question only after the hook ended, and only a
    /// permission can be answered by the hook.
    fn answer(&self, asks: &Asks, answer: &Answer, denied: &str) -> Option<String> {
        let allow = match answer {
            Answer::Allow => true,
            Answer::Deny => false,
            Answer::Answers { .. } | Answer::Pass { .. } => return None,
        };
        asks.approval
            .then(|| hook::permission_answer(allow, denied))
    }

    fn wants(&self, tool: &str, input: &Value) -> Wants {
        hook::wants(tool, input)
    }

    fn open(&self, id: &str) -> Option<Open> {
        if let Some(terminal) = self.terminals.of(id) {
            return Some(Open::Terminal(terminal.console()));
        }
        let published = self.store.published();
        let chat = published.chats.get(id)?;
        let folder = chat.rollout.cwd.clone();
        Some(Open::Run(command("resume", id, folder)))
    }

    /// Codex gives the fork its own id, so `new_session` is not used.
    fn fork(&self, fork: &Fork, _new_session: &str) -> Option<Command> {
        Some(command("fork", &fork.session, Some(fork.folder.clone())))
    }
}
