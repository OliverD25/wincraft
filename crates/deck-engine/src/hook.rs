//! One run of an agent's hook: a short process the agent starts for an
//! event, with the event's data as text. It decides whether the chat now
//! waits for the user (a question, a permission prompt) or was answered,
//! tells the running app (`App`), and may hold a question until the user
//! answered it on the app's card.
//!
//! It must stay quiet and fast: the agent waits for it, and what it prints
//! changes what the agent does. So it prints one thing only: the answer the
//! user gave on the card.
//!
//! One small file per chat remembers why the chat was marked, so that only
//! the right event clears the mark.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::agent::event::{Call, What};
use crate::agent::hook::HookCall;
use crate::agent::Agent;
use crate::chats::Ask;
use crate::files::strip_bom;
use crate::hold::{approval_waits, dir_in};
use crate::host::Host;
use crate::terminal;

mod hold;

/// The `by` of a mark set when a turn ended with a question. The files have
/// had this word from the start.
const TURN_END: &str = "Stop (reply asks)";
/// How often a held hook looks for the user's answer.
const LOOK_EVERY: Duration = Duration::from_millis(150);

/// The running app, as the hook reaches it. `session` is the agent's own
/// session id.
pub trait App {
    /// The chat waits for the user.
    fn waits(&mut self, session: &str, ask: Ask);

    /// The chat was answered, or goes on.
    fn answered(&mut self, session: &str);

    /// Asks the app to hold the request with this id on its card. Returns
    /// how long it does, in seconds; 0 when it does not.
    fn hold(&mut self, id: &str) -> u64;

    /// Whether the app that holds the request still runs.
    fn holds(&mut self) -> bool {
        true
    }

    /// The app that held this request is gone: asks another one, as `hold`
    /// does. 0 when no app holds it, and then the agent asks itself.
    fn hold_again(&mut self, _id: &str) -> u64 {
        0
    }

    /// What the agent reads when the user denied something on the card.
    fn denied(&self) -> &str;
}

/// Why a chat was marked, saved until the mark is cleared.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    /// The tool's name for the event that set the mark, or `TURN_END`.
    pub by: String,
    /// The tool the mark waits for, if a tool set it.
    pub tool_name: Option<String>,
    pub tool_id: Option<String>,
    /// `QUESTION` or `APPROVAL`.
    pub kind: String,
}

const QUESTION: &str = "question";
const APPROVAL: &str = "approval";

impl Saved {
    fn at_turn_end(&self) -> bool {
        self.by.starts_with("Stop")
    }

    /// A question card set the mark. A turn's end names no tool.
    fn by_question_card(&self) -> bool {
        self.kind == QUESTION
            && self
                .tool_name
                .as_deref()
                .is_some_and(|name| !name.is_empty())
    }
}

/// What one hook call does: clear the chat's mark, then maybe mark it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub answer: bool,
    pub wait: Option<Ask>,
}

/// Whether this finished tool is the one the mark waits for: the same call
/// when both have an id, else the same tool name. A mark with no tool is
/// cleared by any tool.
fn same_tool(saved: &Saved, done: &Call) -> bool {
    let done_id = done.id.as_deref().unwrap_or_default();
    match (saved.tool_id.as_deref(), saved.tool_name.as_deref()) {
        (Some(id), _) if !id.is_empty() && !done_id.is_empty() => done_id == id,
        (_, Some(name)) if !name.is_empty() => done.tool == name,
        _ => true,
    }
}

/// The decision table. `turn_asks` may read the chat's file, so it runs
/// only when a turn ended.
///
/// The user's message and a turn's end always clear a mark. A tool that
/// finished does only when the mark waits for that tool, and never when a
/// turn's end set the mark: a tool that ends seconds later is not the
/// user's answer.
pub fn plan(what: &What, saved: Option<&Saved>, turn_asks: impl FnOnce() -> bool) -> Plan {
    let answers = |answer: bool| Plan { answer, wait: None };
    let waits = |ask: Ask| Plan {
        answer: false,
        wait: Some(ask),
    };
    match what {
        // The user's own message answers whatever the chat asked, also a
        // mark this hook did not set (an older hook's, which nothing else
        // clears).
        What::Message => answers(true),
        What::ToolDone(call) => {
            answers(saved.is_some_and(|saved| !saved.at_turn_end() && same_tool(saved, call)))
        }
        What::TurnEnded(_) => Plan {
            answer: saved.is_some(),
            wait: turn_asks().then_some(Ask::Question),
        },
        What::Question(_) => waits(Ask::Question),
        // An agent can ask permission to show a question card. That must
        // not turn the card into an approval (2026-11-14: the deck said
        // Approve for a question). An event that names no tool is about the
        // mark before it.
        What::Approval(None) if saved.is_some_and(Saved::by_question_card) => waits(Ask::Question),
        What::Approval(_) => waits(Ask::Approval),
        What::Started | What::Ended | What::ToolStarts(_) => Plan::default(),
    }
}

/// What is saved for a new mark. It waits for this call's tool, or, for a
/// call that names none, for the one the chat's tool mark already has.
fn saved_for(call: &HookCall, before: Option<&Saved>, ask: Ask) -> Saved {
    let ended = matches!(call.event.what, What::TurnEnded(_));
    let (tool_name, tool_id) = match &call.event.what {
        What::Question(call) | What::Approval(Some(call)) => {
            (Some(call.tool.clone()), call.id.clone())
        }
        What::Approval(None) => before
            .filter(|before| !before.at_turn_end())
            .map(|before| (before.tool_name.clone(), before.tool_id.clone()))
            .unwrap_or_default(),
        _ => (None, None),
    };
    Saved {
        by: if ended {
            TURN_END.to_string()
        } else {
            call.name.clone()
        },
        tool_name,
        tool_id,
        kind: match ask {
            Ask::Approval => APPROVAL,
            Ask::Question => QUESTION,
        }
        .to_string(),
    }
}

/// The chat's file: only letters, digits, `-` and `_` of the session id.
pub fn state_path(folder: &Path, session: &str) -> PathBuf {
    let safe: String = session
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let safe = if safe.is_empty() { "unknown" } else { &safe };
    folder.join(format!("{safe}.json"))
}

/// The user stopped the turn, or the session ended: what it asked is over,
/// also when the tool has not stopped the waiting hook yet.
fn is_end(call: &HookCall) -> bool {
    matches!(call.event.what, What::Ended) || call.name == "Interrupt"
}

fn read_saved(path: &Path) -> Option<Saved> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(strip_bom(&text)).ok()
}

/// The hook of one agent.
pub struct Hook<'a> {
    pub agent: &'a dyn Agent,
    pub host: &'a dyn Host,
    /// The folder of the marks; the held questions are in a folder in it.
    pub folder: &'a Path,
}

impl Hook<'_> {
    /// One run. Returns what to print: the user's answer from the card, in
    /// the agent's words, or None.
    pub fn run(&self, input: &str, app: &mut dyn App) -> Option<String> {
        self.run_looking(input, app, LOOK_EVERY)
    }

    fn run_looking(&self, input: &str, app: &mut dyn App, every: Duration) -> Option<String> {
        let call = self.agent.hook(input)?;
        terminal::note(self.agent, self.host, self.folder, &call);
        self.mark(&call, app);
        self.hold(&call, app, every)
    }

    /// Clears the chat's mark, or sets one, and tells the app. Returns the
    /// plan it carried out.
    pub fn mark(&self, call: &HookCall, app: &mut dyn App) -> Plan {
        let event = &call.event;
        let session = event.session.as_str();
        let path = state_path(self.folder, session);
        if self.agent.hook_holds_approval()
            && !is_end(call)
            && approval_waits(self.host, &dir_in(self.folder), session)
        {
            return Plan::default();
        }
        let saved = read_saved(&path);
        let plan = plan(&event.what, saved.as_ref(), || self.agent.turn_asks(event));
        if plan.answer {
            let _ = std::fs::remove_file(&path);
            app.answered(session);
        }
        if let Some(ask) = plan.wait {
            let before = saved.as_ref().filter(|_| !plan.answer);
            if let Ok(text) = serde_json::to_string(&saved_for(call, before, ask)) {
                let _ = self.host.write(&path, &text);
            }
            app.waits(session, ask);
        }
        plan
    }
}

#[cfg(test)]
mod tests;
