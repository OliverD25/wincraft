//! `servers list`: the cards of the Servers tab.

use serde_json::{json, Value};

use super::super::servers::jobs::text as job_text;
use super::super::servers::load::{Kind, Proc, State};
use super::super::servers::tab::view::{cpu_text, kind_words, needs_restart, owner, problems};
use super::super::servers::HostView;
use super::super::window::DeckUi;
use super::chats::row;

pub(super) fn list(state: &DeckUi, now: u64) -> Value {
    let views = state.servers.views();
    let cards: Vec<Value> = views
        .iter()
        .map(|(server, view)| card(state, server, view, now))
        .collect();
    let mut data = json!({"servers": cards, "problems": problems(&views)});
    if views.is_empty() {
        data["hint"] = json!("no server is set: the setting fleet.servers holds their ssh names");
    }
    data
}

fn card(state: &DeckUi, server: &str, view: &HostView, now: u64) -> Value {
    let chats = view.chats.iter().map(|chat| {
        let mut row = row(state, chat, Some(server), now);
        row["hidden"] = json!(state.saved.hidden.contains(chat.id.key()));
        row
    });
    let running = job_text::on_server(server, &state.servers.jobs);
    let ended = state.servers.history.of_server(server, &state.servers.jobs);
    let running = running.into_iter().map(|job| {
        json!({
            "name": job.name,
            "chat": job.owner(),
            "running": true,
            "words": job_text::job_right(job, now),
        })
    });
    let ended = ended.into_iter().map(|end| {
        json!({
            "name": end.name,
            "chat": end.owner,
            "running": false,
            "words": job_text::ended_right(end),
        })
    });
    let process = |proc: &Proc| json!({"name": proc.name, "pid": proc.pid, "cpu": cpu_text(proc.cpu10), "ram_kb": proc.rss_kb});
    let claude = view.claude.iter().map(|proc| {
        let mut row = process(proc);
        row["chat"] = json!(owner(proc, &view.chats).map(|chat| &chat.title));
        row
    });
    let shown = view
        .services
        .iter()
        .filter(|s| s.state != State::Stopped || s.kind == Kind::Docker);
    let services = shown.map(|service| {
        json!({
            "name": service.name,
            "kind": kind_words(service.kind),
            "state": service.state.words(),
        })
    });
    let disk = view.health.disk;
    json!({
        "server": server,
        "state": match (view.checked, view.online) {
            (None, _) => "checking",
            (Some(_), true) => "online",
            (Some(_), false) => "offline",
        },
        "checked": view.checked,
        "last_seen": view.last_seen,
        "cpu_percent": view.cpu,
        "ram_percent": view.ram,
        "disk_free_kb": disk.map(|(free, _)| free),
        "disk_kb": disk.map(|(_, all)| all),
        "up_seconds": view.health.up,
        "restart_needed": needs_restart(view),
        "chats": chats.collect::<Vec<_>>(),
        "work_from_this_pc": running.chain(ended).collect::<Vec<_>>(),
        "claude_processes": claude.collect::<Vec<_>>(),
        "busiest": view.busiest.iter().map(process).collect::<Vec<_>>(),
        "services": services.collect::<Vec<_>>(),
    })
}
