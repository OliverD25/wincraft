//! An approval on the card: what the chat wants to run, Allow once and
//! Deny. Never "always allow", and no permission rule is ever written.
//! A command that can delete or overwrite things is shown in red, and
//! Allow asks "Allow anyway?" once more.

use serde_json::Value;

use super::form::{Done, Focus, Key};
use crate::core::claude_hold::Reply;

/// The words of the first Allow click and of the second one.
pub const ALLOW: &str = "Allow once";
pub const ALLOW_ANYWAY: &str = "Allow anyway?";
pub const DENY: &str = "Deny";
/// The line under a risky command.
pub const RISKY_LINE: &str = "This command can delete or overwrite things.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub tool: String,
    /// The command, the file, or the input in short.
    pub command: String,
    pub risky: bool,
    /// Allow was clicked once on a risky command.
    pub confirming: bool,
    pub focus: Focus,
    pub in_app: bool,
}

/// The most characters of an input shown when it is not a command.
const MOST_INPUT_CHARS: usize = 400;

/// What a tool's input means to the user: a shell command, a file, or the
/// input itself.
pub fn command_of(tool: &str, input: &Value) -> String {
    for key in ["command", "file_path", "notebook_path", "path", "url"] {
        if let Some(text) = input.get(key).and_then(Value::as_str) {
            return text.trim().to_string();
        }
    }
    if input.is_null() {
        return tool.to_string();
    }
    let text = input.to_string();
    if text.chars().count() > MOST_INPUT_CHARS {
        let cut: String = text.chars().take(MOST_INPUT_CHARS).collect();
        format!("{cut}\u{2026}")
    } else {
        text
    }
}

impl Approval {
    pub fn new(tool: &str, input: &Value, in_app: bool) -> Self {
        let command = command_of(tool, input);
        let shell = matches!(tool, "Bash" | "PowerShell") || input.get("command").is_some();
        Self {
            tool: tool.to_string(),
            risky: shell && super::risky::risky(&command),
            command,
            confirming: false,
            focus: Focus::None,
            in_app,
        }
    }

    pub fn allow_label(&self) -> &'static str {
        if self.confirming {
            ALLOW_ANYWAY
        } else {
            ALLOW
        }
    }

    pub fn click_allow(&mut self) -> Done {
        self.focus = Focus::Allow;
        if self.risky && !self.confirming {
            self.confirming = true;
            return Done::Nothing;
        }
        Done::Reply(Reply::Allow)
    }

    pub fn click_deny(&mut self) -> Done {
        Done::Reply(Reply::Deny)
    }

    fn stops(&self) -> Vec<Focus> {
        let mut stops = vec![Focus::Allow, Focus::Deny];
        if self.in_app {
            stops.push(Focus::InApp);
        }
        stops
    }

    /// A key while the card has the keyboard: 1 Allow once, 2 Deny, Tab
    /// and the arrows move, Enter presses.
    pub fn key(&mut self, key: Key) -> Done {
        match key {
            Key::Digit(1) => self.click_allow(),
            Key::Digit(2) => self.click_deny(),
            Key::Tab | Key::Down | Key::BackTab | Key::Up => {
                let stops = self.stops();
                let by: isize = if matches!(key, Key::Tab | Key::Down) {
                    1
                } else {
                    -1
                };
                let at = stops.iter().position(|stop| *stop == self.focus);
                let next = match at {
                    Some(at) => (at as isize + by).rem_euclid(stops.len() as isize) as usize,
                    None => 0,
                };
                self.focus = stops[next];
                Done::Nothing
            }
            Key::Enter => match self.focus {
                Focus::Allow => self.click_allow(),
                Focus::Deny => self.click_deny(),
                Focus::InApp => Done::Reply(Reply::Pass),
                _ => Done::Nothing,
            },
            _ => Done::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
