//! `waits list`, `news list` and `usage show`: the chats that wait, the
//! replies, and the tab Stats. The first two are what the Inbox is made of.

use deck_engine::agent::tokens::{Snapshot, Span, Tokens};
use deck_engine::view::news::collect::Item;
use deck_engine::view::stats::bars::{self, Bar};
use serde_json::{json, Value};

use super::super::icons::cli::Usage;
use super::super::labels;
use super::super::model::{Chat, Line, Mark};
use super::super::window::DeckUi;
use super::chats::row;
use super::{fit, line, MOST_BYTES};
use crate::core::agents::engine;
use crate::core::app::app;

/// What a waiting chat wants of the user.
pub(super) fn kind(mark: Mark) -> &'static str {
    match mark {
        Mark::NeedsApproval => "approval",
        Mark::AsksYou => "question",
        _ => "reply",
    }
}

pub(super) fn waits(state: &DeckUi, now: u64) -> Value {
    let waiting = |chat: &Chat, server: Option<&str>| {
        let mut row = row(state, chat, server, now);
        row["kind"] = json!(kind(chat.mark));
        row["text"] = json!(chat.text.as_deref().map(line));
        row
    };
    let views = state.servers.views();
    let on_server = |id: &str| {
        views.iter().find_map(|(server, view)| {
            let chat = view.chats.iter().find(|chat| chat.id == id)?;
            Some((server.as_str(), chat))
        })
    };
    let mut rows: Vec<Value> = Vec::new();
    for line in state.waits.lines.iter() {
        if let Line::Chat(line) = line {
            rows.push(waiting(&line.chat, None));
        }
    }
    for (id, _) in &state.waits.servers {
        if let Some((server, chat)) = on_server(id) {
            rows.push(waiting(chat, Some(server)));
        }
    }
    let handled = state.waits.handled.iter().filter_map(|id| {
        let here = state.chats.iter().find(|chat| chat.id == *id);
        let (server, chat) = match here {
            Some(chat) => (None, chat),
            None => on_server(id).map(|(server, chat)| (Some(server), chat))?,
        };
        Some(row(state, chat, server, now))
    });
    let handled: Vec<Value> = handled.collect();
    json!({
        "count": rows.len(),
        "waits": rows,
        "recently_handled": handled,
        "answer": "only the user answers a question or an approval",
    })
}

pub(super) fn news(state: &DeckUi, limit: Option<usize>, now: u64) -> Value {
    let news = &state.news.news;
    let one = |part: &str, item: &Item| {
        json!({
            "part": part,
            "chat": item.chat,
            "name": item.title,
            "project": item.project,
            "server": item.server,
            "status": labels::status_words(item.status),
            "at": item.at,
            "ago": labels::time_label(Some(item.at), now),
            "unseen": item.unseen,
            "text": line(&item.text),
        })
    };
    let parts = [
        ("waits", &news.pinned),
        ("last-24-hours", &news.recent),
        ("older", &news.older),
    ];
    let rows: Vec<Value> = parts
        .iter()
        .flat_map(|(part, items)| items.iter().map(|item| one(part, item)))
        .collect();
    let all = rows.len();
    let (rows, more) = fit(rows, limit, MOST_BYTES);
    json!({"unseen": state.news.count, "news": rows, "all": all, "more": more})
}

pub(super) fn usage(state: &DeckUi) -> Result<Value, Usage> {
    let not_counted = || {
        (
            app().list_words("Fleet has not counted the tokens yet"),
            "they are counted while the tab Stats is open or the rows show a token mark: \
             see wincraft setting list fleet"
                .to_string(),
        )
    };
    let latest = state.stats.latest.as_ref().ok_or_else(not_counted)?;
    if let Some(progress) = latest.counting {
        return Ok(json!({
            "counting": {"files_done": progress.done, "files": progress.total},
            "today": null,
            "last_7_days": null,
        }));
    }
    Ok(json!({
        "counting": null,
        "counted_seconds_ago": state.stats.asked_ago().map(|ago| ago.as_secs()),
        "today": span(state, latest, &latest.today_span),
        "last_7_days": span(state, latest, &latest.week),
        "cost_is": "an estimate at each model's API price",
    }))
}

fn span(state: &DeckUi, latest: &Snapshot, span: &Span) -> Value {
    let (chats, chat_of) = (&state.chats, &state.stats.chat_of);
    let bars = bars::chat_bars(span, chats, chat_of, &[]);
    let top = bars.into_iter().zip(&span.chats).map(|(bar, used)| {
        json!({
            "chat": bar.chat,
            "name": bar.name,
            "tokens": counts(&used.tokens),
            "cost_usd": used.weight,
            "share": bars::percent(used.weight, span.weight),
        })
    });
    let share = |bar: Bar| json!({"name": bar.name, "share": bar.share});
    let groups = bars::group_bars(span, chats, chat_of, &state.saved);
    let models = bars::model_bars(engine(), span);
    let days = span.days.iter().map(|(day, weight)| {
        json!({
            "day": bars::day_label(*day, latest.today),
            "cost_usd": weight,
            "share": bars::percent(*weight, span.weight),
        })
    });
    let hours = span.hours.iter().enumerate();
    let hours = hours
        .filter(|(_, weight)| **weight > 0.0)
        .map(|(hour, weight)| json!({"hour": hour, "share": bars::percent(*weight, span.weight)}));
    json!({
        "tokens": counts(&span.tokens),
        "cost_usd": span.weight,
        "top_chats": top.collect::<Vec<_>>(),
        "groups": groups.into_iter().map(share).collect::<Vec<_>>(),
        "models": models.into_iter().map(share).collect::<Vec<_>>(),
        "days": days.collect::<Vec<_>>(),
        "hours": hours.collect::<Vec<_>>(),
    })
}

fn counts(tokens: &Tokens) -> Value {
    json!({
        "all": tokens.total(),
        "input": tokens.input,
        "output": tokens.output,
        "cache_read": tokens.read,
        "cache_write": tokens.write,
    })
}
