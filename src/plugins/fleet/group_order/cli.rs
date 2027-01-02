//! `wincraft chats move <chat> <group> [first|last|before <chat>|after
//! <chat>]`: an agent's way to drag a chat to a place in a group of the
//! user's own, or out of it with `all`. It goes through the agent door like
//! `chats fold` (`subs::fold_cli`).

use serde::{Deserialize, Serialize};

use crate::core::app::app;

use super::super::edit;
use super::super::icons::cli::{with_saved, Known, Usage};
use super::super::order::{ALL_ID, ALL_NAME};
use super::super::store::Saved;
use super::super::tabs_door::called;
use super::{place, Home, Spot};

const EXAMPLE: &str = "for example: wincraft chats move local_abc Work first";

/// What the command asks for, as it goes through the door.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub group: String,
    /// "first", "last", "before" or "after"; empty for the end, or for the
    /// place the chat has in the group.
    #[serde(default)]
    pub place: String,
    /// The other chat of "before" and "after".
    #[serde(default)]
    pub beside: String,
}

/// What a change does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub from: Home,
    pub to: Home,
    /// The names of both groups.
    pub groups: (String, String),
}

/// The words after `wincraft chats move`: the chat and the group, each one
/// word or in quotes, then the place.
pub fn words(rest: &[String]) -> Result<(String, Ask), Usage> {
    let wrong = |what: &str| Err((what.to_string(), EXAMPLE.to_string()));
    let [who, group, place @ ..] = rest else {
        return wrong("the chat or the group is missing");
    };
    let ask = Ask {
        group: group.clone(),
        ..Ask::default()
    };
    let ask = match place {
        [] => ask,
        [word] if ["first", "last"].contains(&word.as_str()) => Ask {
            place: word.clone(),
            ..ask
        },
        [word, beside @ ..] if ["before", "after"].contains(&word.as_str()) => {
            if beside.is_empty() {
                return wrong("the other chat is missing");
            }
            Ask {
                place: word.clone(),
                beside: beside.join(" "),
                ..ask
            }
        }
        _ => {
            return wrong(
                "after the group comes first, last, before <chat> or after <chat>; put names with spaces in quotes",
            )
        }
    };
    Ok((who.clone(), ask))
}

/// The id and the name of a group, or of "All chats".
fn group(saved: &Saved, who: &str) -> Result<(String, String), Usage> {
    let who = who.trim().trim_matches('"');
    let of = |group: &super::super::store::Group| (group.id.clone(), group.name.clone());
    if let Some(own) = saved.groups.iter().find(|group| group.id == who) {
        return Ok(of(own));
    }
    let named = saved.groups.iter();
    let named = named.filter(|group| group.name.trim().eq_ignore_ascii_case(who));
    let named: Vec<_> = named.map(of).collect();
    match named.as_slice() {
        [one] => Ok(one.clone()),
        [] if [ALL_ID, &ALL_NAME.to_lowercase()].contains(&who.to_lowercase().as_str()) => {
            Ok((ALL_ID.to_string(), ALL_NAME.to_string()))
        }
        [] => {
            let names: Vec<&str> = saved.groups.iter().map(|own| own.name.as_str()).collect();
            let all = "all takes the chat out of its group";
            Err((
                format!("no group is called \"{who}\""),
                match names.is_empty() {
                    true => format!("the user has no groups; {all}"),
                    false => format!("the groups: {}; {all}", names.join(", ")),
                },
            ))
        }
        many => {
            let ids: Vec<&str> = many.iter().map(|(id, _)| id.as_str()).collect();
            Err((
                format!("{} groups are called \"{who}\"", many.len()),
                format!("use one of their ids: {}", ids.join(", ")),
            ))
        }
    }
}

/// The change the command asks for, worked out on `saved`.
pub fn plan(saved: &Saved, known: &[Known], who: &str, ask: &Ask) -> Result<Plan, Usage> {
    if !saved.own_order {
        return Err((
            app().list_words("Fleet has not read its chats yet"),
            app().list_words("try again in a minute; if it stays, open Fleet's window once"),
        ));
    }
    let chat = called(known, who)?;
    if chat.is_sub {
        return Err((
            format!(
                "\"{}\" is a sub-session: it stands under its main chat",
                chat.title
            ),
            "move its main chat; wincraft chats list says sub_of".to_string(),
        ));
    }
    let (to, to_name) = group(saved, &ask.group)?;
    let from = Home::of(saved, &chat.id);
    let mut after = saved.clone();
    if to == ALL_ID {
        if !ask.place.is_empty() {
            return Err((
                "a chat has no place of its own in All chats".to_string(),
                "the newest message is on top there; leave out the place".to_string(),
            ));
        }
        edit::move_to(&mut after, &chat.id, ALL_ID);
    } else if ask.place.is_empty() {
        edit::move_to(&mut after, &chat.id, &to);
    } else {
        let spot = spot(saved, known, (&to, &to_name), ask)?;
        place(&mut after, &chat.id, &to, &spot);
    }
    let was = saved.groups.iter().find(|own| own.id == from.group);
    Ok(Plan {
        to: Home::of(&after, &chat.id),
        groups: (was.map_or(ALL_NAME, |own| &own.name).to_string(), to_name),
        from,
        id: chat.id,
        name: chat.title,
    })
}

fn spot(
    saved: &Saved,
    known: &[Known],
    (group, name): (&str, &str),
    ask: &Ask,
) -> Result<Spot, Usage> {
    let beside = || {
        let other = called(known, &ask.beside)?;
        if edit::group_of(saved, &other.id) == group {
            return Ok(other.id);
        }
        Err((
            format!("\"{}\" is not in the group {name}", other.title),
            "name a main chat of that group; wincraft chats list shows them".to_string(),
        ))
    };
    match ask.place.as_str() {
        "first" => Ok(Spot::First),
        "last" => Ok(Spot::End),
        "before" => Ok(Spot::Before(beside()?)),
        "after" => Ok(Spot::After(beside()?)),
        other => Err((
            format!("\"{other}\" is not first, last, before or after"),
            EXAMPLE.to_string(),
        )),
    }
}

/// The door's plan.
pub fn door_plan(who: &str, ask: &Ask) -> Result<Plan, Usage> {
    with_saved(false, |saved, known| plan(saved, known, who, ask)).unwrap_or_else(|| {
        Err((
            app().list_words("Fleet's list could not be read"),
            "the WinCraft log says why".to_string(),
        ))
    })
}

/// The door's change; false when the list could not be written. Undo gives
/// the place that was there.
pub fn door_set(id: &str, home: &Home) -> bool {
    with_saved(true, |saved, _| home.restore(saved, id)) == Some(true)
}

/// The door's read-back, to verify a change.
pub fn door_read(id: &str) -> Option<Home> {
    with_saved(false, |saved, _| Home::of(saved, id))
}
