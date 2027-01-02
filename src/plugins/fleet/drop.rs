//! Where a dragged chat or group lands, worked out from the lines as they
//! are on screen. No drawing here, so every rule is tested. A chat lands at
//! a place in a group of the user's own; in "All chats" the newest message
//! decides the place, so there it only lands in the whole. The Favorites group is apart: a favorite lands only among the favorites
//! (`favorite_spot`), and nothing else lands in it or above it. Nothing
//! lands among the projects a search found either. "All chats" stays at the
//! end.

use super::edit::GroupSpot;
use super::favorites::GROUP_ID as FAVORITES;
use super::group_order::Spot;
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
    groups.retain(|group| ![FAVORITES, ALL_ID, PROJECTS].contains(&group.id.as_str()));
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

/// What shows where a held line would land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shows {
    /// A line between two rows, at this height.
    Line(f32),
    /// The whole group, from its header to its end.
    Group(f32, f32),
}

/// Where a held chat would land.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatSpot {
    /// The group's id, or that of "All chats", which takes the chat out of
    /// its group.
    pub group: String,
    /// None: the chat is there already, and a drop changes nothing.
    pub spot: Option<Spot>,
    pub shows: Shows,
}

/// Where a chat dropped at height `y` goes. Over the rows of a group it
/// lands between two chats, never between a chat and its sub-sessions; over
/// the group's header, and a folded or empty group, at the end. A chat that
/// does not show now and stands between the same two stays above the dropped
/// one, and below it when that is dropped after the last row. None where no
/// chat can go, and where nothing would change in the whole group.
pub fn chat_spot(lines: &[Placed], key: &str, y: f32) -> Option<ChatSpot> {
    let mut groups = spans(lines).into_iter();
    let over = groups.find(|group| y >= group.header.0 && y < group.bottom)?;
    if [FAVORITES, PROJECTS].contains(&over.id.as_str()) {
        return None;
    }
    let rows = &over.families;
    let own = rows.iter().position(|family| family.key == key);
    let sorted = over.id == ALL_ID;
    let Some(last) = rows.last().filter(|_| !sorted && y >= over.header.1) else {
        let there = own.is_some_and(|own| sorted || own + 1 == rows.len());
        return (!there).then_some(ChatSpot {
            spot: Some(Spot::End),
            shows: Shows::Group(over.header.0, over.bottom),
            group: over.id,
        });
    };
    let middle = |family: &Span| (family.top + family.bottom) / 2.0;
    let next = rows.iter().position(|family| y < middle(family));
    let (line, spot) = match next {
        Some(at) => (rows[at].top, Spot::Before(rows[at].key.clone())),
        None => (last.bottom, Spot::After(last.key.clone())),
    };
    let at = next.unwrap_or(rows.len());
    let there = own.is_some_and(|own| own == at || own + 1 == at);
    Some(ChatSpot {
        spot: (!there).then_some(spot),
        shows: Shows::Line(line),
        group: over.id,
    })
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
            Line::HiddenSubs(_) | Line::Sub(_) if in_group => Kind::Chat { key: None },
            Line::HiddenSubs(_) | Line::Sub(_) => Kind::Other,
            Line::Chat(_) => Kind::Other,
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => {
                in_group = false;
                Kind::Other
            }
        })
        .collect()
}
