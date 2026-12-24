//! The hook's half of a hold (`crate::hold`): a question or a permission
//! request waits on the app's card while the running app agrees, and the
//! user's answer goes back to the agent. In every other case nothing is
//! printed and nothing waits.

use std::time::{Duration, Instant};

use serde_json::Value;

use super::{state_path, App, Hook};
use crate::agent::hook::{Asks, HookCall};
use crate::chats::BARE_AGENT;
use crate::hold::{self, safe_id, Reply, Request, Waited};

/// The request's id: the tool call's own id, or, for a request that has
/// none, the chat, this process and the time.
fn hold_id(asks: &Asks, session: &str, pid: u32, now: u64) -> String {
    let tool = safe_id(asks.id.as_deref().unwrap_or_default());
    if !tool.is_empty() {
        return tool;
    }
    format!("{}-{pid}-{now}", safe_id(session))
}

/// The agents read one JSON object, or nothing.
fn printable(text: &str) -> bool {
    text.is_empty() || matches!(serde_json::from_str(text), Ok(Value::Object(_)))
}

impl Hook<'_> {
    /// One hold. Returns the text to print, if the user answered on the
    /// card.
    pub(super) fn hold(
        &self,
        call: &HookCall,
        app: &mut dyn App,
        every: Duration,
    ) -> Option<String> {
        let asks = call.asks.as_ref()?;
        let event = &call.event;
        let folder = hold::dir_in(self.folder);
        let pid = std::process::id();
        let now = self.host.now_ms();
        let id = hold_id(asks, &event.session, pid, now);
        let name = self.agent.name();
        let request = Request {
            id: id.clone(),
            asks: if name == BARE_AGENT { "" } else { name }.to_string(),
            session: event.session.clone(),
            approval: asks.approval,
            tool_name: asks.tool.clone(),
            tool_input: asks
                .input
                .as_ref()
                .and_then(|input| serde_json::to_value(input).ok())
                .unwrap_or(Value::Null),
            cwd: event.folder.clone().unwrap_or_default(),
            pid,
            at: now,
            prints: true,
        };
        hold::write_request(self.host, &folder, &request).ok()?;
        let mut secs = app.hold(&id);
        // The agent gives the hook time for one hold, so a second app gets
        // what is left of it.
        let until = Instant::now() + Duration::from_secs(secs);
        while secs > 0 {
            let left = until.saturating_duration_since(Instant::now());
            let hold = left.min(Duration::from_secs(secs));
            match hold::wait(&folder, &id, hold, every, || app.holds()) {
                Waited::Answered(taken) => {
                    // "Answer in the app": the agent asks there now.
                    if !matches!(taken.reply, Reply::Pass { .. }) {
                        self.answered_here(&event.session, app);
                    }
                    return match taken.print.filter(|text| printable(text)) {
                        Some(text) => (!text.is_empty()).then_some(text),
                        None => self.agent.answer(asks, &taken.reply, app.denied()),
                    };
                }
                Waited::Nobody => return None,
                Waited::AppGone => secs = app.hold_again(&id),
            }
        }
        hold::finish(&folder, &id);
        None
    }

    /// Clears the chat's mark after an answer on the card. The turn can be
    /// over already, and then no later event would clear it.
    fn answered_here(&self, session: &str, app: &mut dyn App) {
        let folder = hold::dir_in(self.folder);
        if self.agent.hook_holds_approval() && !hold::approval_waits(self.host, &folder, session) {
            let _ = std::fs::remove_file(state_path(self.folder, session));
            app.answered(session);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_object_or_nothing_is_printed() {
        assert!(printable("") && printable(r#"{"a":1}"#));
        assert!(!printable("[1]") && !printable("{") && !printable("yes"));
    }

    #[test]
    fn the_id_is_the_tool_call_or_the_chat_process_and_time() {
        let mut asks = Asks {
            approval: false,
            tool: "Ask".into(),
            id: Some("toolu_1".into()),
            input: None,
        };
        assert_eq!(hold_id(&asks, "s-1", 9, 100), "toolu_1");
        asks.id = None;
        assert_eq!(hold_id(&asks, "s-1", 9, 100), "s-1-9-100");
    }
}
