//! `wincraft favorites list`: Fleet's favorite chats in order, with
//! the Quick access digit each holds. It runs in the terminal's own process
//! and only reads files, so WinCraft need not be running.
//!
//! `wincraft favorites add|remove <chat>` and `favorites move <chat>
//! <number>`: work out the new order and send it through the agent door
//! as `setting set fleet.favorites`, so the running WinCraft saves it,
//! writes the audit line and shows its notice with Undo; `--dry-run` only
//! says what would change. `<chat>` is the chat's id or its name.

use serde_json::{json, Value};

use crate::core::agent_door::{self, client, Request};
use crate::core::agents::engine;
use crate::core::claude_sessions::now_ms;
use crate::core::config::{self, PluginConfig};
use crate::core::quick_pins;

use super::{add, move_to, read, remove, text, KEY, NUMBERED};

/// Which `wincraft favorites` word was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    List,
    Add,
    Remove,
    Move,
}

impl Verb {
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "list" => Some(Verb::List),
            "add" => Some(Verb::Add),
            "remove" => Some(Verb::Remove),
            "move" => Some(Verb::Move),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Verb::List => "list",
            Verb::Add => "add",
            Verb::Remove => "remove",
            Verb::Move => "move 1",
        }
    }

    pub fn action(self) -> &'static str {
        match self {
            Verb::List => "favorites.list",
            Verb::Add => "favorites.add",
            Verb::Remove => "favorites.remove",
            Verb::Move => "favorites.move",
        }
    }
}

/// The words after `wincraft favorites <verb>`: the chat (a name may have
/// spaces) and, for `move`, the new place at the end. Err is the usage
/// error: what is wrong and what to type.
pub fn words(
    verb: &str,
    rest: &[String],
) -> Result<(Verb, String, Option<usize>), (String, String)> {
    let verb = Verb::from_word(verb).unwrap_or(Verb::List);
    let mut rest = rest.to_vec();
    let to = match verb {
        Verb::Move => {
            let place = rest.pop().unwrap_or_default();
            Some(place.parse::<usize>().map_err(|_| {
                (
                    format!("\"{place}\" is not a place"),
                    "for example: wincraft favorites move local_abc 1".to_string(),
                )
            })?)
        }
        _ => None,
    };
    let chat = rest.join(" ");
    if verb != Verb::List && chat.trim().is_empty() {
        return Err((
            "the chat is missing".to_string(),
            format!("for example: wincraft favorites {} local_abc", verb.word()),
        ));
    }
    Ok((verb, chat, to))
}

/// A chat of this PC, as the command finds it by id or name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub id: String,
    pub title: String,
    /// A fork or a side chat: it hangs under another chat.
    pub fork: bool,
}

fn known_now() -> Vec<Known> {
    engine().read_now();
    engine()
        .find(|_| true, now_ms())
        .into_iter()
        .map(|known| Known {
            id: known.record.id.to_string(),
            fork: known.record.parent.is_some(),
            title: known.record.title,
        })
        .collect()
}

/// The name of the chat with this id; None for a text that is no chat's id.
/// It reads the files of every chat, so only a command's own process asks.
pub fn name_of(id: &str) -> Option<String> {
    let id = id.trim().trim_matches('"');
    if !id.starts_with("local_") {
        return None;
    }
    let known = known_now().into_iter().find(|chat| chat.id == id)?;
    Some(known.title)
}

fn saved() -> Vec<String> {
    read(&PluginConfig::load_in(&config::data_dir(), super::super::ID).settings)
}

fn title_of<'a>(known: &'a [Known], id: &str) -> &'a str {
    known
        .iter()
        .find(|chat| chat.id == id)
        .map_or("", |chat| chat.title.as_str())
}

/// The favorites as JSON: place, Quick access digit (none past the tenth),
/// id and name.
pub fn answer(list: &[String], known: &[Known]) -> Value {
    let rows: Vec<Value> = list
        .iter()
        .enumerate()
        .map(|(at, id)| {
            json!({
                "place": at + 1,
                "digit": (at < NUMBERED).then(|| quick_pins::digit_of_slot(at)),
                "id": id,
                "title": title_of(known, id),
            })
        })
        .collect();
    agent_door::ok(Verb::List.action(), json!({ "favorites": rows }))
}

pub fn list() -> Value {
    answer(&saved(), &known_now())
}

/// The chat `name` stands for: a favorite's or a chat's id, else the one
/// chat with that name (any case).
fn find(list: &[String], known: &[Known], name: &str, action: &str) -> Result<String, Value> {
    let name = name.trim().trim_matches('"');
    if list.iter().any(|id| id == name) || known.iter().any(|chat| chat.id == name) {
        return Ok(name.to_string());
    }
    let named: Vec<&Known> = known
        .iter()
        .filter(|chat| chat.title.trim().eq_ignore_ascii_case(name))
        .collect();
    match named.as_slice() {
        [one] => Ok(one.id.clone()),
        [] => Err(agent_door::failed(
            action,
            &format!("no chat on this PC is called \"{name}\""),
            "use the chat's id (local_...); wincraft favorites list shows the favorites",
        )),
        many => Err(agent_door::failed(
            action,
            &format!("{} chats are called \"{name}\"", many.len()),
            &format!(
                "use one of their ids: {}",
                many.iter()
                    .map(|chat| chat.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

/// The chat and the order after the change, or the reply that refuses it.
/// `to` is the place for `move`, from 1.
pub fn plan(
    verb: Verb,
    list: &[String],
    known: &[Known],
    chat: &str,
    to: Option<usize>,
) -> Result<(String, Vec<String>), Value> {
    let action = verb.action();
    let id = find(list, known, chat, action)?;
    let mut now = list.to_vec();
    let listed = list.contains(&id);
    match verb {
        Verb::List => {}
        Verb::Add => {
            if known.iter().any(|chat| chat.id == id && chat.fork) {
                return Err(agent_door::refused(
                    action,
                    "a fork cannot be a favorite",
                    "only a chat at the top of its family can be one; add the chat it came from",
                ));
            }
            if !known.iter().any(|chat| chat.id == id) {
                return Err(agent_door::failed(
                    action,
                    &format!("\"{id}\" is not a chat of the Claude app on this PC"),
                    "a server chat cannot be a favorite",
                ));
            }
            add(&mut now, &id);
        }
        Verb::Remove | Verb::Move if !listed => {
            return Err(agent_door::failed(
                action,
                &format!("\"{id}\" is not a favorite"),
                "wincraft favorites list shows the favorites",
            ));
        }
        Verb::Remove => {
            remove(&mut now, &id);
        }
        Verb::Move => {
            let place = to.filter(|place| *place >= 1).ok_or_else(|| {
                agent_door::failed(
                    action,
                    "the place must be 1 or more",
                    "wincraft favorites move <chat> 1 makes it the first",
                )
            })?;
            move_to(&mut now, &id, place - 1);
        }
    }
    Ok((id, now))
}

/// `wincraft favorites add|remove|move`.
pub fn change(verb: Verb, chat: &str, to: Option<usize>, dry_run: bool, actor: &str) -> Value {
    let list = saved();
    let known = known_now();
    let (id, now) = match plan(verb, &list, &known, chat, to) {
        Ok(done) => done,
        Err(reply) => return reply,
    };
    let mut reply = if now == list {
        agent_door::changed(verb.action(), dry_run, &[], None)
    } else {
        let request = Request {
            action: "setting.set".to_string(),
            target: format!("{}.{KEY}", super::super::ID),
            value: Some(json!(text(&now))),
            dry_run,
            actor: actor.to_string(),
            verdict: None,
            verdicts: Default::default(),
            chat_name: None,
            session: agent_door::own_session(),
        };
        client::send(&request).unwrap_or_else(|error| {
            agent_door::failed(&request.action, &error.message(), error.hint())
        })
    };
    if reply["ok"] == json!(true) {
        reply["action"] = json!(verb.action());
    }
    reply["target"] = json!(id);
    reply
}
