//! The lines of the group "Claude Projects", and where they go in the list.

use deck_engine::list::spaces::{mark, SpaceLine, ThreadLine};
use deck_engine::spaces::{Space, Spaces};

use super::super::find::hits;
use super::super::model::{GroupLine, Line, Mark};
use super::super::order::ALL_ID;
use super::super::store::Saved;
use super::{words, GROUP_ID, NAME};

/// A project's row and the rows under it.
fn family(space: &Space) -> impl Iterator<Item = SpaceLine> + '_ {
    let threads = space.threads.iter();
    let threads = threads.map(|thread| SpaceLine::Thread(ThreadLine::new(space, thread)));
    std::iter::once(SpaceLine::Space(space.clone())).chain(threads)
}

/// Every row there can be.
pub fn all(spaces: &[Space]) -> impl Iterator<Item = SpaceLine> + '_ {
    spaces.iter().flat_map(family)
}

/// The group has words in the place of its projects.
pub fn is_empty(group: &GroupLine) -> bool {
    group.key == GROUP_ID && group.chats == 0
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

/// Adds the group to the list's lines. With the text of a search only what
/// matches, and no group when nothing does. Returns how many projects show
/// and how many there are.
pub fn add(
    lines: &mut Vec<Line>,
    saved: &Saved,
    found: &Spaces,
    needle: Option<&str>,
) -> (usize, usize) {
    let (spaces, says) = match (found, needle) {
        (Spaces::Found(spaces), Some(needle)) => {
            let spaces = spaces.iter().filter_map(|space| matching(space, needle));
            (spaces.collect(), None)
        }
        (Spaces::Found(spaces), None) if spaces.is_empty() => (Vec::new(), Some(words::none())),
        (Spaces::Found(spaces), None) => (spaces.clone(), None),
        (Spaces::Unreadable(_), None) => (Vec::new(), Some(words::unreadable())),
        (Spaces::Unreadable(_), Some(_)) => (Vec::new(), None),
    };
    let total = match found {
        Spaces::Found(spaces) => spaces.len(),
        Spaces::Unreadable(_) => 0,
    };
    if spaces.is_empty() && says.is_none() {
        return (0, total);
    }
    let folded = saved.groups.iter().any(|g| g.id == GROUP_ID && g.folded);
    let marks = spaces.iter().flat_map(|space| {
        let threads = space.threads.iter().map(|thread| mark(thread.doing));
        threads.chain([mark(space.doing)])
    });
    let mut group = vec![Line::Group(GroupLine {
        key: GROUP_ID.to_string(),
        name: NAME.to_string(),
        colour: None,
        chats: spaces.len(),
        folded,
        icon: None,
        roll: marks
            .min_by_key(|mark| mark.rank())
            .unwrap_or(Mark::Unknown),
        roll_since: None,
    })];
    if !folded {
        group.extend(all(&spaces).map(Line::Space));
        group.extend(says.map(|words| Line::Space(SpaceLine::Says(words))));
    }
    let at = place(lines, saved);
    lines.splice(at..at, group);
    (spaces.len(), total)
}

/// Before the next group that shows, else before "All chats" and what comes
/// after it.
fn place(lines: &[Line], saved: &Saved) -> usize {
    let after = saved.groups.iter().skip_while(|group| group.id != GROUP_ID);
    let header = |id: &str| {
        let is = |line: &Line| matches!(line, Line::Group(group) if group.key == id);
        lines.iter().position(is)
    };
    after
        .skip(1)
        .find_map(|group| header(&group.id))
        .or_else(|| {
            let end = |line: &Line| match line {
                Line::Group(group) => group.key == ALL_ID,
                _ => matches!(line, Line::Forgotten(_) | Line::Add(_) | Line::Hidden(_)),
            };
            lines.iter().position(end)
        })
        .unwrap_or(lines.len())
}
