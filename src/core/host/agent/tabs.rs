//! The door's open tabs of Fleet: `wincraft tabs list`, and `tabs open`,
//! `close`, `pin` and `unpin <chat>`. Fleet works out and makes the change
//! (`fleet::chat_tabs::door`); here are the reply, the audit record, the
//! check that it reads back, and the notice's Undo.

use super::*;

/// Why the chat list, and so its tabs, is out of reach here.
pub(super) fn stopped(target: &dyn Target, action: &str) -> Option<Outcome> {
    let mut plugins = target.plugins().into_iter();
    let plugin = plugins.find(|plugin| plugin.id == "fleet")?;
    let (message, hint) = plugin.stopped("run it again")?;
    Some(Outcome::reply(agent_door::failed(action, &message, &hint)))
}

pub(super) fn tabs_list(target: &dyn Target) -> Outcome {
    let action = "tabs.list";
    if let Some(stopped) = stopped(target, action) {
        return stopped;
    }
    Outcome::reply(match target.chat_tabs() {
        Ok(tabs) => agent_door::ok(action, tabs),
        Err((message, hint)) => agent_door::failed(action, &message, &hint),
    })
}

/// How `action` leaves the tab, and the words of its notice around the name
/// of the chat.
fn wanted(action: &str) -> (TabStand, &'static str, &'static str) {
    match action {
        "tabs.open" => (TabStand::Open, "opened ", " in a tab"),
        "tabs.pin" => (TabStand::Pinned, "pinned the tab of ", ""),
        "tabs.unpin" => (TabStand::Open, "took the pin off the tab of ", ""),
        _ => (TabStand::Closed, "closed the tab of ", ""),
    }
}

pub(super) fn tabs_set(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = request.action.as_str();
    if let Some(stopped) = stopped(target, action) {
        return stopped;
    }
    let plan = match target.chat_tab_plan(&request.target) {
        Ok(plan) => plan,
        Err((message, hint)) => return Outcome::reply(agent_door::failed(action, &message, &hint)),
    };
    let (to, before, after) = wanted(action);
    let is_pinned = plan.from == TabStand::Pinned;
    let nothing = match action {
        "tabs.open" => is_pinned,
        "tabs.unpin" => !is_pinned,
        _ => false,
    };
    if nothing || plan.from == to {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    if to == TabStand::Pinned && !plan.can_pin {
        let message = "no more tabs can be pinned";
        let hint = "unpin one first: wincraft tabs unpin <chat>; wincraft tabs list shows them";
        return Outcome::reply(agent_door::failed(action, message, hint));
    }
    let (from, now) = (json!(plan.from.word()), json!(to.word()));
    let changes = vec![Change::new("tab", &plan.id, "tab", from, now)];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let written = target.set_chat_tab(&plan.id, to);
    let passed = written && target.chat_tab(&plan.id) == Some(to);
    let what = format!("{before}{}{after}", plan.name);
    // The preview has no way back, for the next pick would replace it: a tab
    // that was opened from it stays, one that was pinned loses its pin.
    let back = match plan.from {
        TabStand::Preview if to == TabStand::Open => None,
        TabStand::Preview => Some(TabStand::Open),
        from => Some(from),
    };
    let undo = back.map(|to| Undo::Tab { id: plan.id, to });
    let thing = format!("Tab of {}", plan.name);
    finish(action, changes, Verify { passed, checks: 1 }, what, undo).of(thing)
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
