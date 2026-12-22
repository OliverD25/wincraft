//! One call of a tool's hook, with what the hook itself can do about it.

use super::event::Event;
use crate::json::Json;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookCall {
    pub event: Event,
    /// The tool's own name for the event. It is kept with a mark, for a
    /// person who reads the file.
    pub name: String,
    pub asks: Option<Asks>,
    /// The model the session runs, when the event says it.
    pub model: Option<String>,
}

/// A tool that tells only the event: nothing can be answered through its
/// hook.
impl From<Event> for HookCall {
    fn from(event: Event) -> HookCall {
        HookCall {
            event,
            name: String::new(),
            asks: None,
            model: None,
        }
    }
}

/// A question or a permission request whose answer the hook can give back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asks {
    /// A permission request; else a question.
    pub approval: bool,
    pub tool: String,
    /// The tool call's id, when it has one.
    pub id: Option<String>,
    /// The call's input with its keys in their order: an answer may have to
    /// give it back whole.
    pub input: Option<Json>,
}

/// Whether the last paragraph of a reply ends with a question mark. The
/// paragraph is the text after the last blank line; code blocks are left
/// out, and so is markdown emphasis or a closing bracket or quote after
/// the mark ("**Which one?**").
pub fn last_paragraph_asks(text: &str) -> bool {
    let mut in_code = false;
    let mut blank = false;
    let mut paragraph: Vec<&str> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if trimmed.is_empty() {
            blank = true;
            continue;
        }
        if std::mem::take(&mut blank) {
            paragraph.clear();
        }
        paragraph.push(trimmed);
    }
    let Some(last) = paragraph.last() else {
        return false;
    };
    last.trim_end_matches(['*', '_', ')', '"', '\'', '\u{201d}', '\u{2019}', ' '])
        .ends_with('?')
}

#[cfg(test)]
mod tests;
