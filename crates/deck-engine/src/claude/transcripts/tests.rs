use super::*;
use crate::claude::jobs::tests::{end, scan, start, NOW};
use crate::claude::turns::End;

#[test]
fn a_shorter_file_starts_over() {
    let dir = std::env::temp_dir().join(format!("wincraft-jobs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.jsonl");
    std::fs::write(&path, format!("{}{}", start("b1"), start("b2"))).unwrap();
    let mut entry = Entry::default();
    read_new(&path, &mut entry, NOW, &mut no_limit()).unwrap();
    assert_eq!(entry.scan.running(NOW).0, 2);
    std::fs::write(&path, start("b3")).unwrap();
    read_new(&path, &mut entry, NOW, &mut no_limit()).unwrap();
    assert_eq!(entry.scan.running(NOW).0, 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn windowdeck_and_claudedeck_want_their_chats_side_by_side() {
    let all = Transcripts::default();
    all.want(vec!["a".into(), "b".into()]);
    all.want_for_deck(vec!["b".into(), "c".into()]);
    assert_eq!(all.wanted(), vec!["a", "b", "c"]);
    all.want_for_deck(Vec::new());
    assert_eq!(all.wanted(), vec!["a", "b"]);
    all.want(Vec::new());
    assert!(all.wanted().is_empty());
}

#[test]
fn the_job_count_stays_while_a_read_runs() {
    let entry = Entry {
        scan: scan(&start("keep1")),
        caught_up: true,
        ..Entry::default()
    };
    let all = Transcripts::default();
    all.publish_open(&HashMap::from([("chat-keep".to_string(), entry)]));
    // A long read holds the reader's own state; the count must not drop.
    let _held = lock(&all.read);
    assert_eq!(all.running("chat-keep", NOW).0, 1);
}

/// A folder of its own, empty, removed at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir =
            std::env::temp_dir().join(format!("deck-transcripts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("folder")).unwrap();
        Scratch(dir)
    }

    fn chat(&self, id: &str) -> PathBuf {
        self.0.join("folder").join(format!("{id}.jsonl"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

static GO_ON: AtomicBool = AtomicBool::new(false);

#[test]
fn only_wanted_chats_are_read_and_a_chat_no_longer_wanted_is_forgotten() {
    let projects = Scratch::new("wanted");
    std::fs::write(projects.chat("a"), start("b1")).unwrap();
    std::fs::write(projects.chat("b"), start("b2")).unwrap();
    let all = Transcripts::default();
    all.refresh(&projects.0, NOW, &GO_ON);
    assert_eq!(all.running("a", NOW).0, 0, "nobody asked for it");
    all.want_for_deck(vec!["a".into(), "missing".into()]);
    all.refresh(&projects.0, NOW, &GO_ON);
    assert_eq!(all.running("a", NOW).0, 1);
    assert!(all.turn("a").is_some() && all.replies("a").is_some());
    assert!(all.turn("b").is_none() && all.launches("b").is_none());
    all.want_for_deck(Vec::new());
    all.refresh(&projects.0, NOW, &GO_ON);
    assert_eq!(all.running("a", NOW).0, 0);
    assert!(all.turn("a").is_none() && lock(&all.read).is_empty());
}

#[test]
fn a_stopped_refresh_reads_no_more_and_keeps_what_was_shown() {
    let projects = Scratch::new("stop");
    std::fs::write(projects.chat("a"), start("b1")).unwrap();
    let all = Transcripts::default();
    all.want(vec!["a".into()]);
    all.refresh(&projects.0, NOW, &GO_ON);
    std::fs::write(projects.chat("a"), start("b1") + &start("b2")).unwrap();
    all.refresh(&projects.0, NOW, &AtomicBool::new(true));
    assert_eq!(all.running("a", NOW).0, 1);
    all.refresh(&projects.0, NOW, &GO_ON);
    assert_eq!(all.running("a", NOW).0, 2);
}

#[test]
fn a_transcript_longer_than_one_chunk_is_read_whole() {
    let filler = format!(
        "{{\"type\":\"progress\",\"text\":\"{}\"}}\n",
        "x".repeat(4000)
    );
    let mut text = start("early");
    while text.len() < READ_CHUNK * 2 + 777 {
        text.push_str(&filler);
    }
    text.push_str(&start("late"));
    text.push_str(&end("early", "completed"));
    let path =
        std::env::temp_dir().join(format!("wincraft-jobs-chunk-{}.jsonl", std::process::id()));
    std::fs::write(&path, &text).unwrap();
    let mut entry = Entry::default();
    let read = read_new(&path, &mut entry, NOW, &mut no_limit());
    let _ = std::fs::remove_file(&path);
    read.unwrap();
    assert_eq!(entry.scan.offset(), text.len() as u64);
    assert_eq!(entry.scan.running(NOW).0, 1, "only the late job runs");
}

#[test]
fn a_first_read_stops_at_its_budget_and_goes_on_later() {
    let dir = std::env::temp_dir().join(format!("wincraft-budget-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.jsonl");
    let line = format!("{}\n", "x".repeat(READ_CHUNK - 1));
    std::fs::write(&path, line.repeat(3)).unwrap();
    let mut entry = Entry::default();
    let mut budget = READ_CHUNK as u64;
    read_new(&path, &mut entry, NOW, &mut budget).unwrap();
    assert_eq!(budget, 0);
    assert!(!entry.caught_up);
    assert_eq!(entry.scan.offset(), READ_CHUNK as u64);
    // A spent budget reads nothing more of a file not caught up.
    read_new(&path, &mut entry, NOW, &mut budget).unwrap();
    assert_eq!(entry.scan.offset(), READ_CHUNK as u64);
    let mut more = u64::MAX;
    read_new(&path, &mut entry, NOW, &mut more).unwrap();
    assert!(entry.caught_up);
    // Once caught up, what is appended is read even with no budget left.
    std::fs::write(&path, line.repeat(4)).unwrap();
    let mut none = 0;
    read_new(&path, &mut entry, NOW, &mut none).unwrap();
    assert_eq!(entry.scan.offset(), 4 * READ_CHUNK as u64);
    std::fs::remove_dir_all(&dir).ok();
}

fn no_limit() -> u64 {
    u64::MAX
}

#[test]
fn a_first_read_starts_at_a_line_near_the_end() {
    let dir = std::env::temp_dir().join(format!("wincraft-window-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.jsonl");
    let filler = format!(
        "{{\"type\":\"progress\",\"text\":\"{}\"}}\n",
        "x".repeat(4000)
    );
    let mut text = start("too-old");
    while (text.len() as u64) < FIRST_WINDOW + 10_000 {
        text.push_str(&filler);
    }
    text.push_str(&start("recent"));
    std::fs::write(&path, &text).unwrap();
    let mut entry = Entry::default();
    read_new(&path, &mut entry, NOW, &mut no_limit()).unwrap();
    assert!(entry.caught_up);
    assert_eq!(entry.scan.offset(), text.len() as u64);
    // Only the job in the window is seen; the old one was never read.
    assert_eq!(entry.scan.running(NOW).0, 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_last_line_bigger_than_the_window_keeps_the_known_turn() {
    let dir = std::env::temp_dir().join(format!("wincraft-big-line-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.jsonl");
    let big = format!(
        "{{\"type\":\"progress\",\"text\":\"{}\"}}\n",
        "x".repeat(FIRST_WINDOW as usize + 10)
    );
    std::fs::write(&path, format!("{}{big}", start("old"))).unwrap();
    let mut entry = Entry::default();
    read_new(&path, &mut entry, NOW, &mut no_limit()).unwrap();
    assert!(entry.caught_up);
    assert!(entry.tail.is_empty());
    let known = Turn {
        end: End::Replied,
        text: Some("Done.".into()),
        ..Turn::default()
    };
    assert_eq!(turn_or_known(&entry.tail, Some(known.clone())), known);
    // With nothing known, the empty turn is all there is.
    assert_eq!(turn_or_known(&entry.tail, None), Turn::default());
    std::fs::remove_dir_all(&dir).ok();
}
