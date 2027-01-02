//! Whether the list must be built again while Fleet is hidden. Reading and
//! building it is most of what a hidden Fleet costs, and most of the time
//! nothing it is made from is another.

use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_engine::spaces::Spaces;

use crate::core::agents::engine;
use crate::core::claude_sessions::READ_EVERY;
use crate::core::claude_windows::{self, ChatWindow, Open};
use crate::core::clock::tick_ms;

use super::super::window::{self, DeckUi};
use super::super::{forks, Settings};

/// The marks that change with the clock alone (a chat turns cold, an hour
/// of quiet) are this late at most while nobody sees them.
const AT_LEAST_EVERY: Duration = Duration::from_secs(30);

/// All the list is made from but the clock and the user's arrangement.
#[derive(Clone, Debug, Default, PartialEq)]
struct Made {
    /// None: an agent does not say when it found something new.
    changes: Option<Vec<u64>>,
    /// None: they were not read yet.
    open: Option<Open>,
    waits: Vec<ChatWindow>,
    /// The chat whose window is in front.
    front: Option<String>,
    settings: Settings,
    servers: u64,
    projects: Option<Arc<Spaces>>,
}

/// What the list was built from while hidden, and when.
pub struct Built {
    made: Made,
    at: Instant,
}

impl Made {
    fn now(state: &DeckUi, settings: &Settings) -> Made {
        let open = claude_windows::latest_read();
        let front = claude_windows::foreground();
        let mut windows = open.iter().flat_map(|open| &open.windows);
        let front = windows.find(|chat| chat.hwnd == front);
        Made {
            changes: engine().changes(),
            waits: claude_windows::waits(),
            front: front.map(|chat| chat.session_id.clone()),
            settings: settings.clone(),
            servers: state.servers.reads(),
            projects: state.projects.found.clone(),
            open,
        }
    }
}

/// Calls `build` unless the list as it stands was made from the same.
pub(super) fn build_when_new(
    state: &mut DeckUi,
    settings: &Settings,
    build: impl FnOnce(&mut DeckUi),
) {
    // Taken before the build: what is read during it counts as new next time.
    let made = Made::now(state, settings);
    // A fork's row follows its terminal window, which nobody reports.
    let all_told = forks::none() && !state.last_list.due(tick_ms());
    build_from(state, made, all_told, build);
}

fn build_from(state: &mut DeckUi, made: Made, all_told: bool, build: impl FnOnce(&mut DeckUi)) {
    let fresh =
        |built: &Built| built.made == made && built.at.elapsed() + READ_EVERY < AT_LEAST_EVERY;
    let same = all_told
        && made.changes.is_some()
        && state.hidden_built.as_ref().is_some_and(fresh)
        && !window::lines_are_old(state);
    if same {
        // As each build does: when the user looked at the chat in front.
        super::super::reading::note_seen(state);
        return;
    }
    build(state);
    state.hidden_built = Some(Built {
        made,
        at: Instant::now(),
    });
}

#[cfg(test)]
mod tests;
