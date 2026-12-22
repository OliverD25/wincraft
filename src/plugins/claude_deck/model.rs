//! What ClaudeDeck lists (`deck_engine::list::model`), and a chat as an
//! agent tells it together with its window.

pub use deck_engine::claude::sessions::project_folder;
pub use deck_engine::list::model::*;

use deck_engine::agent::AgentChat;
use deck_engine::chats::WindowRef;

use crate::core::claude_windows::ChatWindow;

/// The chat of the list, with its window (if one is open) and the wait
/// that window has.
pub fn chat_of(known: &AgentChat, window: Option<&ChatWindow>, times: (u64, u64)) -> Chat {
    let wait = window.and_then(ChatWindow::wait);
    let told = &known.told;
    Chat {
        window: window.map(|w| WindowRef::from(w.hwnd)),
        fork: told.fork.clone(),
        context: told.context,
        ..Chat::new(&known.record, &told.activity, wait.as_ref(), times)
    }
}
