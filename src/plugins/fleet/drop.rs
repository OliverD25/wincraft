//! Where a dragged chat or group lands, worked out from the lines as they
//! are on screen. No drawing here, so every rule is tested. A chat lands in
//! a group, not at a place in it: the newest message decides that. The
//! Favorites group is apart: a favorite lands only among the favorites
//! (`favorite_spot`), and nothing else lands in it or above it. A chat never
//! lands in the group of the Claude app's projects either, but that group
//! itself moves among the others. "All chats" stays at the end.

use super::edit::GroupSpot;
use super::favorites::GROUP_ID as FAVORITES;
use super::model::Line;
use super::order::ALL_ID;
use super::projects::GROUP_ID as PROJECTS;

/// What a line on screen is, for dragging.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Group {
        id: String,
    },
    /// A chat row inside a group: `key` is Some for the chat at the top of
    /// its family (the one that can be dragged), None for a fork.
    Chat {
        key: Option<String>,
    },
    /// The lines at the end and the rows under them.
    Other,
}

/// A line and where it is, top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub kind: Kind,
    pub top: f32,
    pub bottom: f32,
}

/// A family on screen: its top chat and all its forks.
struct Span {
    key: String,
    top: f32,
    bottom: f32,
}

/// A group on screen, its header and everything under it.
struct GroupSpan {
    id: String,
    header: (f32, f32),
    bottom: f32,
    families: Vec<Span>,
}

fn spans(lines: &[Placed]) -> Vec<GroupSpan> {
    let mut groups: Vec<GroupSpan> = Vec::new();
    let mut inside = false;
    for line in lines {
        match &line.kind {
            Kind::Group { id } => {
                inside = true;
                groups.push(GroupSpan {
                    id: id.clone(),
                    header: (line.top, line.bottom),
                    bottom: line.bottom,
                    families: Vec::new(),
                });
            }
            Kind::Chat { key } if inside => {
                let Some(group) = groups.last_mut() else {
                    continue;
                };
                group.bottom = line.bottom;
                match (key, group.families.last_mut()) {
                    (Some(key), _) => group.families.push(Span {
                        key: key.clone(),
                        top: line.top,
                        bottom: line.bottom,
                    }),
                    (None, Some(family)) => family.bottom = line.bottom,
                    (None, None) => {}
                }
            }
            Kind::Chat { .. } => {}
            Kind::Other => inside = false,
        }
    }
    groups
}

/// The groups on screen that can be moved.
fn own_spans(lines: &[Placed]) -> Vec<GroupSpan> {
    let mut groups = spans(lines);
    groups.retain(|group| group.id != FAVORITES && group.id != ALL_ID);
    groups
}

/// Where a favorite dropped at height `y` lands: before this favorite
/// (None: after the last), and the height of the line that shows it. Over
/// the rest of the list it lands at the nearest end of the group, since a
/// favorite cannot leave it. None while the group is folded.
pub fn favorite_spot(lines: &[Placed], y: f32) -> Option<(Option<String>, f32)> {
    let groups = spans(lines);
    let group = groups.iter().find(|group| group.id == FAVORITES)?;
    let last = group.families.last()?;
    for family in &group.families {
        if y < (family.top + family.bottom) / 2.0 {
            return Some((Some(family.key.clone()), family.top));
        }
    }
    Some((None, last.bottom))
}

/// The group a chat dropped at height `y` goes to ("All chats" takes it out
/// of its group), and where that whole group is, its header included. None
/// over the group the chat is in, and where no chat can go.
pub fn chat_spot(lines: &[Placed], key: &str, y: f32) -> Option<(String, (f32, f32))> {
    let mut groups = spans(lines).into_iter();
    let over = groups.find(|group| y >= group.header.0 && y < group.bottom)?;
    let takes = over.id != FAVORITES && over.id != PROJECTS;
    let there = over.families.iter().any(|family| family.key == key);
    (takes && !there).then_some((over.id, (over.header.0, over.bottom)))
}

/// Where a group dropped at height `y` lands, and the height of the line
/// that shows it.
pub fn group_spot(lines: &[Placed], y: f32) -> Option<(GroupSpot, f32)> {
    let groups = own_spans(lines);
    let first = groups.first()?;
    if y < first.header.0 {
        return Some((GroupSpot::Before(first.id.clone()), first.header.0));
    }
    for (at, group) in groups.iter().enumerate() {
        if y < group.header.0 || y >= group.bottom {
            continue;
        }
        if y < (group.header.0 + group.bottom) / 2.0 {
            return Some((GroupSpot::Before(group.id.clone()), group.header.0));
        }
        return Some(match groups.get(at + 1) {
            Some(next) => (GroupSpot::Before(next.id.clone()), group.bottom),
            None => (GroupSpot::End, group.bottom),
        });
    }
    let last = groups.last()?;
    (y >= last.bottom).then_some((GroupSpot::End, last.bottom))
}

/// What each line is for dragging, top to bottom, without its place.
pub fn kinds(lines: &[Line]) -> Vec<Kind> {
    let mut in_group = false;
    lines
        .iter()
        .map(|line| match line {
            Line::Group(group) => {
                in_group = true;
                Kind::Group {
                    id: group.key.clone(),
                }
            }
            Line::Chat(chat) if in_group && !chat.hidden => Kind::Chat {
                key: (chat.depth == 0).then(|| chat.chat.id.to_string()),
            },
            // Like a fork: a part of its group that nothing can grab.
            Line::Space(_) => Kind::Chat { key: None },
            Line::Outside(_) | Line::Sub(_) if in_group => Kind::Chat { key: None },
            Line::Outside(_) | Line::Sub(_) => Kind::Other,
            Line::Chat(_) => Kind::Other,
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => {
                in_group = false;
                Kind::Other
            }
        })
        .collect()
}
