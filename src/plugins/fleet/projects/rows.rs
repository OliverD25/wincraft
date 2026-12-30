//! The rows of the projects, and those that a search in the list finds.

use deck_engine::list::spaces::{SpaceLine, ThreadLine};
use deck_engine::spaces::Space;

use super::super::find::hits;
use super::super::model::{GroupLine, Line, Mark};
use super::{GROUP_ID, NAME};

/// A project's row and the thin lines under it.
pub fn family(space: &Space) -> impl Iterator<Item = SpaceLine> + '_ {
    let threads = space.threads.iter();
    let threads = threads.map(|thread| SpaceLine::Thread(ThreadLine::new(space, thread)));
    std::iter::once(SpaceLine::Space(space.clone())).chain(threads)
}

/// Every row there can be.
pub fn all(spaces: &[Space]) -> impl Iterator<Item = SpaceLine> + '_ {
    spaces.iter().flat_map(family)
}

/// The project as a search shows it: whole when its name matches, else with
/// the threads that match, or None.
fn matching(space: &Space, needle: &str) -> Option<Space> {
    if hits(&space.name, needle) || hits(NAME, needle) {
        return Some(space.clone());
    }
    let mut space = space.clone();
    space.threads.retain(|thread| hits(&thread.name, needle));
    (!space.threads.is_empty()).then_some(space)
}

/// Adds the projects that match the search under the chats it found, in a
/// group of their own. Returns how many there are.
pub fn found(lines: &mut Vec<Line>, spaces: &[Space], needle: &str) -> usize {
    let spaces: Vec<Space> = spaces
        .iter()
        .filter_map(|space| matching(space, needle))
        .collect();
    if spaces.is_empty() {
        return 0;
    }
    lines.push(Line::Group(GroupLine {
        key: GROUP_ID.to_string(),
        name: NAME.to_string(),
        colour: None,
        chats: spaces.len(),
        folded: false,
        icon: None,
        roll: Mark::Unknown,
        roll_since: None,
    }));
    lines.extend(all(&spaces).map(Line::Space));
    spaces.len()
}
