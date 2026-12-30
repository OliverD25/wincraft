//! The move from the old list to the new one (2026-12-30). Before it, every
//! chat stood in a group: one the user made, one made for its project
//! folder, or "New". Now only the user's own groups are left, and every
//! other chat stands in "All chats". A group is the user's own when they
//! made it, renamed it, or gave it a colour or an icon.

use super::arrange::next_id;
use super::model::group_name;
use super::spaces::GROUP_ID as SPACES;
use super::store::{Group, Saved};

const NEW_ID: &str = "new";
const NEW_GROUP: &str = "New";

fn is_own(group: &Group) -> bool {
    let looks = group.colour.is_some() || group.icon.is_some();
    if group.id == NEW_ID {
        // Before 0.20.140 a renamed "New" kept its id.
        return looks || group.name != NEW_GROUP;
    }
    let made_for = group.folder.as_deref().map(group_name);
    let renamed = made_for.is_none_or(|name| name != group.name.to_lowercase());
    looks || group.keep || renamed
}

/// Whether the list still has the old form and can be moved: the pinned
/// chats became favorites first, in the order of the old groups.
pub fn wanted(saved: &Saved) -> bool {
    !saved.one_list && saved.favorites_ready
}

/// Whether there is an old order to change.
pub fn had_groups(saved: &Saved) -> bool {
    saved.groups.iter().any(|group| group.id != SPACES)
}

/// Lets go of the groups that are not the user's own. Their chats stand in
/// "All chats" then; nothing else about a chat changes.
pub fn apply(saved: &mut Saved) {
    saved
        .groups
        .retain(|group| group.id == SPACES || is_own(group));
    if let Some(at) = saved.groups.iter().position(|group| group.id == NEW_ID) {
        saved.groups[at].id = next_id(saved);
    }
    for group in saved.groups.iter_mut().filter(|group| group.id != SPACES) {
        group.keep = true;
    }
    saved.one_list = true;
}
