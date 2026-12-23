//! What the engine knows about a chat, in words that fit every agent tool:
//! which chat it is, what its files say, what its agent does and what it
//! waits for. A tool's adapter fills these in; the list is built from them.

use std::borrow::Borrow;
use std::fmt;
use std::ops::Deref;

/// The agent whose chats have bare ids. The saved lists were made when it
/// was the only one, so its ids are written as they always were.
pub const BARE_AGENT: &str = crate::claude::AGENT;

/// The start of the key of any other agent's chat. No bare id starts with
/// it: those are `local_<id>`, `fork/<id>` and `<server>/<file>`.
const OTHER_AGENT: &str = "agent:";

/// Which chat of which agent. It is kept as its key, the one text that names
/// the chat in the saved files, the settings and the commands: a bare id
/// for `BARE_AGENT`, else `agent:<agent>:<id>`. So reading a key and
/// writing it gives back the same bytes, and the id can stand where its key
/// is wanted.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChatId(String);

impl ChatId {
    /// `agent` is the agent's short stable name, with no colon in it.
    pub fn new(agent: &str, id: &str) -> ChatId {
        match agent {
            BARE_AGENT => ChatId(id.to_string()),
            _ => ChatId(format!("{OTHER_AGENT}{agent}:{id}")),
        }
    }

    pub fn key(&self) -> &str {
        &self.0
    }

    pub fn agent(&self) -> &str {
        self.parts().0
    }

    /// The id as the agent's own tool knows it.
    pub fn id(&self) -> &str {
        self.parts().1
    }

    fn parts(&self) -> (&str, &str) {
        self.0
            .strip_prefix(OTHER_AGENT)
            .and_then(|rest| rest.split_once(':'))
            .filter(|(agent, _)| !agent.is_empty())
            .unwrap_or((BARE_AGENT, &self.0))
    }
}

/// From the key.
impl From<String> for ChatId {
    fn from(key: String) -> ChatId {
        ChatId(key)
    }
}

/// From the key.
impl From<&str> for ChatId {
    fn from(key: &str) -> ChatId {
        ChatId(key.to_string())
    }
}

/// The key.
impl Deref for ChatId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for ChatId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ChatId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(&self.0)
    }
}

impl fmt::Debug for ChatId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl PartialEq<str> for ChatId {
    fn eq(&self, key: &str) -> bool {
        self.0 == key
    }
}

impl PartialEq<&str> for ChatId {
    fn eq(&self, key: &&str) -> bool {
        self.0 == *key
    }
}

impl PartialEq<String> for ChatId {
    fn eq(&self, key: &String) -> bool {
        self.0 == *key
    }
}

impl PartialEq<ChatId> for String {
    fn eq(&self, id: &ChatId) -> bool {
        *self == id.0
    }
}

impl PartialEq<ChatId> for &str {
    fn eq(&self, id: &ChatId) -> bool {
        *self == id.0
    }
}

/// What an agent's files say about one of its chats.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatRecord {
    pub id: ChatId,
    pub title: String,
    /// The project folder; a worktree counts as its repository.
    pub folder: Option<String>,
    pub branch: Option<String>,
    pub model: Option<String>,
    /// The chat it was forked from or started by.
    pub parent: Option<ChatId>,
    /// `parent` started it as a side chat; else it is a fork.
    pub started: bool,
    /// Unix ms, like every time here.
    pub created: Option<u64>,
    pub archived: bool,
    pub last_activity: Option<u64>,
}

/// What an agent does when it does not wait for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// It works on the user's last message.
    Working,
    /// The turn ended, but a job it started on this PC still runs.
    Background,
    /// The turn ended and nothing runs.
    Idle,
}

/// A chat that wrote nothing for this long is not working, even when its
/// files still show an open turn. An agent leaves it open after a crash or a
/// power cut, so the chat showed Working for ever (seen on
/// 2026-12-15; the user chose 30 minutes, task 77).
pub const STALE_MS: u64 = 30 * 60 * 1000;

/// What a chat's agent does now, since when.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    /// None when the files do not tell.
    pub doing: Option<Doing>,
    /// When it began; None for Idle.
    pub since: Option<u64>,
    /// Running jobs; only Background has any.
    pub jobs: usize,
}

/// What a waiting chat waits for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ask {
    /// A question in the chat, or no kind given.
    #[default]
    Question,
    /// A permission prompt that blocks a tool.
    Approval,
}

/// A chat that waits for the user.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wait {
    pub ask: Ask,
    /// The question, when the agent gave it with the wait.
    pub text: Option<String>,
    /// When the wait began, in Unix ms. The deck knows a question by this
    /// number, so it is set once and must never be worked out again.
    pub since: u64,
}

/// The window that shows a chat, as a number of the app the engine runs in.
/// The engine stores and compares it and never uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowRef(i64);

impl From<isize> for WindowRef {
    fn from(window: isize) -> WindowRef {
        WindowRef(window as i64)
    }
}

impl From<WindowRef> for isize {
    fn from(window: WindowRef) -> isize {
        window.0 as isize
    }
}

/// What is needed to fork one chat in a terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fork {
    /// The session id the agent's command line takes.
    pub session: String,
    /// The folder the chat runs in; the command looks for the session there.
    pub folder: String,
}

impl Fork {
    /// None when the session id is not UUID-like or the folder is missing
    /// or has a character that could break a command line.
    pub fn new(session: &str, folder: Option<&str>) -> Option<Fork> {
        let folder = folder?.trim();
        let fine = !folder.is_empty() && !folder.chars().any(|c| c == ';' || c.is_control());
        (valid_id(session) && fine).then(|| Fork {
            session: session.to_string(),
            folder: folder.to_string(),
        })
    }
}

/// A session id is only hex digits and dashes, so it is safe in any command.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_id_is_the_first_agents_and_keeps_its_bytes() {
        for key in [
            "local_0f3a-1",
            "fork/0f3a",
            "home2/-home-x/0f3a",
            "",
            "agent:",
            "agent::x",
        ] {
            let id = ChatId::from(key);
            assert_eq!((id.agent(), id.id()), (BARE_AGENT, key));
            assert_eq!(id.key(), key);
            assert_eq!(id, ChatId::new(BARE_AGENT, key));
        }
    }

    #[test]
    fn another_agents_id_says_whose_it_is_and_reads_back() {
        let id = ChatId::new("other", "a:b/c");
        assert_eq!(id.key(), "agent:other:a:b/c");
        assert_eq!((id.agent(), id.id()), ("other", "a:b/c"));
        assert_eq!(ChatId::from(id.key()), id);
        assert_ne!(id, ChatId::from("a:b/c"));
        assert_eq!(
            format!("{id} {id:?}"),
            "agent:other:a:b/c \"agent:other:a:b/c\""
        );
    }

    #[test]
    fn a_window_keeps_its_number() {
        for number in [0, 0x10, isize::MAX, -1] {
            assert_eq!(isize::from(WindowRef::from(number)), number);
        }
        assert_ne!(WindowRef::from(1), WindowRef::from(2));
    }

    #[test]
    fn a_fork_needs_a_clean_id_and_folder() {
        const ID: &str = "0f3a9c1e-1b2d-4c5e-8f60-123456789abc";
        assert!(Fork::new(ID, Some("C:/Dev")).is_some());
        assert!(Fork::new("", Some("C:/Dev")).is_none());
        assert!(Fork::new("abc; calc", Some("C:/Dev")).is_none());
        assert!(Fork::new("../x", Some("C:/Dev")).is_none());
        assert!(Fork::new(ID, None).is_none());
        assert!(Fork::new(ID, Some("  ")).is_none());
        assert!(Fork::new(ID, Some("C:/a;b")).is_none());
    }
}
