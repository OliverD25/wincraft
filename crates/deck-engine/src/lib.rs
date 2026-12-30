//! The logic of the agent deck, apart from Windows: what a chat's files say
//! and what they add up to. This crate reads the files and tells what they
//! mean. The app says where the files are, lends a clock and a safe way to
//! write (`host::Host`), and draws.
//!
//! The one rule: no Windows code here, and no agent tool's name outside
//! that tool's adapter (`tests/neutral.rs` checks both). The tests run on
//! Windows and on Linux (`tools/engine-linux.ps1`).

#![forbid(unsafe_code)]

pub mod age;
pub mod agent;
pub mod card;
pub mod chats;
pub mod claude;
pub mod codex;
pub mod engine;
pub mod files;
pub mod fuzzy;
pub mod hold;
pub mod hook;
pub mod host;
pub mod json;
pub mod list;
pub mod snapshot;
pub mod spaces;
pub mod terminal;
#[cfg(test)]
mod test_folder;
pub mod time;
pub mod view;
pub mod workers;
