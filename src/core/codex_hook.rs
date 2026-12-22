//! `wincraft.exe --codex-hook`: WinCraft's own Codex hook. Codex runs it for
//! the events the deck's "Connect to Codex" button adds to its
//! `config.toml`. It is the Claude Code hook (`claude_hook`) with another
//! agent: the same folder, the same messages to the running app.

use crate::core::{agents, claude_hook};

pub mod settings;

/// The flag that runs the hook.
pub const FLAG: &str = "--codex-hook";

/// The whole command. Quiet, and always exit code 0.
pub fn run() {
    claude_hook::run_for(agents::codex());
}
