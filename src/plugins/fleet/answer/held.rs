//! The board of held questions and approvals (`deck_engine::card::held`),
//! shared by the card (on the host thread) and the Waits for you tab (on
//! the UI thread).

use std::ops::Deref;
use std::sync::{Arc, Mutex};

pub use deck_engine::card::held::*;

use crate::core::claude_hold::{self, Request};

/// The board on the real hold folders, unless a test gives another.
#[derive(Clone, Debug)]
pub struct Handle(Arc<Mutex<Board>>);

impl Handle {
    pub fn new(board: Board) -> Handle {
        Handle(Arc::new(Mutex::new(board)))
    }
}

impl Default for Handle {
    fn default() -> Handle {
        Handle::new(Board::over(claude_hold::folders()).printing(claude_hold::printed))
    }
}

impl Deref for Handle {
    type Target = Mutex<Board>;

    fn deref(&self) -> &Mutex<Board> {
        &self.0
    }
}

/// The request on the card, held `hold_s` seconds from `now`. None for a
/// question card with no question WinCraft can show.
pub fn held(
    request: &Request,
    chat: (String, Option<String>),
    now: u64,
    hold_s: u64,
    in_app: bool,
) -> Option<Held> {
    let asked = claude_hold::asked(request, in_app)?;
    Some(Held::new(request, asked, chat, now, hold_s))
}

#[cfg(test)]
pub mod tests_support {
    //! Held questions and approvals for the card's and the tab's tests.

    use super::*;
    use serde_json::json;

    /// A question with three options, Blue, Red and Green; `count`
    /// questions like it, each with its own text.
    pub fn question_held(multi: bool, count: usize) -> Held {
        let questions: Vec<serde_json::Value> = (0..count)
            .map(|at| {
                json!({
                    "question": format!("Which colour {}?", at + 1),
                    "multiSelect": multi,
                    "options": [
                        {"label": "Blue", "description": "Calm"},
                        {"label": "Red", "description": "Loud"},
                        {"label": "Green"}
                    ]
                })
            })
            .collect();
        let request = Request {
            id: "toolu_q".into(),
            session: "cli-q".into(),
            tool_name: "AskUserQuestion".into(),
            tool_input: json!({ "questions": questions }),
            ..Request::default()
        };
        held(
            &request,
            ("Fix the build".into(), Some("a2".into())),
            1000,
            120,
            true,
        )
        .expect("a question")
    }

    pub fn approval_held(command: &str) -> Held {
        let request = Request {
            id: "perm_1".into(),
            session: "cli-p".into(),
            approval: true,
            tool_name: "Bash".into(),
            tool_input: json!({ "command": command }),
            ..Request::default()
        };
        held(
            &request,
            ("Fix the build".into(), Some("a2".into())),
            1000,
            120,
            true,
        )
        .expect("an approval")
    }
}
