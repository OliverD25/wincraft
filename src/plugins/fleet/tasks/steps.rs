//! One task's text as steps the user can walk through (stage D10). Pure:
//! text in, blocks out; what it does not know stays readable text, and it
//! never panics. Both layouts of the my-tasks format are read: steps with
//! boxes (`- [ ] 1. ...`) and plain numbered steps (`1. ...`).

/// A piece of a line, drawn in its own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    Bold(String),
    /// `code` in a line: it can be copied.
    Code(String),
    /// A fenced block: it can be copied as a whole.
    Fence(String),
    Link {
        words: String,
        url: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Known by its words, not its number: an agent may renumber the steps.
    /// Two steps of a task with the same words get "#2", "#3" at the end.
    pub key: String,
    /// "9", "1-4", or "" for a step with no number.
    pub label: String,
    /// The box in the file: None when the step has none.
    pub ticked: Option<bool>,
    /// The line it starts on in the file, from 1, and that line as written.
    pub line: usize,
    pub first_line: String,
    /// What to do.
    pub words: Vec<Piece>,
    /// After "You see:", "Expect:", "You should see": what shows when it
    /// worked. Without that lead.
    pub see: Vec<Piece>,
    /// The brackets at the end of a ticked step: the date and the proof.
    pub proof: Option<String>,
}

/// An option of a decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Its bold name, without "(recommended)".
    pub name: String,
    pub recommended: bool,
    pub words: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// "Part B. Codex" and other bold lines that stand alone.
    Heading(String),
    Text(Vec<Piece>),
    Step(Step),
    Choice(Choice),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub you_do: Option<String>,
    /// In the order of the file, from the first heading, step or option on.
    pub blocks: Vec<Block>,
    pub done_when: Vec<Piece>,
    /// The fold "Why and history", or a `Why:` line of the old layout.
    pub why: Vec<Vec<Piece>>,
}

impl Body {
    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Step(step) => Some(step),
            _ => None,
        })
    }

    pub fn choices(&self) -> impl Iterator<Item = &Choice> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Choice(choice) => Some(choice),
            _ => None,
        })
    }
}

/// `raw`: the lines under the task's heading as written; `heading`: that
/// heading's line in the file, from 1.
pub fn read(raw: &str, heading: usize) -> Body {
    let _ = (raw, heading);
    Body::default()
}

/// What can be copied from a step, in its order: codes and fences.
pub fn copies(step: &Step) -> Vec<&str> {
    let pieces = step.words.iter().chain(&step.see);
    pieces
        .filter_map(|piece| match piece {
            Piece::Code(text) | Piece::Fence(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}
