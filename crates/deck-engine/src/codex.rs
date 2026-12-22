//! The adapter for Codex: how its files and its hook are read. Its name
//! and its formats stay inside this module.
//!
//! What it reads: `sessions/<y>/<m>/<d>/rollout-<time>-<id>.jsonl` and
//! `archived_sessions/`. The chat's id and its session id are the same.
//! OpenAI says the format may change, so an unknown line or a missing
//! field only means "not known".

/// The short name of this agent in a `ChatId`.
pub const AGENT: &str = "codex";

pub mod hook;
mod rollout;
mod tail;
mod tools;
