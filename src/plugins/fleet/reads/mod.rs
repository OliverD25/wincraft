//! What Fleet's window shows, for agents: `wincraft chats list`, `chats
//! show`, `inbox list`, `waits list`, `usage show`, `servers list` and `news
//! list`,
//! through the agent door. It answers on the UI thread, so it only copies
//! what the window read last: no file, no ssh, no waiting. It gives what a
//! person sees there and no more; the command lines of a server's processes
//! stay out, because they can hold secrets.

mod chats;
mod inbox;
mod servers;
mod tabs;

#[cfg(test)]
mod tests;

use deck_engine::time::now_ms;
use deck_engine::view::news::lines::short_text;
use serde_json::{json, Value};

use super::icons::cli::{live, Usage};
use super::window::DeckUi;
use crate::core::app::app;

/// One question of an agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// The most rows, when the agent names a number.
    Chats(Option<usize>),
    Chat(String),
    Waits,
    Usage,
    Servers,
    News(Option<usize>),
    Inbox(Option<usize>),
}

/// Rows stop here, so the answer stays well under the size that the door
/// carries (`agent_door::MAX_BYTES`).
const MOST_BYTES: usize = 700 * 1024;
/// A line of text, as a row has room for.
const LINE: usize = 300;
/// The whole text of one chat.
const WHOLE: usize = 4_000;

pub fn door(read: &Read) -> Result<Value, Usage> {
    let state = live().ok_or_else(not_read)?;
    let state = state.lock().map_err(|_| not_read())?;
    answer(&state, read, now_ms())
}

fn not_read() -> Usage {
    (
        app().list_words("Fleet has not read the chats yet"),
        app().list_words("open Fleet's window once, or wait a few seconds after a start"),
    )
}

pub(super) fn answer(state: &DeckUi, read: &Read, now: u64) -> Result<Value, Usage> {
    let built = state.built.ok_or_else(not_read)?;
    let mut data = match read {
        Read::Chats(limit) => chats::list(state, *limit, now),
        Read::Chat(who) => chats::show(state, who, now)?,
        Read::Waits => tabs::waits(state, now),
        Read::Usage => tabs::usage(state)?,
        Read::Servers => servers::list(state, now),
        Read::News(limit) => tabs::news(state, *limit, now),
        Read::Inbox(limit) => inbox::list(state, *limit, now),
    };
    data["read_seconds_ago"] = json!(built.elapsed().as_secs());
    Ok(data)
}

/// The first rows that fit, and how many are left out.
fn fit(rows: Vec<Value>, limit: Option<usize>, most: usize) -> (Vec<Value>, usize) {
    let all = rows.len();
    let mut bytes = 0;
    let fits = |row: &Value| {
        bytes += row.to_string().len() + 1;
        bytes <= most
    };
    let rows: Vec<Value> = rows
        .into_iter()
        .take(limit.unwrap_or(usize::MAX))
        .take_while(fits)
        .collect();
    let more = all - rows.len();
    (rows, more)
}

/// The text cut to `most` letters.
fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((at, _)) => format!("{}\u{2026}", &text[..at]),
        None => text.to_string(),
    }
}

/// The text on one line, as a row shows it.
fn line(text: &str) -> String {
    cut(&short_text(text), LINE)
}
