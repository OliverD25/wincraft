//! The tests of Fleet, by topic; the helpers here make chats and
//! read lines back as short words.

use std::collections::{BTreeMap, BTreeSet};

use deck_engine::agent::{AgentChat, Last};
use deck_engine::claude::told;
use deck_engine::engine::Engine;
use deck_engine::list::spaces::SpaceLine;
use deck_engine::snapshot::{with_window, Adds, Given, Snapshot};

use crate::plugins::fleet::arrange::*;
use crate::plugins::fleet::store::*;

use crate::core::claude_sessions::{Age, Lineage, Session};
use crate::core::claude_windows::{shown, ChatWindow};
use crate::plugins::fleet::data::own_words;
use crate::plugins::fleet::labels::*;
use crate::plugins::fleet::model::*;
use crate::plugins::fleet::servers::{Aliases, Wait};
use crate::plugins::fleet::status::Seen;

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

/// Groups the user made, one for each project folder, by name.
pub fn grouped(chats: &[Chat]) -> Saved {
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for chat in chats {
        let parent = chat.parent.as_ref();
        let listed = parent.is_some_and(|id| chats.iter().any(|other| other.id == *id));
        if let Some(folder) = chat.folder.as_ref().filter(|_| !listed) {
            let key = parent.map_or(chat.id.to_string(), |id| id.to_string());
            let group = by_name.entry(group_name(folder)).or_default();
            if !group.contains(&key) {
                group.push(key);
            }
        }
    }
    let groups = by_name.into_iter().enumerate();
    let mut saved = Saved {
        one_list: true,
        groups: groups
            .map(|(at, (name, chats))| Group {
                id: format!("g{}", at + 1),
                name,
                keep: true,
                chats,
                ..Group::default()
            })
            .collect(),
        shown_subs: chats
            .iter()
            .filter(|chat| chat.parent.is_some())
            .map(|chat| chat.id.to_string())
            .collect(),
        ..Saved::default()
    };
    deck_engine::list::own_order::apply(&mut saved, chats);
    saved
}

/// The lines as short words: "G name count", "C id depth", "S title",
/// "H count", "+ count", "> main count", "? count", "- id".
fn shape(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Group(g) => format!("G {} {}", g.name, g.chats),
            Line::Chat(c) if c.stand_in => format!("S {}", c.chat.title),
            Line::Chat(c) => format!("C {} {}", c.chat.id, c.depth),
            Line::Hidden(h) => format!("H {}", h.chats),
            Line::Add(a) => format!("+ {}", a.chats),
            Line::HiddenSubs(h) => format!("> {} {}", h.main, h.chats),
            Line::Forgotten(f) => format!("? {}", f.chats),
            Line::Sub(s) => format!("- {}", s.line.chat.id),
            Line::Space(s) => match s {
                SpaceLine::Space(space) => format!("P {}", space.name),
                SpaceLine::Thread(line) => format!("T {}", line.thread.name),
            },
        })
        .collect()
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

fn session(id: &str) -> Session {
    Session {
        id: id.to_string(),
        title: "A chat".into(),
        latest_user: Some(NOW - 10 * MIN),
        last_turn_edge: Some(NOW - 5 * MIN),
        last_activity: Some(NOW - 5 * MIN),
        lineage: Lineage {
            origin_cwd: Some(r"E:\code\WinCraft".into()),
            cwd: Some(r"E:\code\WinCraft\.claude\worktrees\wt".into()),
            branch: Some("claude/wt".into()),
            model: Some("claude-opus-5-5".into()),
            forked_from: Some("local_p".into()),
            created: Some(42),
            ..Lineage::default()
        },
        ..Session::default()
    }
}

/// The chat a session of the Claude app gives, with its window (if open)
/// and its running jobs, before its transcript is read.
fn chat_of(
    session: &Session,
    window: Option<&ChatWindow>,
    jobs: (usize, Option<u64>),
    times: (u64, u64),
) -> Chat {
    let known = AgentChat {
        record: session.record(),
        told: told(session, None, jobs, None, times.0),
    };
    let shown = window.map(|window| shown(std::slice::from_ref(window), &[]).remove(0));
    with_window(&known, shown.as_ref(), times)
}

/// Adds what `data` adds to one chat, and none of its rows.
struct Words<'a>(&'a Aliases, Vec<Wait>);

impl Adds for Words<'_> {
    fn chat(&mut self, chat: Chat, last: Option<&Last>) -> Chat {
        own_words(chat, last, self.0, &mut self.1)
    }
}

/// What `reading` shows of an engine's chats, without the rows of the
/// servers and the terminals.
fn picture(
    engine: &Engine,
    (windows, seen): (&[ChatWindow], &Seen),
    aliases: &Aliases,
    times: (u64, u64),
) -> (Snapshot, Vec<Wait>) {
    let mut words = Words(aliases, Vec::new());
    let given = Given {
        shown: &shown(windows, &[]),
        seen,
        saved: &Saved::default(),
        times,
    };
    let snapshot = engine.snapshot(given, &mut words);
    (snapshot, words.1)
}

mod add_chat;
mod agents;
mod answer_tab;
mod around;
mod brand;
mod by_agent;
pub(in crate::plugins::fleet) mod canvas;
mod chats;
mod clicks;
mod copy_page;
pub(in crate::plugins::fleet) mod deck;
mod drag_card;
mod draw_keys;
mod draw_list;
mod draw_rows;
mod drop;
mod edit;
mod enter_keys;
mod family;
mod family_real;
mod favorites;
mod find;
mod frame_cost;
mod golden;
mod group_order;
mod handled;
mod held_rows;
mod icons;
mod inbox;
mod inbox_moves;
mod inbox_pictures;
mod inbox_subs;
mod keyboard;
mod last_list_pictures;
mod listed;
mod mark_text;
mod measure;
mod menu_keys;
mod modes;
mod more_rows;
mod newest;
mod next_wait;
mod no_windows;
mod note;
mod old_strip;
mod one_line;
mod one_line_key;
mod one_list;
mod own_order;
mod page_numbers;
mod part_keys;
pub(in crate::plugins::fleet) mod pictures;
mod plugin;
mod projects;
mod quick_menu;
mod refresh_cost;
mod remark;
mod same_frame;
pub(in crate::plugins::fleet) mod screen;
mod servers_keys;
mod servers_tab;
mod stats_tab;
mod store;
mod subs;
mod subs_fold;
mod subs_fold_keys;
mod subs_fold_tells;
mod subs_hidden;
mod subs_looks;
mod subs_views;
mod tab_keys;
mod task_walk;
mod tasks_tab;
mod text_size;
mod title_bar;
mod two_parts;
mod waits;

pub(in crate::plugins::fleet) use family::garden;
