//! `wincraft chats sub <chat> show|hide|auto`: an agent's way to the eye and
//! the menu of a sub-session. It goes through the agent door like
//! `chats icon` (`icons::cli`): the running app changes the list its window
//! shows, writes the audit line and shows a notice with Undo.

use deck_engine::list::subs::{choice, choose, Choice};

use crate::core::app::app;

use super::super::icons::cli::{with_saved, Known, Usage};
use super::super::store::Saved;
use super::super::tabs_door::called;

const EXAMPLE: &str = "for example: wincraft chats sub local_abc hide";

/// What a change does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub from: Choice,
    pub to: Choice,
    /// The name it is marked "Always keep" with, for Undo: Automatic takes
    /// the mark away.
    pub kept: Option<String>,
}

/// The words after `wincraft chats sub`: the chat (a name may have spaces),
/// then what is wanted.
pub fn words(rest: &[String]) -> Result<(String, String), Usage> {
    let Some((wanted, who)) = rest.split_last().filter(|(_, who)| !who.is_empty()) else {
        let what = "the chat, or show, hide or auto, is missing";
        return Err((what.to_string(), EXAMPLE.to_string()));
    };
    Ok((who.join(" "), wanted_of(wanted)?.word().to_string()))
}

fn wanted_of(word: &str) -> Result<Choice, Usage> {
    let wanted = Choice::of_word(&word.trim().to_lowercase());
    wanted.ok_or_else(|| {
        (
            format!("\"{word}\" is not show, hide or auto"),
            EXAMPLE.to_string(),
        )
    })
}

/// The change the command asks for, worked out on `saved`.
pub fn plan(saved: &Saved, known: &[Known], who: &str, wanted: &str) -> Result<Plan, Usage> {
    let to = wanted_of(wanted)?;
    let chat = called(known, who)?;
    if !chat.is_sub {
        return Err((
            format!("\"{}\" is not a sub-session", chat.title),
            "only a chat that another chat started, or a fork, has a line of this kind".to_string(),
        ));
    }
    Ok(Plan {
        from: choice(saved, &chat.id),
        kept: saved.kept.get(&chat.id).cloned(),
        id: chat.id,
        name: chat.title,
        to,
    })
}

/// The door's plan.
pub fn door_plan(who: &str, wanted: &str) -> Result<Plan, Usage> {
    with_saved(false, |saved, known| plan(saved, known, who, wanted)).unwrap_or_else(|| {
        Err((
            app().list_words("Fleet's list could not be read"),
            "the WinCraft log says why".to_string(),
        ))
    })
}

/// The door's change; false when the list could not be written. Undo gives
/// `kept`, the mark that was there.
pub fn door_set(id: &str, wanted: Choice, kept: Option<&str>) -> bool {
    with_saved(true, |saved, _| put(saved, id, wanted, kept)).is_some()
}

pub fn put(saved: &mut Saved, id: &str, wanted: Choice, kept: Option<&str>) {
    choose(saved, id, wanted);
    if let Some(name) = kept {
        saved.kept.insert(id.to_string(), name.to_string());
    }
}

/// The door's read-back, to verify a change.
pub fn door_read(id: &str) -> Option<Choice> {
    with_saved(false, |saved, _| choice(saved, id))
}
