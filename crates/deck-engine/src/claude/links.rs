//! How a chat is opened in the desktop app, and forked with the command
//! line.

use crate::agent::Command;
use crate::chats::Fork;

/// The start of the id of a chat of the desktop app on this machine.
pub const PREFIX: &str = "local_";
/// The most characters the app accepts after the prefix.
const MOST_AFTER_PREFIX: usize = 64;

/// The link for a desktop chat id, or `None` when the app would not take it
/// (it accepts `local_` and 1 to 64 letters, digits or dashes). The app
/// opens an empty new chat for any other id, so only these get a link.
pub fn chat_link(id: &str) -> Option<String> {
    let rest = id.strip_prefix(PREFIX)?;
    let fine = !rest.is_empty()
        && rest.len() <= MOST_AFTER_PREFIX
        && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    fine.then(|| format!("claude://code/continue?session={id}"))
}

/// `claude --resume <session> --fork-session --session-id <new>`: a new
/// chat with the whole history. `--session-id` names it, so the app knows
/// which transcript is the fork.
pub fn fork(fork: &Fork, new_session: &str) -> Command {
    Command {
        program: "claude".to_string(),
        args: [
            "--resume",
            &fork.session,
            "--fork-session",
            "--session-id",
            new_session,
        ]
        .map(str::to_string)
        .to_vec(),
        folder: Some(fork.folder.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_id_gets_a_link() {
        assert_eq!(
            chat_link("local_a1b2-C3").as_deref(),
            Some("claude://code/continue?session=local_a1b2-C3")
        );
    }

    #[test]
    fn other_ids_get_none() {
        assert_eq!(chat_link(""), None);
        assert_eq!(chat_link("local_"), None);
        assert_eq!(chat_link("3f2a9c1e-7b64-4d0a-9e51-0c8d2b7a6f10"), None);
        for bad in ["local_a&b", "local_a b", "local_a/b", "local_a_b"] {
            assert_eq!(chat_link(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_length_limit_is_64_after_the_prefix() {
        assert!(chat_link(&format!("local_{}", "a".repeat(64))).is_some());
        assert!(chat_link(&format!("local_{}", "a".repeat(65))).is_none());
    }

    #[test]
    fn a_fork_resumes_the_session_under_a_new_id() {
        let from = Fork::new("0f3a-1", Some("C:/Dev/app")).unwrap();
        let command = fork(&from, "1111-2");
        assert_eq!(command.program, "claude");
        assert_eq!(command.folder.as_deref(), Some("C:/Dev/app"));
        assert_eq!(
            command.args,
            [
                "--resume",
                "0f3a-1",
                "--fork-session",
                "--session-id",
                "1111-2"
            ]
        );
    }
}
