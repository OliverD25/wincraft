//! The door's open tabs of Fleet: `wincraft tabs list`, `tabs open <chat>`
//! and `tabs close <chat>`. Fleet works out and makes the change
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

pub(super) fn tabs_set(target: &mut dyn Target, request: &Request, open: bool) -> Outcome {
    let action = request.action.as_str();
    if let Some(stopped) = stopped(target, action) {
        return stopped;
    }
    let plan = match target.chat_tab_plan(&request.target) {
        Ok(plan) => plan,
        Err((message, hint)) => return Outcome::reply(agent_door::failed(action, &message, &hint)),
    };
    let to = if open {
        TabStand::Open
    } else {
        TabStand::Closed
    };
    if plan.from == to {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let (from, now) = (json!(plan.from.word()), json!(to.word()));
    let changes = vec![Change::new("tab", &plan.id, "tab", from, now)];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let written = target.set_chat_tab(&plan.id, open);
    let passed = written && target.chat_tab(&plan.id) == Some(to);
    let what = if open {
        format!("opened {} in a tab", plan.name)
    } else {
        format!("closed the tab of {}", plan.name)
    };
    // A preview that stays now has no way back: the next pick would replace it.
    let undo = (!open || plan.from == TabStand::Closed).then_some(Undo::Tab {
        id: plan.id,
        open: !open,
    });
    let thing = format!("Tab of {}", plan.name);
    finish(action, changes, Verify { passed, checks: 1 }, what, undo).of(thing)
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
