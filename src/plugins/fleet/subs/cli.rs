//! `wincraft chats sub <chat> show|hide`: an agent's way to the eye and
//! the menu of a sub-session. It goes through the agent door like
//! `chats icon` (`icons::cli`): the running app changes the list its window
//! shows, writes the audit line and shows a notice with Undo.

use deck_engine::list::subs::{Choice, Marks};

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
    /// What is saved about it, before and after.
    pub from: Marks,
    pub to: Marks,
    /// Its main chat has a row, so it had a line unless it was hidden.
    pub under_a_row: bool,
}

impl Plan {
    /// How it stood in the list, in a word.
    pub fn was(&self) -> &'static str {
        match self.from.choice() {
            Choice::Show if !self.under_a_row => "not listed",
            choice => choice.word(),
        }
    }
}

/// The words after `wincraft chats sub`: the chat (a name may have spaces),
/// then what is wanted.
pub fn words(rest: &[String]) -> Result<(String, String), Usage> {
    let Some((wanted, who)) = rest.split_last().filter(|(_, who)| !who.is_empty()) else {
        let what = "the chat, or show or hide, is missing";
        return Err((what.to_string(), EXAMPLE.to_string()));
    };
    Ok((who.join(" "), wanted_of(wanted)?.word().to_string()))
}

fn wanted_of(word: &str) -> Result<Choice, Usage> {
    let wanted = Choice::of_word(&word.trim().to_lowercase());
    wanted.ok_or_else(|| {
        (
            format!("\"{word}\" is not show or hide"),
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
    let from = Marks::of(saved, &chat.id);
    Ok(Plan {
        to: from.chosen(to, chat.under_a_row),
        from,
        under_a_row: chat.under_a_row,
        id: chat.id,
        name: chat.title,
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
/// the marks that were there.
pub fn door_set(id: &str, marks: Marks) -> bool {
    with_saved(true, |saved, _| marks.save(saved, id)).is_some()
}

/// The door's read-back, to verify a change.
pub fn door_read(id: &str) -> Option<Marks> {
    with_saved(false, |saved, _| Marks::of(saved, id))
}
