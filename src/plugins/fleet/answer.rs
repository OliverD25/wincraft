//! "Answer from the card": a chat's question (AskUserQuestion) or a
//! permission it waits for is held by WinCraft's Claude Code hook
//! (`core::claude_hold`) while the user answers it on Fleet's card or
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
pub const UNTIL_KEY: &str = "hold_until_answered";
pub const UNTIL_LABEL: &str = "Hold until I answer";
pub const UNTIL_HELP: &str = "A question or an approval stays on the card until you answer it or close the card, and the chat waits all that time. WinCraft holds a question for at most one hour, so after an hour it goes to the chat. WinCraft does not hold while you are away from the PC (locked, or no input for 2 minutes), so the question shows in the Claude app. Needs Connect to Claude Code again.";
/// The hold "Hold until I answer" asks for: the longest WinCraft's hook
/// takes (`claude_hold::reply_code` stops at an hour).
pub const UNTIL_ANSWER_S: u64 = 3600;
pub const MIN_HOLD_S: u64 = 10;
pub const MAX_HOLD_S: u64 = 600;

pub const WIDTH_KEY: &str = "answer_width";
pub const WIDTH_LABEL: &str = "Answer card width";
pub const WIDTH_HELP: &str = "How wide the answer card is, in pixels at 100% display scale.";
pub const DEFAULT_WIDTH: u32 = 720;
pub const MIN_WIDTH: u32 = 480;
pub const MAX_WIDTH: u32 = 1400;
pub const TEXT_KEY: &str = "answer_text";
pub const TEXT_LABEL: &str = "Answer card text size";
pub const TEXT_HELP: &str =
    "The size of the text on the answer card. The rest of the card grows with it.";
pub const DEFAULT_TEXT: u32 = 15;
pub const MIN_TEXT: u32 = 12;
pub const MAX_TEXT: u32 = 24;

pub const COMMAND: &str = "Fleet: Answer on the card";
pub const ACTION: u32 = 6;
pub const COMMAND_ID: u32 = 7;

/// The hotkey that gives the card the keyboard: three keys for one hand.
/// The user's choice on 2026-12-26; before, it was `Win+Alt+U`. "Free" in
/// `wincraft.exe --hotkey-verdict` on that day.
pub fn hotkey() -> HotkeyAction {
    HotkeyAction {
        id: ACTION,
        name: "answer_on_card",
        label: COMMAND,
        default: Hotkey {
            modifiers: MOD_NOREPEAT | MOD_WIN | MOD_ALT,
            vk: u32::from(b'Z'),
        },
    }
}

pub fn command() -> PaletteCommand {
    PaletteCommand {
        id: COMMAND_ID,
        name: "answer-on-card",
        risk: Risk::Medium,
        label: COMMAND,
        hint: "The keyboard goes to the card. With no card: what waits for you",
        words: "answer question approval reply keyboard card",
        confirm: "",
        list: false,
        toggle: None,
    }
}

/// The saved hold time, rounded and kept between the smallest and the
/// largest; a missing or broken value is the default. "Hold until I
/// answer" holds for `UNTIL_ANSWER_S` instead.
pub fn read_hold(settings: &Value) -> u64 {
    if settings.get(UNTIL_KEY).and_then(Value::as_bool) == Some(true) {
        return UNTIL_ANSWER_S;
    }
    settings
        .get(HOLD_KEY)
        .and_then(Value::as_f64)
        .filter(|secs| secs.is_finite())
        .map_or(DEFAULT_HOLD_S, |secs| {
            (secs.round().max(0.0) as u64).clamp(MIN_HOLD_S, MAX_HOLD_S)
        })
}

/// A saved whole number, kept between `min` and `max`; a missing or
/// broken value is `default`.
fn read_clamped(settings: &Value, key: &str, default: u32, min: u32, max: u32) -> u32 {
    settings
        .get(key)
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .map_or(default, |value| {
            (value.round().max(0.0) as u32).clamp(min, max)
        })
}

/// The answer card's width and text size.
pub fn read_look(settings: &Value) -> card::Look {
    card::Look {
        width: read_clamped(settings, WIDTH_KEY, DEFAULT_WIDTH, MIN_WIDTH, MAX_WIDTH),
        text: read_clamped(settings, TEXT_KEY, DEFAULT_TEXT, MIN_TEXT, MAX_TEXT),
    }
}

pub use deck_engine::card::approval;
pub mod form;
pub mod held;

/// Whether the card and the tab offer "Answer in the app": it lets the
/// question go to the app and opens the chat. Needed because the Claude
/// app greys a held question out until the hook ends (tested 2026-12-15).
pub const IN_APP_BUTTON: bool = true;

/// Where the chat of a held question runs, as the card names it.
pub fn place(held: &held::Held) -> &'static str {
    match &held.chat {
        Some(chat) if crate::core::agents::in_terminal(chat) => "the terminal",
        _ => "the app",
    }
}

pub fn in_app(place: &str) -> String {
    format!("Answer in {place}")
}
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

    #[test]
    fn hold_until_i_answer_holds_for_the_longest_time_the_hook_takes() {
        let until = serde_json::json!({ UNTIL_KEY: true, HOLD_KEY: 30 });
        assert_eq!(read_hold(&until), UNTIL_ANSWER_S);
        assert_eq!(
            crate::core::claude_hold::secs_from(
                crate::core::claude_hold::reply_code(UNTIL_ANSWER_S) as usize
            ),
            UNTIL_ANSWER_S,
            "the hook gets the whole hour"
        );
        let off = serde_json::json!({ UNTIL_KEY: false, HOLD_KEY: 30 });
        assert_eq!(read_hold(&off), 30, "off: the seconds count");
    }

    #[test]
    fn the_card_size_is_read_rounded_and_kept_in_range() {
        let look = |value: Value| read_look(&value);
        assert_eq!(look(serde_json::json!({})), card::Look::default());
        let wide = look(serde_json::json!({ WIDTH_KEY: 900.4, TEXT_KEY: 18.6 }));
        assert_eq!((wide.width, wide.text), (900, 19));
        let low = look(serde_json::json!({ WIDTH_KEY: 10, TEXT_KEY: 1 }));
        assert_eq!((low.width, low.text), (MIN_WIDTH, MIN_TEXT));
        let high = look(serde_json::json!({ WIDTH_KEY: 99999, TEXT_KEY: 99 }));
        assert_eq!((high.width, high.text), (MAX_WIDTH, MAX_TEXT));
        let bad = look(serde_json::json!({ WIDTH_KEY: "x", TEXT_KEY: null }));
        assert_eq!(bad, card::Look::default());
    }
}
