//! The list the deck shows: what each chat's row says, the groups, the fork
//! tree, the user's own order and the file that keeps it. Nothing here
//! draws, and nothing here knows which agent a chat belongs to.

pub mod arrange;
pub mod chat;
pub mod cold;
pub mod emit;
pub mod favorites;
pub mod folded;
pub mod icons;
pub mod keep;
pub mod kin;
pub mod listed;
pub mod mark;
pub mod model;
pub mod one_list;
pub mod order;
pub mod outside;
pub mod own_order;
pub mod spaces;
pub mod status;
pub mod store;
pub mod subs;
mod tree;
pub mod visits;

#[cfg(test)]
mod tests;
