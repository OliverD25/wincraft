//! Every key of Fleet's window, with the place it works in. The box of F1 is
//! drawn from this table, and a test compares it with the keys the source
//! handles (`super::tests::source`): a key that is added there and not here
//! fails.

/// Where a key works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Everywhere,
    OpenTabs,
    List,
    /// The sub-sessions at the right.
    Subs,
    Search,
    /// The answer card, and a held question in the Inbox.
    Answer,
    TasksTab,
    InboxTab,
    ProjectsTab,
    ServersTab,
    StatsTab,
    StatsPage,
    TasksPage,
    Task,
    SessionsPage,
    RoadmapPage,
    /// Fleet's hotkeys, which the user can change: not in the table. What is
    /// in it are the keys while the list of `switcher` shows.
    Outside,
}

impl Place {
    /// In the order of the box.
    pub const ALL: [Place; 17] = [
        Place::Everywhere,
        Place::OpenTabs,
        Place::List,
        Place::Subs,
        Place::Search,
        Place::Answer,
        Place::StatsPage,
        Place::TasksPage,
        Place::Task,
        Place::SessionsPage,
        Place::RoadmapPage,
        Place::TasksTab,
        Place::InboxTab,
        Place::ProjectsTab,
        Place::ServersTab,
        Place::StatsTab,
        Place::Outside,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Place::Everywhere => "Everywhere in the window",
            Place::OpenTabs => "The open chats as tabs",
            Place::List => "The list of chats",
            Place::Subs => "The sub-sessions at the right",
            Place::Search => "The search in the list",
            Place::Answer => "A question on the card or in the Inbox",
            Place::TasksTab => "The tab Tasks",
            Place::InboxTab => "The tab Inbox",
            Place::ProjectsTab => "The tab Projects",
            Place::ServersTab => "The tab Servers",
            Place::StatsTab => "The tab Stats",
            Place::StatsPage => "The page Stats",
            Place::TasksPage => "The page Tasks",
            Place::Task => "An open task",
            Place::SessionsPage => "The page Sessions",
            Place::RoadmapPage => "The page Roadmap",
            Place::Outside => "From any app",
        }
    }
}

/// One line of the box.
pub struct Entry {
    pub place: Place,
    /// Each in a frame of its own. What is held stands only on the first
    /// one: "Alt+PgDn", "PgUp".
    pub keys: &'static [&'static str],
    pub does: &'static str,
}

macro_rules! table {
    ($($place:ident: $([$($key:literal),+] $does:literal;)+)+) => {
        &[$($(Entry {
            place: Place::$place,
            keys: &[$($key),+],
            does: $does,
        },)+)+]
    };
}

pub const TABLE: &[Entry] = table! {
    Everywhere:
        ["Ctrl+P"] "Find any session and show it";
        ["F1"] "This list of keys";
        ["Ctrl+\u{2192}"] "To the right part; a hidden one shows first";
        ["Ctrl+\u{2190}"] "Back to the list";
        ["F6"] "To the other part of the window";
        ["F8", "Shift+F8"] "The next session that waits for you, or the one before";
        ["Alt+1\u{2013}6"] "Open a tab at the top";
        ["Alt+PgDn", "PgUp"] "The next tab at the top, or the one before";
        ["Ctrl+1\u{2013}4"] "Open Stats, Tasks, Sessions or Roadmap at the right";
        ["Ctrl+PgDn", "PgUp"] "The next page at the right, or the one before";
        ["Alt", "Ctrl"] "Hold it alone: the tabs or the pages show their numbers";
        ["Ctrl+F"] "Search the list of chats";
        ["Ctrl+E"] "Show or hide the right part";
        ["Ctrl+M"] "Mini mode";
        ["Ctrl+T"] "Stay on top";
        ["Ctrl+L"] "One line for each chat";
        ["Ctrl+Shift+L"] "Sub-sessions here: two lines, one line or buttons";
        ["Ctrl+,"] "Quick settings";
        ["Ctrl++", "\u{2212}", "0"] "Larger text, smaller text, the first size";
        ["Ctrl+W"] "Close the picked tab; with none open, hide the window";
        ["Ctrl+U"] "Install the newer version, when there is one";
        ["F11"] "Cover the whole monitor, and back";
        ["Win+\u{2191}", "\u{2193}"] "Maximize the window, or give the old size back";
        ["Win+Shift+\u{2190}", "\u{2192}"] "Move the window to the other monitor";
    OpenTabs:
        ["Ctrl+Tab"] "The tab used before; hold Ctrl for the list";
        ["Ctrl+Shift+Tab"] "The other way round";
        ["Ctrl+W"] "Close the picked tab";
        ["Ctrl+Shift+T"] "Open the tab closed last again";
        ["Ctrl+Shift+PgUp", "PgDn"] "Move the picked tab";
        ["Ctrl+Shift+P"] "Pin the picked tab, or take the pin off";
        ["Ctrl+Shift+A"] "The open tabs, and those closed lately";
        ["Shift+F10"] "The menu of the picked tab, from the right part";
    List:
        ["\u{2191}", "\u{2193}"] "The line above or below";
        ["Home", "End"] "The first or the last line";
        ["0\u{2013}9"] "The chat with that Quick access number";
        ["Enter"] "Go to the right part, or fold the group";
        ["Ctrl+Enter", "Ctrl+Shift+Enter"] "Open the chat, or in the main app";
        ["\u{2190}", "\u{2192}"] "Fold or unfold the group";
        ["\u{2192}"] "On a chat: to its sub-sessions at the right";
        ["\u{2190}"] "On a sub-session: to its chat, or the button before it";
        ["H"] "Hide the sub-session from the list, or show it again";
        ["Enter", "Space"] "On \"hidden by you\": show them all again";
        ["Space"] "Fold or unfold the group, or the chat\u{2019}s sub-sessions";
        ["T"] "Open the chat in a tab that stays";
        ["N"] "Write a note on the chat";
        ["K"] "Keep the chat always listed, or stop it";
        ["F2"] "Rename the group";
        ["Alt+\u{2191}", "\u{2193}"] "Move the favorite, the group, or the chat in its group";
        ["Ctrl+C"] "Copy the name of the chat";
        ["Shift+F10"] "The menu of the chat or the group";
        ["Esc"] "Give the keyboard back to the window before";
    Subs:
        ["\u{2191}", "\u{2193}"] "The sub-session above or below";
        ["Home", "End"] "The first or the last one";
        ["H"] "Show it in the list, or hide it from there";
        ["Space"] "Fold them here, and back to the chat in the list";
        ["Enter"] "Go to its page";
        ["Ctrl+Enter", "Ctrl+Shift+Enter"] "Open it, or in the main app";
        ["T", "N", "K"] "A tab that stays, a note, Always keep: as in the list";
        ["\u{2190}", "\u{2192}"] "As buttons: the one before or after";
        ["\u{2190}", "Esc"] "Back to the chat in the list; as buttons \u{2190} from the first";
    Search:
        ["\u{2191}", "\u{2193}"] "The match above or below";
        ["Enter"] "Go to the picked chat in the right part";
        ["Ctrl+Enter"] "Open the picked chat";
        ["Ctrl+Shift+Enter"] "Show it in the Claude app\u{2019}s main window";
        ["Ctrl+F"] "Select what is typed";
        ["Esc"] "Clear and close the search";
    Answer:
        ["Ctrl+Enter"] "Answer in the app: the question goes there and the chat opens";
        ["1\u{2013}9"] "On the card: pick or tick; the number after the options: your own words";
        ["\u{2191}", "\u{2193}"] "On the card: the control above or below";
        ["Tab", "Shift+Tab"] "The next control, or the one before";
        ["Space"] "Tick the option";
        ["Enter"] "Send, or press the button";
        ["Esc"] "On the card: give the keyboard back";
    StatsPage:
        ["\u{2191}", "\u{2193}"] "The button or the task above or below";
        ["Home", "End"] "The first or the last one";
        ["Enter", "Space"] "Press it";
        ["PgUp", "PgDn"] "Scroll";
        ["\u{2190}", "\u{2192}"] "The page beside this one";
        ["F5"] "Read the task lists again";
        ["Esc"] "Back to the list";
    TasksPage:
        ["\u{2191}", "\u{2193}"] "The task above or below";
        ["Home", "End"] "The first or the last task";
        ["Enter", "Space"] "Open the task";
        ["S"] "The order of the tasks";
        ["R"] "Copy a line about the task, for the chat";
        ["PgUp", "PgDn"] "Scroll";
        ["\u{2190}", "\u{2192}"] "The page beside this one";
        ["F5"] "Read the task lists again";
        ["Esc"] "Back to the list";
    Task:
        ["Enter", "Space"] "Tick the step and go on, or take the tick back";
        ["\u{2191}", "\u{2193}"] "The step above or below";
        ["Home", "End"] "The first or the last step";
        ["Enter", "Space"] "On a button: press it";
        ["W"] "Write what is wrong with the step";
        ["C"] "Copy the text of the step; again: the next one";
        ["O"] "Open a file or a link of the step; again: the next one";
        ["Shift+F10"] "The menu of that file";
        ["R"] "Copy a line about the step, for the chat";
        ["N", "P"] "The next task, or the one before";
        ["PgUp", "PgDn"] "Scroll";
        ["\u{2190}", "\u{2192}"] "The page beside this one";
        ["F5"] "Read the task lists again";
        ["Esc"] "Back to the tasks";
    SessionsPage:
        ["\u{2191}", "\u{2193}"] "The session above or below";
        ["Home", "End"] "The first or the last session";
        ["Enter", "Space"] "Open the session, or fold the archived ones";
        ["A"] "Add the session to the list";
        ["H", "N"] "Hide the session from the list, or take that back";
        ["PgUp", "PgDn"] "Scroll";
        ["\u{2190}", "\u{2192}"] "The page beside this one";
        ["Esc"] "Back to the list";
    RoadmapPage:
        ["\u{2191}", "\u{2193}"] "What can be opened above or below";
        ["Home", "End"] "The first or the last one";
        ["Enter", "Space"] "Open it, or show the points of the stage";
        ["PgUp", "PgDn"] "Scroll";
        ["\u{2190}", "\u{2192}"] "The page beside this one";
        ["F5"] "Read the files again";
        ["Esc"] "Back to the list";
    TasksTab:
        ["\u{2191}", "\u{2193}"] "The line above or below";
        ["Home", "End"] "The first or the last line";
        ["Enter", "Space"] "Open the task, or fold the project";
        ["\u{2192}"] "Unfold the project, or open the task";
        ["\u{2190}"] "Fold the project, or go to the project of the task";
        ["Esc"] "Give the keyboard back to the window before";
    InboxTab:
        ["\u{2191}", "\u{2193}"] "The part, the chat or the reply above or below";
        ["Home", "End"] "The first or the last one";
        ["Space"] "Show the replies of the chat or fold them away; on a reply: open or close it";
        ["\u{2192}", "\u{2190}"] "Show more of the part, the chat or the reply, or less";
        ["Delete"] "Take the chat out of Handled and older replies";
        ["Enter"] "Go to the right part, or fold the part";
        ["Ctrl+Enter"] "Open the chat; its replies are seen then";
    ProjectsTab:
        ["\u{2191}", "\u{2193}"] "The project or the thread above or below";
        ["Home", "End"] "The first or the last one";
        ["Enter"] "Go to the right part; there Enter opens it";
        ["Ctrl+Enter"] "Open it in the Claude app";
        ["Ctrl+C"] "Copy its name";
        ["Esc"] "Give the keyboard back to the window before";
    ServersTab:
        ["\u{2191}", "\u{2193}"] "The line above or below";
        ["Home", "End"] "The first or the last line";
        ["Enter"] "Open a terminal there";
        ["Space"] "Fold or unfold the card";
        ["\u{2190}", "\u{2192}"] "Fold or unfold the card";
        ["Ctrl+C"] "Copy the name, or the command of a process";
        ["Esc"] "Give the keyboard back to the window before";
    StatsTab:
        ["\u{2190}", "\u{2192}"] "Today, or 7 days";
    Outside:
        ["Shift"] "While you switch between sessions: a tap goes back up";
        ["\u{2191}", "\u{2193}"] "While you switch: the session above or below";
        ["Esc"] "While you switch: close the list and open nothing";
};
