//! The door's `wincraft chats fold|unfold <chat> list|right|both`: the arrow
//! before a chat in Fleet's list and above its sub-sessions at the right.
//! Fleet works out and makes the change (`fleet::subs::fold_cli`); here are
//! the reply, the audit record, the check that it reads back, and the
//! notice's Undo.

use super::*;

pub(super) fn fold(target: &mut dyn Target, request: &Request) -> Outcome {
    let folded = request.action == "chats.fold";
    let action = if folded { "chats.fold" } else { "chats.unfold" };
    if let Some(refused) = subs::list_is_off(target, action) {
        return refused;
    }
    let side = request.value.as_ref().and_then(Value::as_str);
    let plan = match target.fold_plan(&request.target, side.unwrap_or(""), folded) {
        Ok(plan) => plan,
        Err((message, hint)) => return Outcome::reply(agent_door::failed(action, &message, &hint)),
    };
    let sides = [
        ("folded_in_list", plan.from.list, plan.to.list),
        ("folded_at_right", plan.from.right, plan.to.right),
    ];
    let changed = sides.into_iter().filter(|(_, from, to)| from != to);
    let changes: Vec<Change> = changed
        .map(|(field, from, to)| Change::new("chat", &plan.id, field, json!(from), json!(to)))
        .collect();
    if changes.is_empty() || request.dry_run {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &changes, None));
    }
    let written = target.set_folds(&plan.id, plan.to);
    let passed = written && target.folds(&plan.id) == Some(plan.to);
    let does = if folded { "folded" } else { "unfolded" };
    let what = format!("{does} the sub-sessions of {}", plan.name);
    let undo = Undo::Folds {
        id: plan.id,
        from: plan.from,
        to: plan.to,
    };
    let verify = Verify { passed, checks: 1 };
    let thing = format!("Sub-sessions of {}", plan.name);
    finish(action, changes, verify, what, Some(undo)).of(thing)
}

/// Undo of a fold: only the sides the command changed go back, so a fold the
/// user made since on the other side stays.
pub(super) fn put_back(target: &mut dyn Target, id: &str, from: Folds, to: Folds) {
    let now = target.folds(id).unwrap_or(from);
    let side = |from: bool, to: bool, now: bool| if from == to { now } else { from };
    let folds = Folds {
        list: side(from.list, to.list, now.list),
        right: side(from.right, to.right, now.right),
    };
    if !target.set_folds(id, folds) {
        log::warn!("agent undo of the fold of {id}: the list could not be written");
    }
}

#[cfg(test)]
#[path = "folds_tests.rs"]
mod tests;
