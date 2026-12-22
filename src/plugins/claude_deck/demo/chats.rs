//! The invented chats: five projects, every status ClaudeDeck shows, three
//! favorites with Quick access numbers 1 to 3 and one chat with a letter.
//! Every name here is made up.

use deck_engine::chats::ChatId;
use serde_json::json;

use crate::core::claude_hold::Request;
use crate::core::claude_sessions::Age;
use crate::core::quick_pins::{self, Held};

use super::super::context::Fill;
use super::super::model::{Chat, Mark};
use super::super::stats::view::Share;

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;
const OPUS: &str = "claude-opus-4-7";
const SONNET: &str = "claude-sonnet-4-6";
const HAIKU: &str = "claude-haiku-4-5";

const STRIPE: &str = "local_demo-stripe";
const DATABASE: &str = "local_demo-database";
const FLAKY: &str = "local_demo-flaky";
const ROADMAP: &str = "local_demo-roadmap";
const DRAFT: &str = "local_demo-draft";

/// One invented chat: what the table below fills in.
struct Row {
    id: &'static str,
    title: &'static str,
    project: &'static str,
    branch: &'static str,
    model: &'static str,
    mark: Mark,
    /// How long ago the status began, in ms.
    ago: u64,
    text: &'static str,
    parent: Option<&'static str>,
    context: Option<u64>,
    jobs: usize,
    news: bool,
}

const ROWS: [Row; 12] = [
    Row {
        id: STRIPE,
        title: "Add Stripe checkout to the cart",
        project: "acme-shop",
        branch: "feat/stripe",
        model: OPUS,
        mark: Mark::NeedsApproval,
        ago: 3 * MINUTE,
        text: "Waits for your OK to run a command",
        parent: None,
        context: Some(96_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: "local_demo-orders",
        title: "Split the order model",
        project: "acme-shop",
        branch: "refactor/orders",
        model: SONNET,
        mark: Mark::Idle(Age::Fresh),
        ago: 25 * MINUTE,
        text: "Last: The order model is split in three files.",
        parent: Some(STRIPE),
        context: Some(54_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: ROADMAP,
        title: "Plan the spring release",
        project: "acme-shop",
        branch: "main",
        model: OPUS,
        mark: Mark::Idle(Age::Cooling),
        ago: 3 * HOUR,
        text: "Last: Three themes, six weeks, one risk: the tax rules.",
        parent: None,
        context: Some(41_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: DATABASE,
        title: "Choose the forecast storage",
        project: "weather-api",
        branch: "main",
        model: OPUS,
        mark: Mark::AsksYou,
        ago: 90_000,
        text: "Which database should the weather-api use?",
        parent: None,
        context: Some(63_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: FLAKY,
        title: "Fix the flaky forecast cache test",
        project: "weather-api",
        branch: "fix/cache",
        model: SONNET,
        mark: Mark::Working,
        ago: 42_000,
        text: "Editing a file",
        parent: None,
        context: Some(128_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: "local_demo-geo",
        title: "Tag photos by place",
        project: "photo-tagger",
        branch: "feat/places",
        model: SONNET,
        mark: Mark::DoneNotSeen,
        ago: 5 * MINUTE,
        text: "214 photos now carry a place name.",
        parent: None,
        context: Some(77_000),
        jobs: 0,
        news: true,
    },
    Row {
        id: "local_demo-resize",
        title: "Speed up the thumbnail step",
        project: "photo-tagger",
        branch: "perf/thumbs",
        model: HAIKU,
        mark: Mark::Background,
        ago: 11 * MINUTE,
        text: "Waits for a background job",
        parent: None,
        context: Some(30_000),
        jobs: 2,
        news: false,
    },
    Row {
        id: DRAFT,
        title: "Draft the launch post",
        project: "blog-engine",
        branch: "content/launch",
        model: OPUS,
        mark: Mark::Working,
        ago: 2 * MINUTE,
        text: "Thinking",
        parent: None,
        context: Some(22_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: "local_demo-rss",
        title: "Add an RSS feed",
        project: "blog-engine",
        branch: "feat/rss",
        model: HAIKU,
        mark: Mark::Failed,
        ago: 40 * MINUTE,
        text: "The last request failed",
        parent: None,
        context: None,
        jobs: 0,
        news: false,
    },
    Row {
        id: "local_demo-invoices",
        title: "Read invoices from PDF",
        project: "invoice-bot",
        branch: "feat/pdf-import",
        model: SONNET,
        mark: Mark::Idle(Age::Fresh),
        ago: 14 * MINUTE,
        text: "Last: 38 of 40 sample invoices are read correctly.",
        parent: None,
        context: Some(88_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: "local_demo-webhooks",
        title: "Retry failed webhooks",
        project: "invoice-bot",
        branch: "fix/webhook-retry",
        model: SONNET,
        mark: Mark::Stopped,
        ago: 55 * MINUTE,
        text: "You stopped it",
        parent: None,
        context: Some(35_000),
        jobs: 0,
        news: false,
    },
    Row {
        id: "local_demo-old",
        title: "Try the new date library",
        project: "invoice-bot",
        branch: "spike/dates",
        model: HAIKU,
        mark: Mark::Idle(Age::Frozen),
        ago: 5 * 24 * HOUR,
        text: "Last: The new library is a good fit.",
        parent: None,
        context: None,
        jobs: 0,
        news: false,
    },
];

pub fn list(now: u64) -> Vec<Chat> {
    ROWS.iter()
        .enumerate()
        .map(|(at, row)| Chat {
            id: row.id.into(),
            title: row.title.to_string(),
            folder: Some(format!("C:\\code\\{}", row.project)),
            branch: Some(row.branch.to_string()),
            model: Some(row.model.to_string()),
            parent: row.parent.map(ChatId::from),
            created: now.saturating_sub(100 * HOUR) + at as u64 * HOUR,
            mark: row.mark,
            since: Some(now.saturating_sub(row.ago)),
            jobs: row.jobs,
            window: None,
            text: Some(row.text.to_string()),
            full: Some(row.text.to_string()),
            fork: None,
            terminal: None,
            news: row.news,
            job_on: None,
            context: row.context.map(|tokens| Fill {
                tokens,
                limit: 200_000,
                compactions: 0,
            }),
            away: None,
        })
        .collect()
}

/// The emoji of a few chats and of two groups (`icons`), set once while
/// the list has none: own ones, a fork that shows its chat's, chats that
/// show their group's faded, and chats with none.
pub fn icons(saved: &mut super::super::store::Saved) {
    if !saved.icons.is_empty() {
        return;
    }
    for (id, emoji) in [
        (STRIPE, "\u{1f6d2}"),
        (ROADMAP, "\u{1f9ed}"),
        (DRAFT, "\u{1f4dd}"),
        ("local_demo-geo", "\u{1f3a8}"),
        ("local_demo-invoices", "\u{1f4b0}"),
    ] {
        saved.icons.insert(id.to_string(), emoji.to_string());
    }
    for group in &mut saved.groups {
        group.icon = match group.name.as_str() {
            "invoice-bot" => Some("\u{1f916}".to_string()),
            "photo-tagger" => Some("\u{1f9ea}".to_string()),
            _ => group.icon.take(),
        };
    }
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
        ("local_demo-geo", 0.55, 17.0),
        (DRAFT, 0.15, 5.0),
        ("local_demo-invoices", 0.25, 8.0),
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

/// The chat that asks, as its card names it: the title and the chat id.
pub fn question_chat() -> (&'static str, &'static str) {
    ("Choose the forecast storage", DATABASE)
}

/// The question on the answer card: three options.
pub fn question() -> Request {
    Request {
        id: "demo-question".to_string(),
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
    }
}
