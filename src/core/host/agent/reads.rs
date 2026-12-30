//! The door's reads of the chat list's window: `chats list|show`, `inbox
//! list`, `waits list`, `usage show`, `servers list` and `news list`. The list answers
//! from what it read last (`fleet::reads`); nothing changes, so there is no
//! notice and no audit line.

use super::*;

pub(super) fn read(target: &dyn Target, request: &Request) -> Outcome {
    let action = request.action.as_str();
    if let Some(stopped) = tabs::stopped(target, action) {
        return stopped;
    }
    let limit = request.value.as_ref().and_then(Value::as_u64);
    let limit = limit.map(|most| usize::try_from(most).unwrap_or(usize::MAX));
    let read = match action {
        "chats.show" => FleetRead::Chat(request.target.clone()),
        "waits.list" => FleetRead::Waits,
        "usage.show" => FleetRead::Usage,
        "servers.list" => FleetRead::Servers,
        "news.list" => FleetRead::News(limit),
        "inbox.list" => FleetRead::Inbox(limit),
        _ => FleetRead::Chats(limit),
    };
    Outcome::reply(match target.fleet_read(&read) {
        Ok(data) => agent_door::ok(action, data),
        Err((message, hint)) => agent_door::failed(action, &message, &hint),
    })
}

#[cfg(test)]
#[path = "reads_tests.rs"]
mod tests;
