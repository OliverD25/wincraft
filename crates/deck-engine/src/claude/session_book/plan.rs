//! The list of steps the agent keeps for itself. What was learned from real
//! transcripts (2026-12-22, about 770 calls checked against what the tool
//! answered):
//! - The desktop app's `update_plan` gives a whole new list (`items`), or
//!   moves on in the one there is: `advance` finishes the step in progress
//!   and starts the next pending one, `done` and `start` name steps from 1.
//! - `wrap_up` checks the whole list off. The app also checks the last step
//!   off when a turn ends normally.
//! - `TodoWrite` gives a whole new list (`todos`).
//! - `TaskCreate` adds one step, whose id is in its result only.
//!   `TaskUpdate` changes one by that id (`taskId`, or `task_id`).
//!
//! The steps are chat texts: they stay in memory, and only the place in the
//! transcript where the list starts is saved.

use serde_json::Value;

use crate::agent::session::{Step, StepState};
use crate::claude::turns::{block_type, blocks};
use crate::claude::turns::{words, TEXT_CAP};

const PLAN: &str = "mcp__ccd_turn__update_plan";
const WRAP_UP: &str = "mcp__ccd_turn__wrap_up";
const TODOS: &str = "TodoWrite";
const TASK_UPDATE: &str = "TaskUpdate";
/// The result of `TaskCreate`, as the transcript keeps it.
const TASK_MADE: &str = "\"toolUseResult\":{\"task\":{";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    List {
        steps: Vec<Step>,
        /// The app checks this list's last step off itself.
        app: bool,
    },
    Move {
        advance: bool,
        done: Vec<usize>,
        start: Option<usize>,
    },
    WrapUp,
    Made {
        id: String,
        text: String,
    },
    Changed {
        id: String,
        /// None takes the step out.
        state: Option<StepState>,
    },
    Renamed {
        id: String,
        text: String,
    },
}

/// The newest list, as far as the lines read tell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    steps: Vec<Step>,
    /// The ids of `steps`, when the tool gives them.
    ids: Vec<String>,
    app: bool,
}

impl Plan {
    pub fn steps(&self) -> Option<Vec<Step>> {
        (!self.steps.is_empty()).then(|| self.steps.clone())
    }

    /// Applies one call. True when it starts a new list, so nothing before
    /// it is needed any more.
    pub fn apply(&mut self, call: Call) -> bool {
        match call {
            Call::List { steps, app } => {
                *self = Plan {
                    steps,
                    ids: Vec::new(),
                    app,
                };
                return true;
            }
            Call::Move {
                advance,
                done,
                start,
            } => {
                for at in done {
                    self.set(at, StepState::Done);
                }
                if advance {
                    self.advance();
                }
                if let Some(at) = start {
                    self.set(at, StepState::Now);
                }
            }
            Call::WrapUp if self.app => {
                for step in &mut self.steps {
                    step.state = StepState::Done;
                }
            }
            Call::WrapUp => {}
            Call::Made { id, text } => {
                // A step made after all the others are done belongs to new
                // work, not to the old list.
                let new = self.ids.is_empty() || self.all_done();
                if new {
                    *self = Plan::default();
                }
                self.ids.push(id);
                self.steps.push(Step {
                    text,
                    state: StepState::Next,
                });
                return new;
            }
            Call::Changed { id, state } => {
                let Some(at) = self.ids.iter().position(|known| *known == id) else {
                    return false;
                };
                match state {
                    Some(state) => self.steps[at].state = state,
                    None => {
                        self.ids.remove(at);
                        self.steps.remove(at);
                    }
                }
            }
            Call::Renamed { id, text } => {
                if let Some(at) = self.ids.iter().position(|known| *known == id) {
                    self.steps[at].text = text;
                }
            }
        }
        false
    }

    /// A turn ended normally: the app checks the last step off.
    pub fn turn_ended(&mut self) {
        if self.app && !self.has(StepState::Next) {
            for step in &mut self.steps {
                step.state = StepState::Done;
            }
        }
    }

    fn has(&self, state: StepState) -> bool {
        self.steps.iter().any(|step| step.state == state)
    }

    fn all_done(&self) -> bool {
        self.steps.iter().all(|step| step.state == StepState::Done)
    }

    /// Sets the step with this number, from 1.
    fn set(&mut self, number: usize, state: StepState) {
        if let Some(step) = number.checked_sub(1).and_then(|at| self.steps.get_mut(at)) {
            step.state = state;
        }
    }

    fn advance(&mut self) {
        let mut first = |from: StepState, to: StepState| {
            if let Some(step) = self.steps.iter_mut().find(|step| step.state == from) {
                step.state = to;
            }
        };
        first(StepState::Now, StepState::Done);
        if !self.has(StepState::Now) {
            let next = self.steps.iter_mut().find(|s| s.state == StepState::Next);
            if let Some(step) = next {
                step.state = StepState::Now;
            }
        }
    }
}

/// The cheap test: could this line hold a call that `calls` knows?
pub fn may_call(line: &str) -> bool {
    line.contains("\"mcp__ccd_turn__")
        || line.contains("\"TodoWrite\"")
        || line.contains("\"TaskUpdate\"")
}

/// The calls of an assistant record, in order.
pub fn calls(line: &str) -> Vec<Call> {
    let Ok(record) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    blocks(&record)
        .into_iter()
        .filter(|block| block_type(block) == Some("tool_use"))
        .filter_map(|block| Some((block.get("name")?.as_str()?, block.get("input")?)))
        .flat_map(|(name, input)| call(name, input))
        .collect()
}

fn call(name: &str, input: &Value) -> Vec<Call> {
    match name {
        PLAN => match input.get("items").and_then(Value::as_array) {
            Some(items) => vec![Call::List {
                steps: steps(items),
                app: true,
            }],
            None => vec![moved(input)],
        },
        WRAP_UP => vec![Call::WrapUp],
        TODOS => match input.get("todos").and_then(Value::as_array) {
            Some(todos) => vec![Call::List {
                steps: steps(todos),
                app: false,
            }],
            None => Vec::new(),
        },
        TASK_UPDATE => changed(input),
        _ => Vec::new(),
    }
}

fn steps(items: &[Value]) -> Vec<Step> {
    items
        .iter()
        .filter_map(|item| {
            Some(Step {
                text: shown(item.get("content")?.as_str()?)?,
                state: item
                    .get("status")
                    .and_then(Value::as_str)
                    .map_or(StepState::Next, state),
            })
        })
        .collect()
}

fn shown(text: &str) -> Option<String> {
    let text = words::cap(text.trim(), TEXT_CAP);
    (!text.is_empty()).then_some(text)
}

fn state(status: &str) -> StepState {
    match status {
        "completed" => StepState::Done,
        "in_progress" => StepState::Now,
        _ => StepState::Next,
    }
}

fn moved(input: &Value) -> Call {
    let number = |value: &Value| value.as_f64().map(|number| number as usize);
    Call::Move {
        advance: input.get("advance").and_then(Value::as_bool) == Some(true),
        done: input
            .get("done")
            .and_then(Value::as_array)
            .map(|done| done.iter().filter_map(number).collect())
            .unwrap_or_default(),
        start: input.get("start").and_then(number),
    }
}

fn changed(input: &Value) -> Vec<Call> {
    let Some(id) = input
        .get("taskId")
        .or_else(|| input.get("task_id"))
        .and_then(id_of)
    else {
        return Vec::new();
    };
    let mut calls = Vec::new();
    if let Some(text) = input.get("subject").and_then(Value::as_str).and_then(shown) {
        calls.push(Call::Renamed {
            id: id.clone(),
            text,
        });
    }
    if let Some(status) = input.get("status").and_then(Value::as_str) {
        calls.push(Call::Changed {
            id,
            state: (status != "deleted").then(|| state(status)),
        });
    }
    calls
}

fn id_of(value: &Value) -> Option<String> {
    match value {
        Value::String(id) => Some(id.clone()),
        Value::Number(id) => Some(id.to_string()),
        _ => None,
    }
}

/// The step a `TaskCreate` made, from the user record with its result.
pub fn made(line: &str) -> Option<Call> {
    if !line.contains(TASK_MADE) {
        return None;
    }
    let record: Value = serde_json::from_str(line).ok()?;
    let task = record.get("toolUseResult")?.get("task")?;
    // `TaskGet` answers in the same shape, with the task's status.
    if task.get("status").is_some() {
        return None;
    }
    Some(Call::Made {
        id: id_of(task.get("id")?)?,
        text: shown(task.get("subject")?.as_str()?)?,
    })
}

#[cfg(test)]
mod tests;
