//! What each of Codex's tools does, in plain words.

use crate::agent::Tool;

/// The words for a tool. Only its name is used, never its input.
pub fn words(name: &str) -> Tool {
    let (doing, to) = match name {
        "Bash" | "shell" | "exec" | "exec_command" | "local_shell" => {
            ("Running a command", "run a command")
        }
        "apply_patch" => ("Editing a file", "edit a file"),
        "web_search" => ("Looking on the web", "look on the web"),
        "update_plan" => ("Updating its plan", "update its plan"),
        _ if name.starts_with("mcp__") => ("Using a connector", "use a connector"),
        _ => ("Using a tool", "use a tool"),
    };
    Tool {
        doing: doing.to_string(),
        to: to.to_string(),
    }
}
