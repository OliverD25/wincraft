//! `inbox list`: the tab Inbox, its three parts top to bottom, each chat
//! once. `count` is the number on the tab, in mini mode and in the tray.

use deck_engine::list::subs::under;
use serde_json::{json, Value};

use super::super::inbox::{self, Part};
use super::super::labels;
use super::super::subs;
use super::super::window::DeckUi;
use super::chats::row;
use super::tabs::kind;
use super::{fit, line, MOST_BYTES};

pub(super) fn list(state: &DeckUi, limit: Option<usize>, now: u64) -> Value {
    let views = state.servers.views();
    let inbox = &state.inbox;
    let one = |part: Part, id: &String| {
        let (server, chat) = match state.waits.row(id) {
            Some(line) => (None, &line.chat),
            None => views.iter().find_map(|(server, view)| {
                let chat = view.chats.iter().find(|chat| chat.id == *id)?;
                Some((Some(server.as_str()), chat))
            })?,
        };
        let known = |id: &str| {
            let mut chats = views.iter().flat_map(|(_, view)| &view.chats);
            chats.find(|chat| chat.id == *id)
        };
        let main = match server {
            None => subs::main_name(state, chat),
            Some(_) => inbox::main_of(chat, known),
        };
        let shown = match &main {
            Some(main) => format!("{main}{}", under(main, &chat.title)),
            None => chat.title.clone(),
        };
        let newest = inbox.newest(id).filter(|_| part != Part::Asks);
        let text = newest.map(|item| item.text.as_str());
        let at = newest.map(|item| item.at).or(chat.since);
        let mut row = row(state, chat, server, now);
        row["part"] = json!(part.key());
        row["kind"] = json!(match part {
            Part::Asks => kind(chat.mark),
            _ => "reply",
        });
        row["shown_name"] = json!(shown);
        row["main_chat"] = json!(main);
        row["new_replies"] = json!(inbox.new_replies(id));
        row["text"] = json!(text.or(chat.text.as_deref()).map(line));
        row["at"] = json!(at);
        row["ago"] = json!(at.map(|_| labels::time_label(at, now)));
        Some(row)
    };
    let rows: Vec<Value> = Part::ALL
        .iter()
        .flat_map(|part| {
            let ids = inbox.now.of(*part).iter();
            ids.filter_map(|id| one(*part, id)).collect::<Vec<_>>()
        })
        .collect();
    let all = rows.len();
    let (rows, more) = fit(rows, limit, MOST_BYTES);
    json!({
        "count": inbox::count(state),
        "inbox": rows,
        "all": all,
        "more": more,
        "answer": "only the user answers a question or an approval",
    })
}
