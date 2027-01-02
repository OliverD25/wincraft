//! The door's `wincraft chats move <chat> <group> [place]`: a chat of Fleet's
//! list goes to a place in a group of the user's own, or out of its group.
//! Fleet works out and makes the change (`fleet::group_order::cli`); here
//! are the reply, the audit record, the check that it reads back, and the
//! notice's Undo.

use deck_engine::list::order::ALL_ID;

use super::*;

pub(super) fn chat_move(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "chats.move";
    if let Some(refused) = subs::list_is_off(target, action) {
        return refused;
    }
    let ask = request.value.clone().unwrap_or_default();
    let ask: MoveAsk = match serde_json::from_value(ask) {
        Ok(ask) => ask,
        Err(_) => {
            let hint = "wincraft chats move <chat> <group>";
            return Outcome::reply(agent_door::failed(action, "the group is missing", hint));
        }
    };
    let plan = match target.move_plan(&request.target, &ask) {
        Ok(plan) => plan,
        Err((message, hint)) => return Outcome::reply(agent_door::failed(action, &message, &hint)),
    };
    let place = |home: &ChatHome| (home.group != ALL_ID).then_some(home.at + 1);
    let (from, to) = (&plan.groups.0, &plan.groups.1);
    let sides = [
        ("group", json!(from), json!(to)),
        ("place", json!(place(&plan.from)), json!(place(&plan.to))),
    ];
    let same_group = plan.from.group == plan.to.group;
    let changes: Vec<Change> = sides
        .into_iter()
        .filter(|_| plan.from != plan.to)
        .filter(|(field, from, to)| from != to || (*field == "group" && !same_group))
        .map(|(field, from, to)| Change::new("chat", &plan.id, field, from, to))
        .collect();
    if changes.is_empty() || request.dry_run {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &changes, None));
    }
    let written = target.set_chat_home(&plan.id, &plan.to);
    let passed = written && target.chat_home(&plan.id).as_ref() == Some(&plan.to);
    let what = match plan.to.group.as_str() {
        ALL_ID => format!("took {} out of the group {from}", plan.name),
        _ if same_group => format!("moved {} in the group {to}", plan.name),
        _ => format!("put {} into the group {to}", plan.name),
    };
    let undo = Undo::ChatHome {
        id: plan.id,
        from: plan.from,
    };
    let verify = Verify { passed, checks: 1 };
    finish(action, changes, verify, what, Some(undo)).of(format!("Place of {}", plan.name))
}

#[cfg(test)]
#[path = "moves_tests.rs"]
mod tests;
