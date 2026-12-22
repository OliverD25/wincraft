//! What a tool's hook says, in words that fit every tool.

/// One call of a tool's hook.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// The tool's session id; `Agent::chat_of` tells the chat.
    pub session: String,
    /// The folder the session runs in.
    pub folder: Option<String>,
    /// The file with the session's records.
    pub transcript: Option<String>,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Started,
    /// The session ended. A tool that is killed says nothing.
    Ended,
    /// The user sent a message.
    Message,
    ToolStarts(Call),
    ToolDone(Call),
    /// The agent shows the user a question with answers to pick from.
    Question(Call),
    /// The agent needs the user's OK. None when the event does not say for
    /// which call.
    Approval(Option<Call>),
    /// The turn ended, with the last reply when the event holds it.
    TurnEnded(Option<String>),
}

/// The tool call an event is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Call {
    pub tool: String,
    pub id: Option<String>,
}
