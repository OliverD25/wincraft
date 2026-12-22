//! What each of Claude Code's tools does, in plain words.

use crate::agent::Tool;

/// The words for a tool. Only its name is used, never its input.
pub fn words(name: &str) -> Tool {
    let tool = |doing: &str, to: &str| Tool {
        doing: doing.to_string(),
        to: to.to_string(),
    };
    match name {
        "Bash" | "PowerShell" => tool("Running a command", "run a command"),
        "Read" | "NotebookRead" => tool("Reading a file", "read a file"),
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => tool("Editing a file", "edit a file"),
        "Grep" | "Glob" => tool("Searching the files", "search the files"),
        "Agent" | "Task" => tool("Running a subagent", "start a subagent"),
        "WebFetch" | "WebSearch" => tool("Looking on the web", "look on the web"),
        "TodoWrite" => tool("Updating its plan", "update its plan"),
        "Skill" => tool("Using a skill", "use a skill"),
        "AskUserQuestion" => tool("Asking you", "ask you"),
        _ if name.starts_with("mcp__") => tool("Using a connector", "use a connector"),
        _ if !name.is_empty()
            && name.len() <= 32
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') =>
        {
            tool(&format!("Using {name}"), &format!("use {name}"))
        }
        _ => tool("Using a tool", "use a tool"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_is_told_in_plain_words() {
        let doing = |name| words(name).doing;
        assert_eq!(doing("Bash"), "Running a command");
        assert_eq!(doing("mcp__notion__fetch"), "Using a connector");
        assert_eq!(doing("Monitor"), "Using Monitor");
        assert_eq!(doing("a name with spaces"), "Using a tool");
        assert_eq!(words("Edit").to, "edit a file");
        assert_eq!(words("").to, "use a tool");
    }
}
