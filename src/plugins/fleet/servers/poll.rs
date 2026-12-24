//! The thread that reads the servers while Fleet's window is open:
//! one thread per server, one ssh call every 30 s, the first right away.
//! After 5 minutes without key or mouse input the calls come every 2
//! minutes; the first input brings the 30 s back within 5 s.
//! It stops when the window closes (the `Poller` is dropped). A server is
//! never read by two calls at once, even when the window was closed and
//! opened again while a slow call still ran. The window only reads the
//! results; it never waits on ssh.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use deck_engine::agent::Reply;

use crate::core::claude_sessions;
use crate::plugins::fleet::model::Chat;

use super::jobs::load::{RawJob, UnitInfo};
use super::load::{Proc, Service};
use super::probe;
use super::reply::{self, RawChat};
use super::status::{self, Parsed, Running};

/// How often each server is read.
pub const EVERY: Duration = Duration::from_secs(30);
/// How often each server is read after `IDLE_MS` without input.
pub const IDLE_EVERY: Duration = Duration::from_secs(120);
/// No key or mouse input for this long, in ms, and the reads slow down.
pub const IDLE_MS: u64 = 5 * 60_000;
/// How often a slowed-down thread looks whether the user is back.
const LOOK: Duration = Duration::from_secs(5);
/// How often a thread looks whether a call from before the window closed
/// has ended.
const STEP: Duration = Duration::from_millis(200);

/// Whether the next read is due, `waited` after the last one ended and the
/// user's last input `idle_ms` ago.
pub fn due(waited: Duration, idle_ms: u64) -> bool {
    waited >= EVERY && (idle_ms < IDLE_MS || waited >= IDLE_EVERY)
}

/// The stop signal of the reading threads. A thread waits on it, so it
/// sleeps until the next read and still ends at once when the window closes.
#[derive(Default)]
pub struct Stop {
    stopped: Mutex<bool>,
    wake: Condvar,
}

impl Stop {
    pub fn set(&self) {
        *self.stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.wake.notify_all();
    }

    pub fn is_set(&self) -> bool {
        *self.stopped.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits `time`, or less when the signal comes; true when stopped.
    pub fn wait(&self, time: Duration) -> bool {
        let stopped = self.stopped.lock().unwrap_or_else(PoisonError::into_inner);
        let (stopped, _) = self
            .wake
            .wait_timeout_while(stopped, time, |stopped| !*stopped)
            .unwrap_or_else(PoisonError::into_inner);
        *stopped
    }
}

/// Runs the probe on a server and returns what it printed. A trait, so
/// the tests use a fake and never reach a real server.
pub trait Runner: Send + Sync {
    fn run(&self, host: &str, script: &str) -> Result<String, String>;
}

/// The real one: Windows' ssh.
pub struct Ssh;

impl Runner for Ssh {
    fn run(&self, host: &str, script: &str) -> Result<String, String> {
        probe::run(host, script)
    }
}

/// What the window shows of one server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HostView {
    /// When the last call ended, in the PC's Unix ms; None before.
    pub checked: Option<u64>,
    pub online: bool,
    /// When the server last answered.
    pub last_seen: Option<u64>,
    pub cpu: Option<u8>,
    pub ram: Option<u8>,
    /// MemTotal and MemAvailable, in kB.
    pub mem: Option<(u64, u64)>,
    pub health: super::reply::Health,
    /// Its chats, as last known; kept while it is offline.
    pub chats: Vec<Chat>,
    /// The finished replies of each chat, by the chat's id, oldest first,
    /// with their times in the PC's clock.
    pub replies: HashMap<String, Vec<Reply>>,
    /// The running `claude` processes, as last known.
    pub claude: Vec<Proc>,
    /// The five busiest processes, as last known.
    pub busiest: Vec<Proc>,
    /// Failed and the user's own services and containers, as last known.
    pub services: Vec<Service>,
    /// The server's home folder.
    pub home: Option<String>,
    /// The jobs under the home folder, as last known.
    pub jobs: Vec<RawJob>,
    /// systemd's data of the units asked about, in the PC's clock.
    pub units: Vec<UnitInfo>,
}

/// The transcripts already read from one server, by folder.
pub type Cache = HashMap<String, (RawChat, Parsed)>;

pub type Views = Arc<Mutex<HashMap<String, HostView>>>;

/// The servers being read now, across every poller.
static BUSY: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn take_busy(host: &str) -> bool {
    let Ok(mut busy) = BUSY.lock() else {
        return false;
    };
    if busy.iter().any(|h| h == host) {
        return false;
    }
    busy.push(host.to_string());
    true
}

fn end_busy(host: &str) {
    if let Ok(mut busy) = BUSY.lock() {
        busy.retain(|h| h != host);
    }
}

/// The user units to ask systemd about, by server: the units PC chats
/// started, written by the window.
pub type Asks = Arc<Mutex<HashMap<String, Vec<String>>>>;

/// The script for a server, told which transcripts it need not send and
/// which units to print systemd's data of; `cold_ms` sets how old a
/// transcript may be and still be listed, except those in `kept`.
pub fn script_for(cache: &Cache, units: &[String], kept: &[String], cold_ms: u64) -> String {
    let known: Vec<(String, u64, u64)> = cache
        .values()
        .map(|(raw, _)| (raw.dir.clone(), raw.mtime, raw.size))
        .collect();
    probe::script_keeping(&known, units, kept, cold_ms)
}

/// Puts one call's result into the server's view. A failed call keeps
/// the chats as last known and marks the server offline.
pub fn take_reply(
    server: &str,
    result: Result<String, String>,
    cache: &mut Cache,
    view: &mut HostView,
    (now, cold_ms): (u64, u64),
) {
    view.checked = Some(now);
    let Some(reply) = result.ok().as_deref().and_then(reply::parse) else {
        view.online = false;
        return;
    };
    view.online = true;
    view.last_seen = Some(now);
    view.cpu = reply.cpu;
    view.ram = reply.ram();
    view.mem = reply.mem;
    view.health = reply.health.clone();
    view.claude = reply.claude.clone();
    view.busiest = reply.busiest.clone();
    view.services = reply.services.clone();
    view.home = reply.home.clone();
    view.jobs = reply.jobs.clone();
    let offset = now as i64 - (reply.now as i64).saturating_mul(1000);
    let shift = |at: Option<u64>| at.and_then(|at| u64::try_from(at as i64 + offset).ok());
    view.units = reply
        .units
        .iter()
        .map(|unit| UnitInfo {
            started: shift(unit.started),
            ended: shift(unit.ended),
            ..unit.clone()
        })
        .collect();
    let running = Running {
        rc: &reply.rc,
        procs: &reply.procs,
        rc_failed: &reply.rc_failed,
    };
    let mut listed = HashSet::new();
    let mut chats = Vec::new();
    let mut replies = HashMap::new();
    for raw in &reply.chats {
        let parsed = match &raw.tail {
            Some(bytes) => status::parse_tail(bytes, raw.size <= probe::TAIL_BYTES),
            None => match cache.get(&raw.dir) {
                Some((_, parsed)) => parsed.clone(),
                // Told "same" for a file never read: wait for the next call.
                None => continue,
            },
        };
        listed.insert(raw.dir.clone());
        replies.insert(
            format!("{server}/{}", raw.dir),
            in_pc_clock(&parsed.replies, reply.now * 1000, now),
        );
        let meta = RawChat {
            tail: None,
            ..raw.clone()
        };
        chats.push(status::chat(
            server,
            &meta,
            &parsed,
            &running,
            reply.now * 1000,
            (now, cold_ms),
        ));
        cache.insert(raw.dir.clone(), (meta, parsed));
    }
    cache.retain(|dir, _| listed.contains(dir));
    let ready = status::ready_chats(
        server,
        reply.home.as_deref(),
        &running,
        &reply.ready,
        &chats,
        reply.now * 1000,
        now,
    );
    chats.extend(ready);
    chats.sort_by_key(|chat| std::cmp::Reverse(chat.created));
    view.chats = chats;
    view.replies = replies;
}

/// Replies with their times moved from the server's clock to the PC's, so
/// a server clock that is off does not matter.
fn in_pc_clock(replies: &[Reply], server_now: u64, now: u64) -> Vec<Reply> {
    replies
        .iter()
        .map(|reply| Reply {
            at: now.saturating_sub(server_now.saturating_sub(reply.at)),
            text: reply.text.clone(),
        })
        .collect()
}

/// Reads the servers on threads of their own until dropped.
pub struct Poller {
    stop: Arc<Stop>,
    pub views: Views,
    pub asks: Asks,
    /// How many answers were taken into `views`.
    pub reads: Arc<AtomicU64>,
}

impl Poller {
    /// Starts one thread per server. `wake` asks the window to paint.
    pub fn start(
        servers: &[String],
        runner: Arc<dyn Runner>,
        wake: Arc<dyn Fn() + Send + Sync>,
        cold: &super::super::cold::Shared,
    ) -> Self {
        let stop = Arc::new(Stop::default());
        let views: Views = Arc::default();
        let asks: Asks = Arc::default();
        let reads: Arc<AtomicU64> = Arc::default();
        for name in servers {
            let (server, runner, wake) = (name.clone(), runner.clone(), wake.clone());
            let (stop, views, asks) = (stop.clone(), views.clone(), asks.clone());
            let (cold, reads) = (cold.clone(), reads.clone());
            let spawned = std::thread::Builder::new()
                .name(format!("deck-server-{server}"))
                .spawn(move || {
                    poll(
                        &server,
                        &*runner,
                        &*wake,
                        &stop,
                        (&views, &asks, &cold, &reads),
                    )
                });
            if let Err(err) = spawned {
                log::warn!("Fleet: could not start reading {name}: {err}");
            }
        }
        Poller {
            stop,
            views,
            asks,
            reads,
        }
    }
}

impl Drop for Poller {
    fn drop(&mut self) {
        self.stop.set();
    }
}

fn poll(
    server: &str,
    runner: &dyn Runner,
    wake: &dyn Fn(),
    stop: &Stop,
    (views, asks, cold, reads): (&Views, &Asks, &super::super::cold::Shared, &AtomicU64),
) {
    let mut cache = Cache::new();
    while !stop.is_set() {
        if !take_busy(server) {
            // A call from before the window closed still runs.
            stop.wait(STEP);
            continue;
        }
        let units = asks
            .lock()
            .ok()
            .and_then(|asks| asks.get(server).cloned())
            .unwrap_or_default();
        let kept = crate::plugins::fleet::keep::server_dirs(server);
        let result = runner.run(server, &script_for(&cache, &units, &kept, cold.get()));
        end_busy(server);
        if stop.is_set() {
            return;
        }
        if let Ok(mut views) = views.lock() {
            let view = views.entry(server.to_string()).or_default();
            let now = (claude_sessions::now_ms(), cold.get());
            take_reply(server, result, &mut cache, view, now);
        }
        reads.fetch_add(1, Ordering::SeqCst);
        wake();
        let ended = Instant::now();
        loop {
            let waited = ended.elapsed();
            if due(waited, crate::core::clock::input_idle_ms()) {
                break;
            }
            if stop.wait(EVERY.saturating_sub(waited).max(LOOK)) {
                return;
            }
        }
    }
}
