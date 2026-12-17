//! The door's Quick access pins: list, put and remove. QuickJump owns the
//! pins; the door reads what each place holds and asks QuickJump through
//! `core::quick_pins`, the same link ClaudeDeck's menu uses, so a put
//! follows the rules of Put at number and Put at letter: one place per
//! window, and a letter another pin held unpins that pin, with QuickJump's
//! notice that names both and has Undo.

use super::*;
use crate::core::quick_pins::{self, Ask, Held, SLOTS};

const OFF: &str = "QuickJump is off";
const ON_HINT: &str = "wincraft plugin on quick_jump, then try again";
const PLACE_HINT: &str = "a place is 1 to 9, 0, or a letter A to Z";

/// What `pins put` names: a pin by its place, a chat by its id, or an
/// open window by its handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Who {
    Place(usize),
    Chat(String),
    Window(isize),
}

/// A place key is read first, so "3" is the pin at 3, never window 3.
pub(super) fn who(text: &str) -> Option<Who> {
    let text = text.trim().trim_matches('"');
    if let Some(slot) = quick_pins::slot_of_key(text) {
        return Some(Who::Place(slot));
    }
    if text.starts_with("local_") {
        return Some(Who::Chat(text.to_string()));
    }
    let window = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => isize::from_str_radix(hex, 16).ok(),
        None => text.parse::<isize>().ok(),
    }?;
    (window > 0).then_some(Who::Window(window))
}

fn key(slot: usize) -> String {
    quick_pins::key_of_slot(slot).to_string()
}

fn kind(slot: usize) -> &'static str {
    if quick_pins::is_letter(slot) {
        "letter"
    } else {
        "number"
    }
}

fn window_text(window: isize) -> String {
    format!("0x{window:X}")
}

pub(super) fn row(held: &Held) -> Value {
    json!({
        "place": key(held.slot),
        "kind": kind(held.slot),
        "name": held.name,
        "chat": held.session,
        "window": held.window.map(window_text),
    })
}

fn off(action: &str) -> Outcome {
    Outcome::reply(agent_door::failed(action, OFF, ON_HINT))
}

pub(super) fn pins_list(target: &dyn Target) -> Outcome {
    let action = "pins.list";
    let Some(held) = target.pins() else {
        return off(action);
    };
    let rows: Vec<Value> = held.iter().map(row).collect();
    Outcome::reply(agent_door::ok(action, json!({ "pins": rows })))
}

/// The same pin after a change: by its chat, its window, or its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Chat(String),
    Window(isize),
    Held(Held),
}

impl Mark {
    fn is(&self, held: &Held) -> bool {
        match self {
            Mark::Chat(id) => held.session.as_deref() == Some(id),
            Mark::Window(window) => held.window == Some(*window),
            Mark::Held(was) => held.name == was.name && held.session == was.session,
        }
    }
}

/// What a put asks QuickJump, and what the reply lists.
#[derive(Debug, PartialEq)]
pub(super) struct Plan {
    /// None: the pin is at the place already.
    pub ask: Option<Ask>,
    pub name: String,
    pub mark: Mark,
    pub changes: Vec<Change>,
}

/// Works out a put of `what` at place `to` against what QuickJump holds
/// now. `title` names a chat by its id. Err is (message, hint).
pub(super) fn plan(
    held: &[Held],
    what: &str,
    to: usize,
    title: impl Fn(&str) -> Option<String>,
) -> Result<Plan, (String, String)> {
    let who = who(what).ok_or_else(|| {
        (
            format!("\"{}\" names no pin, chat or window", what.trim()),
            "use a place (3 or C), a chat id (local_...) or a window handle (0x1A2B); wincraft pins list shows them".to_string(),
        )
    })?;
    let at = |slot: usize| held.iter().find(|held| held.slot == slot);
    let from = match &who {
        Who::Place(slot) => Some(at(*slot).ok_or_else(|| {
            (
                format!("nothing is at {}", key(*slot)),
                "wincraft pins list shows the places that hold a pin".to_string(),
            )
        })?),
        Who::Chat(id) => held.iter().find(|held| held.session.as_deref() == Some(id)),
        Who::Window(window) => held.iter().find(|held| held.window == Some(*window)),
    };
    let (name, mark) = match (&who, from) {
        (_, Some(held)) => (held.name.clone(), Mark::Held(held.clone())),
        (Who::Chat(id), None) => {
            let name = title(id).ok_or_else(|| {
                (
                    format!("no chat \"{id}\" is known to WinCraft now"),
                    "ClaudeDeck must be on to give a chat a place; or pin its window by its handle"
                        .to_string(),
                )
            })?;
            (name, Mark::Chat(id.clone()))
        }
        (Who::Window(window), None) => (window_text(*window), Mark::Window(*window)),
        (Who::Place(_), None) => unreachable!("a place with no pin was refused above"),
    };
    let from_slot = from.map(|held| held.slot);
    if from_slot == Some(to) {
        return Ok(Plan {
            ask: None,
            name,
            mark,
            changes: Vec::new(),
        });
    }
    let has_number = from_slot.is_some_and(|slot| slot < SLOTS);
    if to < SLOTS && !has_number && quick_pins::numbers_held(held) >= SLOTS {
        return Err((
            "all ten numbers are taken".to_string(),
            format!(
                "remove one first with wincraft pins remove <number>, or put it at a letter: wincraft pins put {} A",
                what.trim()
            ),
        ));
    }
    let mut changes = vec![Change::new(
        "pin",
        &name,
        "place",
        from_slot.map_or(Value::Null, |slot| json!(key(slot))),
        json!(key(to)),
    )];
    if let Some(other) = at(to).filter(|_| quick_pins::is_letter(to)) {
        // A letter has room for one: what held it is unpinned.
        changes.push(Change::new(
            "pin",
            &other.name,
            "place",
            json!(key(to)),
            Value::Null,
        ));
    }
    let ask = match (from_slot, &who) {
        (Some(from), _) => Ask::Move { from, to },
        (None, Who::Chat(id)) => Ask::Put {
            session: id.clone(),
            name: name.clone(),
            window: None,
            at: Some(to),
        },
        (None, Who::Window(window)) => Ask::Window {
            window: *window,
            to,
        },
        (None, Who::Place(_)) => unreachable!("a place always has a pin here"),
    };
    Ok(Plan {
        ask: Some(ask),
        name,
        mark,
        changes,
    })
}

fn place_of(request: &Request, action: &str) -> Result<usize, Outcome> {
    request
        .value
        .as_ref()
        .and_then(Value::as_str)
        .and_then(quick_pins::slot_of_key)
        .ok_or_else(|| {
            Outcome::reply(agent_door::failed(
                action,
                "the place is missing or wrong",
                PLACE_HINT,
            ))
        })
}

pub(super) fn pins_put(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "pins.put";
    let Some(held) = target.pins() else {
        return off(action);
    };
    let to = match place_of(request, action) {
        Ok(to) => to,
        Err(outcome) => return outcome,
    };
    let plan = match plan(&held, &request.target, to, |id| target.chat_title(id)) {
        Ok(plan) => plan,
        Err((message, hint)) => {
            return Outcome::reply(agent_door::failed(action, &message, &hint));
        }
    };
    let Some(ask) = plan.ask else {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    };
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &plan.changes, None));
    }
    target.ask_pins(ask);
    let now = target.pins().unwrap_or_default();
    let passed = now.iter().any(|held| held.slot == to && plan.mark.is(held));
    finish(
        action,
        plan.changes,
        Verify { passed, checks: 1 },
        format!("put {} at Quick access {} {}", plan.name, kind(to), key(to)),
        None,
    )
}

pub(super) fn pins_remove(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "pins.remove";
    let Some(held) = target.pins() else {
        return off(action);
    };
    let Some(at) = quick_pins::slot_of_key(&request.target) else {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("\"{}\" is not a place", request.target.trim()),
            PLACE_HINT,
        ));
    };
    let Some(was) = held.iter().find(|held| held.slot == at).cloned() else {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    };
    let changes = vec![Change::new(
        "pin",
        &was.name,
        "place",
        json!(key(at)),
        Value::Null,
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    target.ask_pins(Ask::Clear { at });
    let mark = Mark::Held(was.clone());
    let passed = target
        .pins()
        .is_some_and(|now| !now.iter().any(|held| held.slot == at && mark.is(held)));
    finish(
        action,
        changes,
        Verify { passed, checks: 1 },
        format!(
            "unpinned {} from Quick access {} {}",
            was.name,
            kind(at),
            key(at)
        ),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(rows: &[(usize, &str, Option<&str>, Option<isize>)]) -> Vec<Held> {
        rows.iter()
            .map(|(slot, name, session, window)| Held {
                slot: *slot,
                name: name.to_string(),
                session: session.map(str::to_string),
                window: *window,
            })
            .collect()
    }

    fn no_title(_: &str) -> Option<String> {
        None
    }

    const C: usize = SLOTS + 2;

    #[test]
    fn a_target_is_a_place_a_chat_or_a_window_handle() {
        assert_eq!(who("3"), Some(Who::Place(2)));
        assert_eq!(who("c"), Some(Who::Place(C)));
        assert_eq!(who("local_ab"), Some(Who::Chat("local_ab".into())));
        assert_eq!(who("0x1A2B"), Some(Who::Window(0x1A2B)));
        assert_eq!(who("6699"), Some(Who::Window(6699)));
        for bad in ["", "notepad", "0x", "-5", "0x0"] {
            assert_eq!(who(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_list_names_each_place_with_its_key_kind_chat_and_window() {
        let list = held(&[
            (9, "Notepad", None, Some(0x2A)),
            (C, "Chat", Some("local_a"), None),
        ]);
        assert_eq!(
            row(&list[0]),
            json!({"place": "0", "kind": "number", "name": "Notepad", "chat": null, "window": "0x2A"})
        );
        assert_eq!(row(&list[1])["place"], "C");
        assert_eq!(row(&list[1])["kind"], "letter");
        assert_eq!(row(&list[1])["chat"], "local_a");
    }

    #[test]
    fn a_pin_named_by_its_place_moves_and_a_held_letter_unpins_its_holder() {
        let list = held(&[(0, "Mail", None, None), (C, "Notes", None, None)]);
        let plan = plan(&list, "1", C, no_title).unwrap();
        assert_eq!(plan.ask, Some(Ask::Move { from: 0, to: C }));
        assert_eq!(plan.changes.len(), 2, "the move and the unpinned holder");
        assert_eq!(plan.changes[1].id, "Notes");
        assert_eq!(plan.changes[1].to, Value::Null);
    }

    #[test]
    fn a_new_chat_takes_its_title_and_an_unknown_chat_is_refused() {
        let plan = plan(&[], "local_x", 3, |_| Some("Rust Master".into())).unwrap();
        assert_eq!(
            plan.ask,
            Some(Ask::Put {
                session: "local_x".into(),
                name: "Rust Master".into(),
                window: None,
                at: Some(3),
            })
        );
        let (message, _) = super::plan(&[], "local_x", 3, no_title).unwrap_err();
        assert!(message.contains("local_x"), "{message}");
    }

    #[test]
    fn a_window_already_pinned_moves_and_a_new_one_is_pinned() {
        let list = held(&[(1, "Notepad", None, Some(77))]);
        assert_eq!(
            plan(&list, "77", C, no_title).unwrap().ask,
            Some(Ask::Move { from: 1, to: C })
        );
        assert_eq!(
            plan(&list, "0x63", C, no_title).unwrap().ask,
            Some(Ask::Window {
                window: 0x63,
                to: C
            })
        );
    }

    #[test]
    fn the_same_place_changes_nothing_and_full_numbers_take_no_new_pin() {
        let list = held(&[(2, "Mail", None, Some(5))]);
        let same = plan(&list, "0x5", 2, no_title).unwrap();
        assert_eq!(same.ask, None);
        assert!(same.changes.is_empty());
        let full: Vec<Held> = (0..SLOTS)
            .map(|slot| Held {
                slot,
                name: format!("app {slot}"),
                ..Held::default()
            })
            .collect();
        assert!(plan(&full, "0x63", 4, no_title).is_err());
        assert!(
            plan(&full, "0x63", C, no_title).is_ok(),
            "a letter has room"
        );
        assert!(
            plan(&full, "1", 4, no_title).is_ok(),
            "a number moves among numbers"
        );
    }

    #[test]
    fn an_empty_place_or_a_wrong_target_is_refused_with_a_hint() {
        let (message, hint) = plan(&[], "C", 0, no_title).unwrap_err();
        assert_eq!(message, "nothing is at C");
        assert!(hint.contains("pins list"));
        let (message, _) = plan(&[], "notepad", 0, no_title).unwrap_err();
        assert!(message.contains("names no pin"));
    }
}
