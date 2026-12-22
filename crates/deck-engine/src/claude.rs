//! The adapter for Claude Code: how its files are read. Its name and its
//! formats stay inside this module.

/// The short name of this agent in a `ChatId`.
pub const AGENT: &str = "claude-code";

pub mod launches;
pub mod sessions;
pub mod transcript;
pub mod turns;
pub mod usage;
