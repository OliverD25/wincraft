//! `wincraft chats fold <chat> list|right|both` and `chats unfold`: an
//! agent's way to the arrow before a chat and above its sub-sessions at the
//! right (`fold`). It goes through the agent door like `chats sub` (`cli`).

use deck_engine::list::folded::Folds;

use super::super::icons::cli::{known_from_sessions, live, with_saved, Known, Usage};
use super::super::store::Saved;
use super::super::tabs_door::called;
use crate::core::app::app;

const EXAMPLE: &str = "for example: wincraft chats fold local_abc list";

/// What a change does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub from: Folds,
    pub to: Folds,
}

/// The words after `wincraft chats fold`: the chat (a name may have spaces),
/// then the side.
pub fn words(rest: &[String]) -> Result<(String, String), Usage> {
    let Some((side, who)) = rest.split_last().filter(|(_, who)| !who.is_empty()) else {
        let what = "the chat, or list, right or both, is missing";
        return Err((what.to_string(), EXAMPLE.to_string()));
    };
    let side = side.trim().to_lowercase();
    sides(&side)?;
    Ok((who.join(" "), side))
}

/// Whether the word means the list, and whether it means the right.
fn sides(word: &str) -> Result<(bool, bool), Usage> {
    match word {
        "list" => Ok((true, false)),
        "right" => Ok((false, true)),
        "both" => Ok((true, true)),
        _ => Err((
            format!("\"{word}\" is not list, right or both"),
            EXAMPLE.to_string(),
        )),
    }
}

/// The change the command asks for, worked out on `saved`. `mains` are the
/// chats that have sub-sessions, `known` all of them.
pub fn plan(
    saved: &Saved,
    (known, mains): (&[Known], &[Known]),
    who: &str,
    (side, folded): (&str, bool),
) -> Result<Plan, Usage> {
    let (list, right) = sides(side)?;
    let chat = called(mains, who).or_else(|wrong| {
        // One of this name that has none is another mistake than no such chat.
        let other = called(known, who).map_err(|_| wrong)?;
        Err((
            format!("\"{}\" has no sub-sessions to fold", other.title),
            "only a chat with sub-sessions has the arrow; wincraft chats list says sub_of"
                .to_string(),
        ))
    })?;
    let from = Folds::of(saved, &chat.id);
    Ok(Plan {
        to: Folds {
            list: if list { folded } else { from.list },
            right: if right { folded } else { from.right },
        },
        from,
        id: chat.id,
        name: chat.title,
    })
}

/// The chats that have sub-sessions, as the window has them, also a missing
/// one that stands in the list for its sub-sessions. Before the window read
/// the chats nobody can tell which have some, and then it is every main chat.
fn mains() -> Vec<Known> {
    let of = |id: &str, title: &str| Known {
        id: id.to_string(),
        title: if title.is_empty() { id } else { title }.to_string(),
        is_sub: false,
        under_a_row: false,
    };
    if let Some(state) = live() {
        if let Ok(state) = state.lock() {
            if !state.cache.blocks.is_empty() {
                let blocks = state.cache.blocks.values();
                return blocks.map(|block| of(&block.main, &block.name)).collect();
            }
        }
    }
    let mut known = known_from_sessions();
    known.retain(|chat| !chat.is_sub);
    known
}

/// The door's plan.
pub fn door_plan(who: &str, side: &str, folded: bool) -> Result<Plan, Usage> {
    let mains = mains();
    let plan = with_saved(false, |saved, known| {
        plan(saved, (known, &mains), who, (side, folded))
    });
    plan.unwrap_or_else(|| {
        Err((
            app().list_words("Fleet's list could not be read"),
            "the WinCraft log says why".to_string(),
        ))
    })
}

/// The door's change; false when the list could not be written. Undo gives
/// the folds that were there.
pub fn door_set(id: &str, folds: Folds) -> bool {
    with_saved(true, |saved, _| folds.save(saved, id)).is_some()
}

/// The door's read-back, to verify a change.
pub fn door_read(id: &str) -> Option<Folds> {
    with_saved(false, |saved, _| Folds::of(saved, id))
}
