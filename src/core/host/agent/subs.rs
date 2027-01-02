//! The door's `wincraft chats sub <chat> show|hide`: whether a
//! sub-session has a line in Fleet's list. Fleet works out and makes the
//! change (`fleet::subs::cli`); here are the reply, the audit record, the
//! check that it reads back, and the notice's Undo.

use super::*;

pub(super) fn sub(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "chats.sub";
    if let Some(refused) = list_is_off(target, action) {
        return refused;
    }
    let wanted = request.value.as_ref().and_then(Value::as_str);
    let plan = match target.sub_plan(&request.target, wanted.unwrap_or("")) {
        Ok(plan) => plan,
        Err((message, hint)) => return Outcome::reply(agent_door::failed(action, &message, &hint)),
    };
    if plan.from == plan.to {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let (from, to) = (json!(plan.was()), json!(plan.to.choice().word()));
    let changes = vec![Change::new("chat", &plan.id, "in_the_list", from, to)];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let written = target.set_sub(&plan.id, plan.to);
    let passed = written && target.sub_marks(&plan.id) == Some(plan.to);
    let what = match plan.to.choice() {
        SubChoice::Show => format!("put {} into the list", plan.name),
        SubChoice::Hide => format!("hid {} from the list", plan.name),
    };
    let undo = Undo::Sub {
        id: plan.id,
        from: plan.from,
    };
    let verify = Verify { passed, checks: 1 };
    finish(action, changes, verify, what, Some(undo)).of(format!("Line of {}", plan.name))
}

/// The refusal while the list is off in this app: the change would go into
/// the list that nobody sees here.
pub(super) fn list_is_off(target: &dyn Target, action: &str) -> Option<Outcome> {
    let mut plugins = target.plugins().into_iter();
    let plugin = plugins.find(|plugin| plugin.on && plugin.list_off.is_some())?;
    let (message, hint) = plugin.stopped("run it again")?;
    Some(Outcome::reply(agent_door::failed(action, &message, &hint)))
}

#[cfg(test)]
#[path = "subs_tests.rs"]
mod tests;
