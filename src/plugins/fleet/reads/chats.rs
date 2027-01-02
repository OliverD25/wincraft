//! `chats list` and `chats show <chat>`. A chat has the same fields
//! whichever agent runs it; what is not known is null.

use std::collections::HashSet;

use deck_engine::agent::session::{SessionStats, StepState};
use deck_engine::list::arrange::hidden_chats;
use deck_engine::list::folded::Folds;
use deck_engine::list::listed::in_list;
use deck_engine::list::subs::choice;
use deck_engine::view::news::collect::project_of;
use deck_engine::view::stats::bars::group_of;
use deck_engine::view::waits::waits;
use serde_json::{json, Value};

use super::super::family;
use super::super::icons::cli::{Known, Usage};
use super::super::labels;
use super::super::model::{Chat, Line};
use super::super::subs;
use super::super::tabs_door::called;
use super::super::window::DeckUi;
use super::{cut, fit, MOST_BYTES, WHOLE};
use crate::core::agents::engine;

/// What every read says of a chat.
pub(super) fn row(state: &DeckUi, chat: &Chat, server: Option<&str>, now: u64) -> Value {
    let agent = engine().agent(&chat.id);
    let (today, week) = tokens(state, chat);
    json!({
        "id": chat.id.to_string(),
        "name": chat.title,
        "project": project_of(chat.folder.as_deref()),
        "group": group_of(chat.id.key(), &state.chats, &state.saved),
        "agent": agent.map(|agent| agent.shown_name()),
        "server": server,
        "status": labels::status_words(chat.mark),
        "since": chat.since,
        "for": chat.since.map(|_| labels::time_label(chat.since, now)),
        "waits": waits(chat.mark),
        "tokens_today": today,
        "tokens_7_days": week,
    })
}

/// What a chat used today and in 7 days, when its agent's tokens are
/// counted.
fn tokens(state: &DeckUi, chat: &Chat) -> (Option<u64>, Option<u64>) {
    let latest = state.stats.latest.as_ref();
    let Some(latest) = latest.filter(|latest| latest.counting.is_none()) else {
        return (None, None);
    };
    let of = |span: &deck_engine::agent::tokens::Span| {
        let own = span.chats.iter().filter(|used| {
            let id = state.stats.chat_of.get(&used.session);
            id.is_some_and(|id| id == chat.id.key())
        });
        let counts: Vec<u64> = own.map(|used| used.tokens.total()).collect();
        (!counts.is_empty()).then(|| counts.iter().sum())
    };
    let week = of(&latest.week);
    // A chat of the week that did nothing today used 0, which is known.
    (of(&latest.today_span).or(week.map(|_| 0)), week)
}

pub(super) fn list(state: &DeckUi, limit: Option<usize>, now: u64) -> Value {
    let only_open = state.cache.only_open();
    let shown = in_list(&state.chats, &family::view(state, only_open));
    let one = |chat: &Chat, hidden: bool| {
        let (id, key) = (chat.id.to_string(), chat.id.key());
        let mut row = row(state, chat, None, now);
        row["favorite"] = json!(state.favorites.list.iter().any(|own| own == key));
        row["kept"] = json!(state.saved.kept.contains_key(key));
        row["hidden"] = json!(hidden);
        let main = subs::main_of(state, &id);
        let line = main.is_none() || subs::has_line(state, chat.id.key());
        row["in_list"] = json!(!hidden && line && shown.contains(&id));
        row["sub_of"] = json!(main);
        row["sub_choice"] = json!(main.map(|_| choice(&state.saved, key).word()));
        let folds = state.cache.blocks.contains_key(&id);
        let folds = folds.then(|| Folds::of(&state.saved, key));
        row["subs_folded"] =
            json!(folds.map(|folds| { json!({"in_list": folds.list, "at_right": folds.right}) }));
        row["open_window"] = json!(chat.window.is_some());
        row["new_reply"] = json!(chat.news);
        row["forked_from"] = json!(chat.parent.as_ref().map(|id| id.to_string()));
        row["note"] = json!(state.saved.notes.get(key));
        row
    };
    let mut rows = Vec::new();
    let mut named: HashSet<String> = HashSet::new();
    for line in &state.waits.open {
        match line {
            Line::Chat(line) if !line.stand_in => {
                named.insert(line.chat.id.to_string());
                rows.push(one(&line.chat, false));
            }
            _ => {}
        }
    }
    let hidden = hidden_chats(&state.chats, &state.saved.hidden);
    for (at, chat) in state.chats.iter().enumerate() {
        if hidden.contains(&at) && named.insert(chat.id.to_string()) {
            rows.push(one(chat, true));
        }
    }
    let all = rows.len();
    let (rows, more) = fit(rows, limit, MOST_BYTES);
    json!({
        "chats": rows,
        "all": all,
        "more": more,
        "only_open_windows": only_open,
    })
}

pub(super) fn show(state: &DeckUi, who: &str, now: u64) -> Result<Value, Usage> {
    let views = state.servers.views();
    let on_servers = views
        .iter()
        .flat_map(|(server, view)| view.chats.iter().map(move |chat| (Some(server), chat)));
    let all: Vec<(Option<&String>, &Chat)> = state
        .chats
        .iter()
        .map(|chat| (None, chat))
        .chain(on_servers)
        .collect();
    let known: Vec<Known> = all
        .iter()
        .map(|(_, chat)| Known {
            is_sub: chat.parent.is_some(),
            under_a_row: false,
            id: chat.id.to_string(),
            title: chat.title.clone(),
        })
        .collect();
    let id = called(&known, who)?.id;
    let found = all.into_iter().find(|(_, chat)| chat.id == id);
    let (server, chat) = found.ok_or_else(super::not_read)?;
    let mut data = row(state, chat, server.map(String::as_str), now);
    let model = chat.model.as_deref();
    data["model"] = json!(model.map(|model| engine().model_name(model)));
    data["branch"] = json!(chat.branch);
    data["folder"] = json!(chat.folder);
    data["note"] = json!(state.saved.notes.get(chat.id.key()));
    data["jobs"] = json!(chat.jobs);
    let text = chat.full.as_deref().or(chat.text.as_deref());
    data["text"] = json!(text.map(|text| cut(text, WHOLE)));
    data["context"] = json!(chat.context.map(|fill| json!({
        "tokens": fill.tokens,
        "limit": fill.limit,
        "compactions": fill.compactions,
    })));
    let stats = state.page.stats_of(&id);
    data["session"] = json!(stats.as_deref().map(session));
    if stats.is_none() {
        data["session_hint"] = json!(
            "the plan, the messages and the costs are read only for the chat picked in the window"
        );
    }
    data["tasks"] = tasks(state, chat);
    Ok(data)
}

/// What the page reads from the chat's own file.
fn session(stats: &SessionStats) -> Value {
    let read = !stats.counting;
    let today = stats.days.last();
    let steps = stats.plan.as_ref().map(|steps| {
        let step = |step: &deck_engine::agent::session::Step| {
            let state = match step.state {
                StepState::Done => "done",
                StepState::Now => "now",
                StepState::Next => "next",
            };
            json!({"text": step.text, "state": state})
        };
        steps.iter().map(step).collect::<Vec<_>>()
    });
    json!({
        "plan": steps,
        "still_reading": stats.counting,
        "started": stats.started_ms,
        "messages_today": read.then_some(stats.messages_today),
        "tokens_all_time": read.then(|| stats.all_time.total()),
        "cost_all_time_usd": read.then_some(stats.all_time_cost),
        "worked_today_ms": today.filter(|_| read).map(|day| day.worked_ms),
        "waited_for_user_today_ms": today.filter(|_| read).map(|day| day.waited_ms),
        "usual_answer_ms": stats.answer_ms,
    })
}

/// The open tasks of the user in the chat's project.
fn tasks(state: &DeckUi, chat: &Chat) -> Value {
    let folder = chat.folder.as_deref();
    let Some(project) = folder.and_then(|folder| state.tasks.project_of(folder)) else {
        return Value::Null;
    };
    let tasks = project.tasks.iter();
    let shown = tasks.filter(|task| !state.tasks.hidden.is_task_hidden(&project.path, task));
    let rows: Vec<Value> = shown
        .map(|task| json!({"number": task.number, "title": task.title, "ready": task.ready}))
        .collect();
    json!({"project": project.name, "open": rows})
}
