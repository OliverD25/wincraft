//! "Answer from the card": a chat's question (AskUserQuestion) or a
//! permission it waits for is held by WinCraft's Claude Code hook
//! (`core::claude_hold`) while the user answers it on ClaudeDeck's card or
//! in the Waits for you tab, for up to "Hold a question on the card"
//! seconds. Then it goes to the app as before. Nothing is ever answered
//! without the user's click or key (Principle 1).

use serde_json::Value;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_NOREPEAT, MOD_WIN};

use crate::core::traits::{Hotkey, HotkeyAction, PaletteCommand, Risk};

pub const KEY: &str = "answer_from_card";
pub const LABEL: &str = "Answer from the card";
pub const HELP: &str = "A question or an approval from a chat on this PC waits on the card, so you can answer it there or in Waits for you without opening the chat. After the hold time it goes to the chat as before. Needs Notify when a chat needs you and the Claude Code hook.";
pub const HOLD_KEY: &str = "hold_seconds";
pub const HOLD_LABEL: &str = "Hold a question on the card (seconds)";
pub const HOLD_HELP: &str = "How long a question or an approval waits on the card before it goes to the chat. A longer time needs Connect to Claude Code again.";
pub const DEFAULT_HOLD_S: u64 = 120;
pub const MIN_HOLD_S: u64 = 10;
pub const MAX_HOLD_S: u64 = 600;

pub const COMMAND: &str = "ClaudeDeck: Answer on the card";
pub const ACTION: u32 = 6;
pub const COMMAND_ID: u32 = 7;

/// The hotkey that gives the card the keyboard. `Win+Alt+U` was "Free" in
/// `wincraft.exe --hotkey-verdict` on 2026-12-15.
pub fn hotkey() -> HotkeyAction {
    HotkeyAction {
        id: ACTION,
        name: "answer_on_card",
        label: COMMAND,
        default: Hotkey {
            modifiers: MOD_NOREPEAT | MOD_WIN | MOD_ALT,
            vk: u32::from(b'U'),
        },
    }
}

pub fn command() -> PaletteCommand {
    PaletteCommand {
        id: COMMAND_ID,
        name: "answer-on-card",
        risk: Risk::Medium,
        label: COMMAND,
        hint: "The keyboard goes to the question or approval on the card",
        words: "answer question approval reply keyboard card",
        confirm: "",
        list: false,
        toggle: None,
    }
}

/// The saved hold time, rounded and kept between the smallest and the
/// largest; a missing or broken value is the default.
pub fn read_hold(settings: &Value) -> u64 {
    settings
        .get(HOLD_KEY)
        .and_then(Value::as_f64)
        .filter(|secs| secs.is_finite())
        .map_or(DEFAULT_HOLD_S, |secs| {
            (secs.round().max(0.0) as u64).clamp(MIN_HOLD_S, MAX_HOLD_S)
        })
}

pub mod approval;
pub mod form;
pub mod held;
mod risky;

/// Whether the card and the tab offer "Answer in the app": it lets the
/// question go to the app and opens the chat. Needed because the Claude
/// app greys a held question out until the hook ends (tested 2026-12-15).
pub const IN_APP_BUTTON: bool = true;
pub const IN_APP: &str = "Answer in the app";
pub mod card;
pub mod panel;
pub mod tab;
pub mod window;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hold_time_is_read_rounded_and_kept_in_range() {
        assert_eq!(read_hold(&serde_json::json!({})), DEFAULT_HOLD_S);
        assert_eq!(read_hold(&serde_json::json!({ HOLD_KEY: 59.6 })), 60);
        assert_eq!(read_hold(&serde_json::json!({ HOLD_KEY: 1 })), MIN_HOLD_S);
        assert_eq!(
            read_hold(&serde_json::json!({ HOLD_KEY: 9999 })),
            MAX_HOLD_S
        );
        assert_eq!(
            read_hold(&serde_json::json!({ HOLD_KEY: "x" })),
            DEFAULT_HOLD_S
        );
    }
}
