//! A space: a place of an agent's app that has one main chat and threads,
//! the separate jobs it starts. An agent's adapter reads its spaces; Fleet
//! lists them and opens them, and never answers in them.

/// What the main chat or a thread does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Doing {
    #[default]
    Idle,
    Works,
    /// It waits for the user.
    Asks,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Space {
    /// The agent's own id for it.
    pub id: String,
    pub name: String,
    /// What its main chat does.
    pub doing: Doing,
    /// When the agent's app wrote down what is said here, in ms.
    pub as_of: u64,
    /// The newest message in it, in ms: of its main chat or of any thread.
    pub newest: Option<u64>,
    /// The threads that work or wait for the user: those that wait first,
    /// then the newest first.
    pub threads: Vec<Thread>,
    /// The link that opens it in the agent's app.
    pub link: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thread {
    pub id: String,
    pub name: String,
    pub doing: Doing,
    /// Its last message, in ms.
    pub since: Option<u64>,
    pub link: String,
}

/// What one look at an agent's spaces found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spaces {
    /// By name, ignoring case. Empty: none was
    /// opened on this PC.
    Found(Vec<Space>),
    /// They cannot be read now: why, for the log. It never holds a name or
    /// a text of the user's.
    Unreadable(String),
}
