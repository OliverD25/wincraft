//! An approval on the card: what the chat wants to run, Allow once and
//! Deny. Never "always allow", and no permission rule is ever written.
//! A command that can delete or overwrite things is shown in red, and
//! Allow asks "Allow anyway?" once more.

use super::form::{Done, Focus, Key};
use crate::hold::Reply;

/// The words of the first Allow click and of the second one.
pub const ALLOW: &str = "Allow once";
pub const ALLOW_ANYWAY: &str = "Allow anyway?";
pub const DENY: &str = "Deny";
/// The line under a risky command.
pub const RISKY_LINE: &str = "This command can delete or overwrite things.";

/// What a tool call wants to do, in words the user can judge.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wants {
    /// The command, the file, or the input in short.
    pub text: String,
    /// The text is a shell command.
    pub shell: bool,
}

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

impl Approval {
    pub fn new(tool: &str, wants: Wants, in_app: bool) -> Self {
        Self {
            tool: tool.to_string(),
            risky: wants.shell && super::risky::risky(&wants.text),
            command: wants.text,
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
    /// and the arrows move, Enter presses, Ctrl+Enter answers in the app.
    pub fn key(&mut self, key: Key) -> Done {
        match key {
            Key::Digit(1) => self.click_allow(),
            Key::Digit(2) => self.click_deny(),
            Key::InApp if self.in_app => Done::Reply(Reply::PASS),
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
                Focus::InApp => Done::Reply(Reply::PASS),
                _ => Done::Nothing,
            },
            _ => Done::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
