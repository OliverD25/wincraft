//! The door's Fleet icons: `wincraft chats icon <chat> <emoji>` and
//! `wincraft groups icon <group> <emoji>`, an empty emoji removing it.
//! Fleet works out and makes the change (`fleet::icons::cli`),
//! in the list its window shows; here are the reply, the audit record, the
//! check that the emoji reads back, and the notice's Undo.

use super::*;

pub(super) fn icon(target: &mut dyn Target, request: &Request, kind: IconKind) -> Outcome {
    let action = kind.action();
    // The change would go into the list that nobody sees here.
    let mut plugins = target.plugins().into_iter();
    if let Some(plugin) = plugins.find(|plugin| plugin.on && plugin.list_off.is_some()) {
        if let Some((message, hint)) = plugin.stopped("run it again") {
            return Outcome::reply(agent_door::failed(action, &message, &hint));
        }
    }
    let emoji = request.value.as_ref().and_then(Value::as_str).unwrap_or("");
    let plan = match target.deck_icon_plan(kind, &request.target, emoji) {
        Ok(plan) => plan,
        Err((message, hint)) => return Outcome::reply(agent_door::failed(action, &message, &hint)),
    };
    if plan.from == plan.to {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let changes = vec![Change::new(
        kind.entity(),
        &plan.id,
        "icon",
        json!(plan.from),
        json!(plan.to),
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let written = target.set_deck_icon(kind, &plan.id, plan.to.as_deref());
    let passed = written && target.deck_icon(kind, &plan.id) == plan.to;
    let what = match &plan.to {
        Some(emoji) => format!("gave {} the icon {emoji}", plan.name),
        None => format!("removed the icon of {}", plan.name),
    };
    finish(
        action,
        changes,
        Verify { passed, checks: 1 },
        what,
        Some(Undo::Icon {
            kind,
            id: plan.id,
            from: plan.from,
        }),
    )
    .of(format!("Icon of {}", plan.name))
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;
