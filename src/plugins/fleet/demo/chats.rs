//! The invented chats: five projects, every status Fleet shows, three
//! favorites with Quick access numbers 1 to 3 and one chat with a letter.
//! Every name here is made up.

use deck_engine::list::own_order;
use serde_json::json;

use crate::core::claude_hold::Request;
use crate::core::quick_pins::{self, Held};

use super::super::model::Chat;
use super::super::stats::view::Share;
use super::super::store::{Group, Saved};

const MINUTE: u64 = 60_000;
pub const HOUR: u64 = 60 * MINUTE;
pub const OPUS: &str = "claude-opus-4-7";
pub const SONNET: &str = "claude-sonnet-4-6";
pub const HAIKU: &str = "claude-haiku-4-5";

const STRIPE: &str = "agent:demo:stripe";
const DATABASE: &str = "agent:demo:database";
const FLAKY: &str = "agent:demo:flaky";
const ROADMAP: &str = "agent:demo:roadmap";
const DRAFT: &str = "agent:demo:draft";

/// What an invented chat does, as its agent would tell it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// It waits for the user's OK; the text says for what.
    WantsOk,
    /// The text is its question.
    Asks,
    /// It works: with a tool the text names, or it thinks.
    Works(Option<&'static str>),
    /// Its turn ended with the text.
    Replied,
    /// The same, and the user has not looked since.
    RepliedUnseen,
    /// Its turn ended and this many jobs run on.
    Jobs(usize),
    WasStopped,
    Failed,
}

/// One invented chat: what the table below fills in.
pub struct Row {
    /// Its key: `agent:demo:<id>`.
    pub id: &'static str,
    pub title: &'static str,
    pub project: &'static str,
    pub branch: &'static str,
    pub model: &'static str,
    pub does: Does,
    /// How long ago that began, in ms.
    pub ago: u64,
    pub text: &'static str,
    pub parent: Option<&'static str>,
    pub context: Option<u64>,
}

pub const ROWS: [Row; 12] = [
    Row {
        id: STRIPE,
        title: "Add Stripe checkout to the cart",
        project: "acme-shop",
        branch: "feat/stripe",
        model: OPUS,
        does: Does::WantsOk,
        ago: 3 * MINUTE,
        text: "Waits for your OK to run a command",
        parent: None,
        context: Some(96_000),
    },
    Row {
        id: "agent:demo:orders",
        title: "Split the order model",
        project: "acme-shop",
        branch: "refactor/orders",
        model: SONNET,
        does: Does::Replied,
        ago: 25 * MINUTE,
        text: "The order model is split in three files.",
        parent: Some(STRIPE),
        context: Some(54_000),
    },
    Row {
        id: ROADMAP,
        title: "Plan the spring release",
        project: "acme-shop",
        branch: "main",
        model: OPUS,
        does: Does::Replied,
        ago: 3 * HOUR,
        text: "Three themes, six weeks, one risk: the tax rules.",
        parent: None,
        context: Some(41_000),
    },
    Row {
        id: DATABASE,
        title: "Choose the forecast storage",
        project: "weather-api",
        branch: "main",
        model: OPUS,
        does: Does::Asks,
        ago: 90_000,
        text: "Which database should the weather-api use?",
        parent: None,
        context: Some(63_000),
    },
    Row {
        id: FLAKY,
        title: "Fix the flaky forecast cache test",
        project: "weather-api",
        branch: "fix/cache",
        model: SONNET,
        does: Does::Works(Some("Editing a file")),
        ago: 42_000,
        text: "Editing a file",
        parent: None,
        context: Some(128_000),
    },
    Row {
        id: "agent:demo:geo",
        title: "Tag photos by place",
        project: "photo-tagger",
        branch: "feat/places",
        model: SONNET,
        does: Does::RepliedUnseen,
        ago: 5 * MINUTE,
        text: "214 photos now carry a place name.",
        parent: None,
        context: Some(77_000),
    },
    Row {
        id: "agent:demo:resize",
        title: "Speed up the thumbnail step",
        project: "photo-tagger",
        branch: "perf/thumbs",
        model: HAIKU,
        does: Does::Jobs(2),
        ago: 11 * MINUTE,
        text: "Waits for a background job",
        parent: None,
        context: Some(30_000),
    },
    Row {
        id: DRAFT,
        title: "Draft the launch post",
        project: "blog-engine",
        branch: "content/launch",
        model: OPUS,
        does: Does::Works(None),
        ago: 2 * MINUTE,
        text: "Thinking",
        parent: None,
        context: Some(22_000),
    },
    Row {
        id: "agent:demo:rss",
        title: "Add an RSS feed",
        project: "blog-engine",
        branch: "feat/rss",
        model: HAIKU,
        does: Does::Failed,
        ago: 40 * MINUTE,
        text: "The last request failed",
        parent: None,
        context: None,
    },
    Row {
        id: "agent:demo:invoices",
        title: "Read invoices from PDF",
        project: "invoice-bot",
        branch: "feat/pdf-import",
        model: SONNET,
        does: Does::Replied,
        ago: 14 * MINUTE,
        text: "38 of 40 sample invoices are read correctly.",
        parent: None,
        context: Some(88_000),
    },
    Row {
        id: "agent:demo:webhooks",
        title: "Retry failed webhooks",
        project: "invoice-bot",
        branch: "fix/webhook-retry",
        model: SONNET,
        does: Does::WasStopped,
        ago: 55 * MINUTE,
        text: "You stopped it",
        parent: None,
        context: Some(35_000),
    },
    Row {
        id: "agent:demo:old",
        title: "Try the new date library",
        project: "invoice-bot",
        branch: "spike/dates",
        model: HAIKU,
        does: Does::Replied,
        ago: 5 * 24 * HOUR,
        text: "The new library is a good fit.",
        parent: None,
        context: None,
    },
];

/// The two groups the user of the scenes made, for all chats of a project.
const GROUPS: [(&str, &str); 2] = [("invoice-bot", "\u{1f916}"), ("photo-tagger", "\u{1f9ea}")];

/// The user's groups, and the emoji of them and of a few chats (`icons`),
/// set once while the list has none: own ones, a fork that shows its chat's, chats that
/// show their group's faded, and chats with none.
pub fn own_look(saved: &mut Saved, chats: &[Chat]) {
    if !saved.icons.is_empty() {
        return;
    }
    for (id, emoji) in [
        (STRIPE, "\u{1f6d2}"),
        (ROADMAP, "\u{1f9ed}"),
        (DRAFT, "\u{1f4dd}"),
        ("agent:demo:geo", "\u{1f3a8}"),
        ("agent:demo:invoices", "\u{1f4b0}"),
    ] {
        saved.icons.insert(id.to_string(), emoji.to_string());
    }
    for (at, (project, emoji)) in GROUPS.iter().enumerate() {
        let own = ROWS.iter().filter(|row| row.project == *project);
        saved.groups.push(Group {
            id: format!("g{}", at + 1),
            name: project.to_string(),
            keep: true,
            icon: Some(emoji.to_string()),
            chats: own.map(|row| row.id.to_string()).collect(),
            ..Group::default()
        });
    }
    own_order::apply(saved, chats);
}

/// The favorites, in order: favorite N holds Quick access number N.
pub fn favorites() -> Vec<String> {
    [STRIPE, DATABASE, FLAKY]
        .iter()
        .map(|id| id.to_string())
        .collect()
}

/// What QuickJump would hold: the favorites' numbers and one letter.
pub fn quick_places() -> Vec<Held> {
    let named = |slot: usize, id: &str| {
        let title = ROWS
            .iter()
            .find(|row| row.id == id)
            .map_or("", |row| row.title);
        Held {
            slot,
            name: title.to_string(),
            session: Some(id.to_string()),
            window: None,
        }
    };
    let mut held: Vec<Held> = favorites()
        .iter()
        .enumerate()
        .map(|(slot, id)| named(slot, id))
        .collect();
    if let Some(slot) = quick_pins::slot_of_letter('C') {
        held.push(named(slot, ROADMAP));
    }
    held
}

/// The chat whose right-click menu the menu scene opens: one with no
/// Quick access place, so both "Give" items show.
pub fn menu_chat() -> &'static str {
    DRAFT
}

/// The token mark of each chat, longest bar first.
pub fn token_shares() -> Vec<(String, Share)> {
    [
        (FLAKY, 1.0, 31.0),
        (STRIPE, 0.7, 22.0),
        (DATABASE, 0.45, 14.0),
        (ROADMAP, 0.3, 9.0),
        ("agent:demo:geo", 0.55, 17.0),
        (DRAFT, 0.15, 5.0),
        ("agent:demo:invoices", 0.25, 8.0),
    ]
    .iter()
    .map(|(id, length, percent)| {
        (
            id.to_string(),
            Share {
                length: *length,
                percent: *percent,
            },
        )
    })
    .collect()
}

/// The chat the scenes of the two parts pick: the one with a question.
pub fn picked_chat() -> &'static str {
    DATABASE
}

/// The chat that asks, as its card names it: the title and the chat id.
pub fn question_chat() -> (&'static str, &'static str) {
    ("Choose the forecast storage", DATABASE)
}

/// The question on the answer card: three options.
pub fn question() -> Request {
    Request {
        id: "demo-question".to_string(),
        asks: String::new(),
        session: "demo-session".to_string(),
        approval: false,
        tool_name: "AskUserQuestion".to_string(),
        tool_input: json!({
            "questions": [{
                "question": "Which database should the weather-api use?",
                "header": "Database",
                "multiSelect": false,
                "options": [
                    {
                        "label": "SQLite",
                        "description": "One file and no server. Enough for one instance."
                    },
                    {
                        "label": "PostgreSQL",
                        "description": "A real server. Fits when several instances share the data."
                    },
                    {
                        "label": "Keep it in memory",
                        "description": "Fastest, but a restart forgets every forecast."
                    }
                ]
            }]
        }),
        cwd: "C:\\code\\weather-api".to_string(),
        pid: 0,
        at: 0,
        prints: true,
    }
}
