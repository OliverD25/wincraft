//! The hook's half of a hold (`crate::hold`): a question or a permission
//! request waits on the app's card while the running app agrees, and the
//! user's answer goes back to the agent. In every other case nothing is
//! printed and nothing waits.

use std::time::Duration;

use serde_json::Value;

use super::{App, Hook};
use crate::agent::hook::{Asks, HookCall};
use crate::chats::BARE_AGENT;
use crate::hold::{self, safe_id, Request};

/// The request's id: the tool call's own id, or, for a request that has
/// none, the chat, this process and the time.
fn hold_id(asks: &Asks, session: &str, pid: u32, now: u64) -> String {
    let tool = safe_id(asks.id.as_deref().unwrap_or_default());
    if !tool.is_empty() {
        return tool;
    }
    format!("{}-{pid}-{now}", safe_id(session))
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
        };
        hold::write_request(self.host, &folder, &request).ok()?;
        let secs = app.hold(&id);
        if secs == 0 {
            hold::finish(&folder, &id);
            return None;
        }
        let reply = hold::wait(&folder, &id, Duration::from_secs(secs), every)?;
        self.agent.answer(asks, &reply, app.denied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
