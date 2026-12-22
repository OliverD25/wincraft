//! What a chat's records tell, in words that fit every agent tool: how the
//! last turn ended, the finished replies and the ssh commands.

/// How the chat's last record leaves the turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    /// Nothing read yet, or no record of a known shape.
    #[default]
    Unknown,
    /// The user sent a message; the agent has not answered yet.
    UserMessage,
    /// The agent answered with text and called no tool.
    Replied,
    /// The agent called a tool whose result has not come back.
    ToolCalled,
    /// A tool's result came back; the agent goes on.
    ToolDone,
    /// The user stopped the turn.
    Interrupted,
    /// The request failed.
    Failed,
}

/// The last turn, as the deck shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Last {
    pub end: End,
    /// The last text the agent showed, cleaned and cut.
    pub text: Option<String>,
    /// The question of a question card that waits for its answer.
    pub question: Option<String>,
    /// The tool called last, while its result has not come back.
    pub tool: Option<Tool>,
    /// That tool runs ssh in the foreground: where to, and since when.
    pub ssh: Option<SshCall>,
}

/// What a tool does, in plain words. Each agent names its tools its own
/// way, so its adapter finds the words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tool {
    /// As the chat does it: "Running a command".
    pub doing: String,
    /// As a thing to allow: "run a command".
    pub to: String,
}

/// A shell command that runs ssh and that the chat waits on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SshCall {
    /// The hosts it runs ssh to, as written, in order.
    pub hosts: Vec<String>,
    /// The command, cleaned and cut.
    pub command: String,
    /// When the agent called it, in Unix ms.
    pub at: Option<u64>,
}

/// One finished reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// When it was written, in Unix ms; 0 when the record has no time.
    pub at: u64,
    pub text: String,
}

/// How a background ssh command ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// It failed, with its exit code when the notice gave one.
    Failed(Option<i32>),
    /// The chat or the user stopped it.
    Stopped,
}

/// One shell command that ran ssh.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    /// The hosts it runs ssh to, as written.
    pub hosts: Vec<String>,
    /// The command, cleaned and cut.
    pub command: String,
    /// When the agent called it, in Unix ms.
    pub at: Option<u64>,
    /// Units it started, without `.service`.
    pub units: Vec<String>,
    /// The program words of the commands in it.
    pub words: Vec<String>,
    /// The program words of the first command it runs on the server.
    pub remote: Option<String>,
    pub background: bool,
    /// A background call that ended: when, and how.
    pub ended: Option<(Option<u64>, Outcome)>,
    pub tool_id: String,
}

impl Launch {
    /// A background call with no end notice yet.
    pub fn is_open(&self) -> bool {
        self.background && self.ended.is_none()
    }
}
