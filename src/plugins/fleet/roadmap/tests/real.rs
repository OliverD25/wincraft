//! The parser on real projects, by hand and read only:
//! `FLEET_ROADMAPS=<file with one docs\roadmap.md a line>`
//! `cargo test --release --lib real_roadmaps -- --ignored --nocapture`.
//! It prints counts alone, no names and no texts: this repository is public.
//! `<list>.found`, beside the list, gets which copy each count is of, and the counts of each stage.

use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use super::super::read::{read, Cache, Loaded, Part};
use super::super::stages::{Stage, Status};
use super::super::view::{build, Tone};

pub fn homes() -> Vec<PathBuf> {
    let list = std::env::var("FLEET_ROADMAPS").expect("FLEET_ROADMAPS names a list");
    let list = std::fs::read_to_string(list).expect("the list");
    let up = |line: &str| {
        Path::new(line.trim())
            .parent()?
            .parent()
            .map(Path::to_path_buf)
    };
    list.lines().filter_map(up).collect()
}

fn word<T>(part: &Part<T>) -> &'static str {
    match part {
        Part::Missing => "none",
        Part::Unread => "unread",
        Part::Is(_) => "read",
    }
}

fn counted(loaded: &Loaded, now: u64) -> String {
    let stages: Vec<_> = loaded
        .roadmap
        .get()
        .map(|roadmap| roadmap.stages().collect())
        .unwrap_or_default();
    let of = |is: fn(&Status) -> bool| stages.iter().filter(|stage| is(&stage.status)).count();
    let view = build(loaded, &None, now);
    let lane = |tone| {
        let lane = view.lanes.iter().find(|lane| lane.tone == tone);
        lane.map_or("-".to_string(), |lane| lane.count.to_string())
    };
    let goal = loaded.goal.get().and_then(|goal| goal.done);
    let strip = view.now(None);
    // The kind of the line alone: a name would tell whose project it is.
    let idle = view.idle.as_deref().map_or("-", |line| {
        let kinds = ["Goal waits until", "Goal waits", "Goal paused", "Last goal"];
        let kind = kinds.iter().find(|kind| line.starts_with(**kind));
        kind.copied().unwrap_or("no plan yet")
    });
    let points = strip
        .first()
        .map_or((0, 0), |(_, card)| (card.met, card.total));
    format!(
        "tracks {} stages {} done {} current {} planned {} draft {} dropped {} other {} points {} ticks {} | strip {} of {}/{} idle {} | goal {} {:?} queue {} ready {} work {} logs {} week {}",
        view.rows.len(),
        stages.len(),
        of(|s| *s == Status::Done),
        of(|s| *s == Status::Current),
        of(|s| *s == Status::Planned),
        of(|s| *s == Status::Draft),
        of(|s| *s == Status::Dropped),
        of(|s| matches!(s, Status::Other(_))),
        stages.iter().map(|stage| stage.total).sum::<usize>(),
        stages.iter().map(|stage| stage.met).sum::<usize>(),
        strip.len(),
        points.0,
        points.1,
        idle,
        word(&loaded.goal),
        goal,
        word(&loaded.queue),
        lane(Tone::Ready),
        lane(Tone::Work),
        word(&loaded.logs),
        lane(Tone::Done),
    )
}

#[test]
#[ignore]
fn real_roadmaps() {
    let now = crate::core::clock::now_ms();
    let mut slowest = 0;
    let mut of = String::new();
    for (at, home) in homes().iter().enumerate() {
        let mut cache = Cache::default();
        let start = Instant::now();
        let found = read(home, &mut cache, SystemTime::now());
        let first = start.elapsed().as_micros();
        let start = Instant::now();
        read(home, &mut cache, SystemTime::now());
        let again = start.elapsed().as_micros();
        slowest = slowest.max(first);
        let Some(loaded) = found.loaded else {
            println!("{at}: no roadmap");
            continue;
        };
        let counted = counted(&loaded, now);
        println!("{at}: {counted} | {first} us, again {again} us");
        let one = |stage: &Stage| format!("{}={}/{}", stage.id, stage.met, stage.total);
        let stages = loaded
            .roadmap
            .get()
            .map(|all| all.stages().map(one).collect::<Vec<_>>());
        let stages = stages.unwrap_or_default().join(" ");
        of.push_str(&format!("{}\t{counted}\t{stages}\n", loaded.file.display()));
    }
    println!("the slowest: {slowest} us");
    let list = std::env::var("FLEET_ROADMAPS").expect("the list");
    std::fs::write(format!("{list}.found"), of).expect("written");
}
