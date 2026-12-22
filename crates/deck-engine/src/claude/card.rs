//! What the inputs of Claude Code's tools mean to the user: the questions
//! of a question card, and what a tool call wants to do.

use serde_json::Value;

use crate::card::approval::Wants;
use crate::card::form::{Opt, Question};

/// The questions of an AskUserQuestion input; those without text are
/// left out.
pub fn questions(input: &Value) -> Vec<Question> {
    let text = |value: &Value, key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let Some(list) = input.get("questions").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .map(|question| Question {
            text: text(question, "question"),
            header: text(question, "header"),
            multi: question
                .get("multiSelect")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            options: question
                .get("options")
                .and_then(Value::as_array)
                .map(|options| {
                    options
                        .iter()
                        .map(|option| Opt {
                            label: text(option, "label"),
                            description: text(option, "description"),
                            preview: option
                                .get("preview")
                                .and_then(Value::as_str)
                                .map(str::to_string),
                        })
                        .filter(|option| !option.label.trim().is_empty())
                        .collect()
                })
                .unwrap_or_default(),
        })
        .filter(|question| !question.text.trim().is_empty())
        .collect()
}

/// The most characters of an input shown when it is not a command.
const MOST_INPUT_CHARS: usize = 400;

/// What a tool's input means to the user: a shell command, a file, or the
/// input itself.
fn command_of(tool: &str, input: &Value) -> String {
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

/// What the user allows with this call.
pub fn wants(tool: &str, input: &Value) -> Wants {
    Wants {
        text: command_of(tool, input),
        shell: matches!(tool, "Bash" | "PowerShell") || input.get("command").is_some(),
    }
}

#[cfg(test)]
mod tests;
