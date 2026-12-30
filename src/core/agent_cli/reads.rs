//! The words after `chats list|show`, `inbox list`, `waits list`, `usage
//! show`, `servers list`, `news list` and `roadmap show`.

use serde_json::{json, Value};

use super::Usage;

/// The lists that take `--limit <n>`.
pub(super) fn takes_limit(words: &[String]) -> bool {
    ["chats", "inbox", "news"]
        .iter()
        .any(|noun| words == [*noun, "list"])
}

/// The most rows, from `--limit <n>` or nothing.
pub(super) fn limit(words: &[String]) -> Result<Option<Value>, Usage> {
    let wrong = || {
        (
            "--limit needs a number from 1".to_string(),
            "wincraft chats list --limit 20".to_string(),
        )
    };
    match words {
        [] => Ok(None),
        [flag, number] if flag == "--limit" => match number.parse::<u32>() {
            Ok(most) if most > 0 => Ok(Some(json!(most))),
            _ => Err(wrong()),
        },
        [flag, ..] if flag == "--limit" => Err(wrong()),
        [other, ..] => Err((
            format!("\"{other}\" is one word too many"),
            "wincraft help shows the commands".to_string(),
        )),
    }
}

/// The project and, after it, the stage whose points are wanted.
pub(super) fn roadmap(words: &[String]) -> Result<(String, Option<String>), Usage> {
    match words {
        [project] => Ok((project.clone(), None)),
        [project, stage] => Ok((project.clone(), Some(stage.clone()))),
        _ => Err((
            "the project is missing, or a word is too many".to_string(),
            "wincraft roadmap show \"my project\" [<stage>]; a name with spaces needs quotes"
                .to_string(),
        )),
    }
}
