//! Finding the files, noticing a change, and a file that is being written.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::super::read::{light, read, Cache, Part, FILE, LARGEST, QUEUE};
use super::super::{answer, Want};
use super::{PLAIN, TRACKS};
use crate::plugins::fleet::tasks::read::key;

/// A project's folder that goes away with the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("fleet-roadmap-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("docs")).expect("a folder");
        Self(folder)
    }

    /// Writes a file that was last changed `ago` seconds ago.
    fn write(&self, file: &str, text: &str, ago: u64) {
        let file = self.0.join(file);
        std::fs::create_dir_all(file.parent().expect("a parent")).expect("a folder");
        std::fs::write(&file, text).expect("written");
        let at = SystemTime::now() - Duration::from_secs(ago);
        let opened = std::fs::File::options().write(true).open(&file);
        opened
            .and_then(|file| file.set_modified(at))
            .expect("a time");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stages(home: &Path, cache: &mut Cache, now: SystemTime) -> Option<usize> {
    let loaded = read(home, cache, now).loaded?;
    let roadmap = loaded.roadmap.get()?;
    Some(roadmap.stages().count())
}

#[test]
fn a_changed_file_is_read_again_and_no_other() {
    let folder = Folder::new("change");
    let (home, now) = (&folder.0, SystemTime::now());
    folder.write(FILE, PLAIN, 60);
    folder.write(QUEUE, "## Queue\n### Q1. A\n- State: ready\n", 60);
    folder.write(
        "docs\\goal-plans\\2026-12-01-g2.md",
        "# Goal plan G2 'B'\n> **Active**\n",
        60,
    );
    folder.write(
        "docs\\roadmap-history.md",
        "# History\n## v2 \u{2014} x\n## v11 \u{2014} y\n",
        60,
    );
    let mut cache = Cache::default();
    let first = read(home, &mut cache, now).loaded.expect("read");
    assert_eq!(cache.parsed, 4);
    assert_eq!(first.version, Some(11));
    assert_eq!(first.goal.get().map(|goal| &goal.name[..]), Some("B"));
    assert_eq!(first.queue.get().map(|queue| queue.tasks.len()), Some(1));
    assert_eq!(first.logs, Part::Missing);
    let again = read(home, &mut cache, now).loaded.expect("read");
    assert!(std::sync::Arc::ptr_eq(&first, &again), "nothing changed");
    assert_eq!(cache.parsed, 4);
    folder.write(QUEUE, "## Queue\n", 30);
    let after = read(home, &mut cache, now).loaded.expect("read");
    assert_eq!(cache.parsed, 5, "only the queue");
    assert_eq!(after.queue.get().map(|queue| queue.tasks.len()), Some(0));
}

#[test]
fn a_missing_file_leaves_its_part_out_and_an_odd_one_says_so() {
    let folder = Folder::new("missing");
    let (home, now) = (&folder.0, SystemTime::now());
    let mut cache = Cache::default();
    assert!(!light(home, &mut cache, now).has);
    let found = read(home, &mut cache, now);
    assert!(!found.has && found.loaded.is_none());
    folder.write(FILE, "# Nothing here\n", 60);
    let light = light(home, &mut cache, now);
    assert_eq!((light.has, light.goal), (true, None), "nobody knows");
    let loaded = read(home, &mut cache, now).loaded.expect("read");
    assert_eq!(loaded.roadmap, Part::Unread);
    assert_eq!(
        (&loaded.queue, &loaded.goal),
        (&Part::Missing, &Part::Missing)
    );
    folder.write(QUEUE, "a letter\n", 60);
    folder.write("docs\\goal-plans\\a.md", "a letter\n", 60);
    let month = crate::core::clock::local_iso(now);
    let log = format!("docs\\agents-tasks-log\\{}.md", &month[..7]);
    folder.write(&log, "# Log\n## Q1. A\n- Taken: today\n", 60);
    let loaded = read(home, &mut cache, now).loaded.expect("read");
    assert_eq!(
        (&loaded.queue, &loaded.goal),
        (&Part::Unread, &Part::Unread)
    );
    assert_eq!(loaded.logs, Part::Unread, "no entry has a date");
    let huge = "a".repeat(LARGEST as usize + 1);
    folder.write(FILE, &format!("{PLAIN}{huge}"), 50);
    let loaded = read(home, &mut cache, now).loaded.expect("read");
    assert_eq!(loaded.roadmap, Part::Unread, "too large");
}

#[test]
fn a_file_that_is_being_written_keeps_what_it_said() {
    let folder = Folder::new("writing");
    let (home, now) = (&folder.0, SystemTime::now());
    folder.write(FILE, PLAIN, 60);
    let mut cache = Cache::default();
    assert_eq!(stages(home, &mut cache, now), Some(5));
    // Half of the new text is there.
    folder.write(FILE, "# Roadmap\n\n## Stage 1: A\n", 0);
    let half = read(home, &mut cache, SystemTime::now());
    assert!(half.soon, "it is looked at again soon");
    assert_eq!(stages(home, &mut cache, SystemTime::now()), Some(5));
    folder.write(FILE, TRACKS, 0);
    let later = SystemTime::now() + Duration::from_secs(3);
    assert_eq!(stages(home, &mut cache, later), Some(7));
    // A file that is replaced is gone for a moment.
    folder.write(QUEUE, "## Queue\n", 60);
    read(home, &mut cache, later);
    std::fs::remove_file(home.join(QUEUE)).expect("removed");
    let gone = read(home, &mut cache, later);
    assert!(gone.soon && gone.loaded.expect("read").queue != Part::Missing);
    let gone = read(home, &mut cache, later).loaded.expect("read");
    assert_eq!(gone.queue, Part::Missing, "it stays away");
    std::fs::remove_file(home.join(FILE)).expect("removed");
    assert!(read(home, &mut cache, later).has, "once more");
    let gone = read(home, &mut cache, later);
    assert!(!gone.has && gone.loaded.is_none());
}

#[test]
fn the_newest_copy_of_the_worktrees_is_read() {
    let main = Folder::new("main");
    let tree = Folder::new("tree");
    main.write(FILE, PLAIN, 5);
    tree.write(FILE, &TRACKS.replace("2026-12-20", "2026-12-16"), 1);
    let link = main.0.join(".git\\worktrees\\t");
    std::fs::create_dir_all(&link).expect("a folder");
    let git = tree.0.join(".git").to_string_lossy().replace('\\', "/");
    std::fs::write(link.join("gitdir"), git).expect("written");
    let later = SystemTime::now() + Duration::from_secs(9);
    let mut cache = Cache::default();
    let count = |cache: &mut Cache| stages(&main.0, cache, later);
    assert_eq!(
        count(&mut cache),
        Some(5),
        "the later date, not the newer file"
    );
    tree.write(FILE, TRACKS, 1);
    assert_eq!(
        count(&mut cache),
        Some(5),
        "the copies are compared now and then"
    );
    let mut cache = Cache::default();
    assert_eq!(count(&mut cache), Some(7));
}

#[test]
fn a_look_for_the_pages_name_reads_the_roadmap_and_the_goals_once() {
    let folder = Folder::new("name");
    let plan = "docs\\goal-plans\\2026-12-01-g2.md";
    folder.write(FILE, PLAIN, 60);
    folder.write(QUEUE, "## Queue\n", 60);
    folder.write(plan, "# Goal plan G2 'B'\n> **Active**\n", 60);
    let mut cache = Cache::default();
    let want = |full: bool| Want {
        of: key(&folder.0),
        folder: folder.0.clone(),
        home: Some(folder.0.clone()),
        full,
    };
    for _ in 0..2 {
        let name = answer(want(false), false, &mut cache);
        assert!(name.has && name.loaded.is_none());
        assert_eq!((name.goal, cache.parsed), (Some(true), 2));
    }
    let page = answer(want(true), false, &mut cache);
    assert_eq!((page.goal, cache.parsed), (Some(true), 3), "and the queue");
    let goal = |answer: &super::super::Answer| {
        let loaded = answer.loaded.as_ref().expect("read");
        loaded.goal.get().map(|goal| goal.name.clone())
    };
    assert_eq!(goal(&page).as_deref(), Some("B"));
    folder.write(plan, "# Goal plan G2 'B'\n> **Paused**\n", 30);
    let name = answer(want(false), false, &mut cache);
    assert_eq!((name.goal, cache.parsed), (Some(false), 4));
    let page = answer(want(true), false, &mut cache);
    assert_eq!((page.goal, cache.parsed), (Some(false), 4));
    assert_eq!(goal(&page), None, "what the light look read is in the page");
    std::fs::remove_dir_all(folder.0.join("docs")).expect("removed");
    answer(want(false), false, &mut cache);
    let gone = answer(want(false), true, &mut cache);
    assert_eq!((gone.has, gone.goal), (false, None));
}
