//! The tests of the list, by topic; the helpers here make chats and read
//! lines back as short words.

use std::collections::{BTreeMap, BTreeSet};

use super::arrange::*;
use super::model::*;
use super::store::*;
use crate::age::Age;

const MIN: u64 = 60_000;
const NOW: u64 = 100 * DAY_MS;

fn chat(id: &str, folder: Option<&str>, created: u64) -> Chat {
    Chat {
        away: None,
        server: None,
        id: id.into(),
        title: format!("Chat {id}"),
        folder: folder.map(str::to_string),
        branch: Some("main".into()),
        model: None,
        parent: None,
        created,
        mark: Mark::Idle(Age::Fresh),
        since: Some(NOW - MIN),
        jobs: 0,
        window: None,
        text: None,
        full: None,
        fork: None,
        terminal: None,
        news: false,
        job_on: None,
        focused_at: None,
        context: None,
    }
}

fn fork(id: &str, parent: &str, created: u64) -> Chat {
    Chat {
        parent: Some(parent.into()),
        ..chat(id, Some(r"E:\code\WinCraft"), created)
    }
}

fn cold(id: &str, folder: Option<&str>, days: u64) -> Chat {
    Chat {
        mark: Mark::Idle(Age::Cold),
        since: Some(NOW - days * DAY_MS),
        ..chat(id, folder, days)
    }
}

/// The lines as short words: "G name count", "C id depth", "S title",
/// "H count", "+ count", "> main count", "- id",
/// "? count".
fn shape(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Group(g) => format!("G {} {}", g.name, g.chats),
            Line::Chat(c) if c.stand_in => format!("S {}", c.chat.title),
            Line::Chat(c) => format!("C {} {}", c.chat.id, c.depth),
            Line::Hidden(h) => format!("H {}", h.chats),
            Line::Add(a) => format!("+ {}", a.chats),
            Line::Space(s) => format!("P {}", s.name()),
            Line::HiddenSubs(h) => format!("> {} {}", h.main, h.chats),
            Line::Forgotten(f) => format!("? {}", f.chats),
            Line::Sub(s) => format!("- {}", s.line.chat.id),
        })
        .collect()
}

/// The view with "Only open windows" on or off.
fn view_of(only_open: bool, saved: Saved) -> View {
    View {
        only_open,
        saved,
        ..View::default()
    }
}

fn chat_line<'a>(lines: &'a [Line], id: &str) -> &'a ChatLine {
    lines
        .iter()
        .find_map(|line| match line {
            Line::Chat(c) if c.chat.id == id => Some(c),
            _ => None,
        })
        .expect("listed")
}

/// Groups the user made, one for each project folder, by name.
fn grouped(chats: &[Chat]) -> Saved {
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for chat in chats.iter().filter(|chat| chat.parent.is_none()) {
        if let Some(folder) = &chat.folder {
            let group = by_name.entry(group_name(folder)).or_default();
            group.push(chat.id.to_string());
        }
    }
    let groups = by_name.into_iter().enumerate();
    Saved {
        one_list: true,
        own_order: true,
        groups: groups
            .map(|(at, (name, chats))| Group {
                id: format!("g{}", at + 1),
                name,
                keep: true,
                chats,
                ..Group::default()
            })
            .collect(),
        ..Saved::default()
    }
}

/// The saved arrangement with every sub-session shown by the user.
fn all_subs(chats: &[Chat], saved: Saved) -> Saved {
    let subs = chats.iter().filter(|chat| chat.parent.is_some());
    Saved {
        shown_subs: subs.map(|chat| chat.id.to_string()).collect(),
        ..saved
    }
}

mod arrange;
mod favorites;
mod folded;
mod icons;
mod kin;
mod lines;
mod listed;
mod never_hidden;
mod one_list;
mod order;
mod outside;
mod own_order;
mod spaces;
mod store;
mod subs;
mod visits;
