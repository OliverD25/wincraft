//! What the sub-sessions' lines and the page Sessions say. "Fleet" stands
//! for the list's name; WinCraft has another one.

use deck_engine::list::kin::{Came, Member};
use deck_engine::list::status::LAST;

use crate::core::app::app;

use super::super::model::Chat;

pub const PAGE: &str = "Sessions";
pub const PAGE_TIP: &str = "Sessions (Ctrl+3)";
pub const ADD: &str = "Add";
pub const ADD_TO: &str = "Add to Fleet";
pub const OPEN: &str = "Open";
pub const QUIET: &str = "quiet for 3 days or more";
pub const OUTSIDE: &str = "Not in Fleet";
pub const INSIDE: &str = "In Fleet";
pub const FOLDER: &str = "Same project folder, no link to this chat";
pub const MAIN: &str = "Main chat";
pub const ARCHIVED: &str = "Archived";
pub const HIDDEN: &str = "Hidden from the list";
pub const KEYS: &str = "Keys: \u{2191} \u{2193} pick a session \u{b7} A adds it to Fleet \u{b7} Enter opens it \u{b7} H hides it from the list";
pub const HIDE_TIP: &str =
    "It gets no line in the list until you show it again. Only Fleet remembers it: nothing is closed, archived or deleted.";
pub const SHOW_TIP: &str = "Puts it into the list, with its chat when that is not there.";
pub const ADD_TIP: &str = "Puts it into the list, with its chat, as Always keep does.";

pub fn own(words: &str) -> String {
    app().list_words(words)
}

pub fn forgotten(chats: usize) -> String {
    match chats {
        1 => "1 forgotten sub-session".to_string(),
        chats => format!("{chats} forgotten sub-sessions"),
    }
}

/// Whose family the page shows: the picked chat's own, or that of its main
/// chat.
fn whose(of_main: bool) -> &'static str {
    if of_main {
        "the main chat"
    } else {
        "this chat"
    }
}

pub fn outside_count(chats: usize, of_main: bool) -> String {
    let whose = whose(of_main);
    let were = if chats == 1 { "was" } else { "were" };
    format!("{chats} that {whose} started or that {were} forked from it")
}

pub fn folder_count(chats: usize) -> String {
    match chats {
        1 => "1 \u{b7} it may belong here".to_string(),
        chats => format!("{chats} \u{b7} they may belong here"),
    }
}

pub fn older(chats: usize) -> String {
    format!("{chats} older")
}

pub fn archived(chats: usize) -> String {
    format!("{chats} archived")
}

pub fn hidden(chats: usize) -> String {
    format!("{chats} hidden from the list")
}

/// The chat's text without the "Last:" before it.
pub fn text(chat: &Chat) -> Option<&str> {
    let text = chat.text.as_deref()?;
    Some(text.strip_prefix(LAST).unwrap_or(text))
}

/// "Started by this chat · The feed import works again."
pub fn about(member: &Member, of_main: bool, picked: bool) -> String {
    let came = match member.came {
        Came::Started if member.direct => format!("Started by {}", whose(of_main)),
        Came::Started => "Started by another chat".to_string(),
        Came::Forked => "Fork".to_string(),
        Came::Opened => "Opened by you".to_string(),
    };
    let this = picked.then_some("This chat");
    let parts = [this, Some(came.as_str()), text(&member.chat)];
    let parts: Vec<&str> = parts.into_iter().flatten().collect();
    parts.join(" \u{b7} ")
}
