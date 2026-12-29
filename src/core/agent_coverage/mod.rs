//! Every action a person can do, and the command an agent does it with.
//! `wincraft coverage` prints the table; the tests keep it whole:
//!
//! - an action enum that is not in it does not compile (`enums::covered`),
//! - a label of docs/ui-map.md that nobody sorted fails (`tests`),
//! - a gap that is not in tools/agent-gaps.txt fails, and check.ps1 lets
//!   that file only get shorter.

mod chat_rows;
#[cfg(test)]
mod doc;
#[cfg(test)]
pub(crate) mod enums;
#[cfg(test)]
mod keys;
mod report;
mod rows;
#[cfg(test)]
mod tests;

pub use report::{run, text};

use crate::core::app::App;

/// Said once for every row. When the MCP server comes, a row's tool follows
/// from its verb, and this goes.
pub const MCP: &str = "no MCP server yet (stage A2)";

/// High-risk commands wait for the user's queue of stage A4.
const HIGH_RISK: &str = "high risk: waits for the owner queue of stage A4";
const MOVES_WINDOWS: &str = "moves the user's windows: waits for the owner queue of stage A4";
const SECRET: &str = "no Bitwarden secret goes to an agent";
const CONNECT: &str = "only the user connects an agent's tool; waits for stage A4";
const OWN_SWITCH: &str = "only the user opens or closes the agents' door";
const OWN_PROGRAM: &str = "only the user chooses the program the palette starts for typed commands";
const OWN_APPROVAL: &str = "an agent must not approve its own request; waits for stage A4";

/// The apps that have the action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apps {
    Both,
    WinCraft,
    Fleet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    /// A command of `agent_describe::VERBS`.
    Verb(&'static str),
    /// This verb does every action of one kind that the registry lists.
    /// `host::agent::parity` proves it for each, so they have one row.
    Registry(&'static str),
    /// Agents are kept out, for this reason.
    Closed(&'static str),
    Gap,
}

pub struct Row {
    /// Stable: tools/agent-gaps.txt and the tests use it.
    pub name: &'static str,
    pub what: &'static str,
    /// Where a person does it.
    pub place: &'static str,
    pub apps: Apps,
    pub door: Door,
}

pub struct Area {
    pub name: &'static str,
    pub rows: &'static [Row],
}

pub fn areas() -> impl Iterator<Item = &'static Area> {
    rows::AREAS.iter().chain(&chat_rows::AREAS)
}

/// The rows of one app, each with its area's name.
pub fn rows_of(app: &App) -> impl Iterator<Item = (&'static str, &'static Row)> {
    let fleet = app.only_plugin().is_some();
    areas()
        .flat_map(|area| area.rows.iter().map(|row| (area.name, row)))
        .filter(move |(_, row)| match row.apps {
            Apps::Both => true,
            Apps::WinCraft => !fleet,
            Apps::Fleet => fleet,
        })
}

const fn row(
    name: &'static str,
    what: &'static str,
    place: &'static str,
    apps: Apps,
    door: Door,
) -> Row {
    Row {
        name,
        what,
        place,
        apps,
        door,
    }
}
