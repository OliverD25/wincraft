mod made_up;
mod moved;
mod names;
mod rough;
mod writers;

use std::time::Duration;

use made_up::*;
use writers::{entry_key, log, table, text, J};

use super::tree;
use super::v8;
use crate::spaces::{Doing, Spaces};

fn names(app: &App) -> Vec<String> {
    found(app.reader().read())
        .into_iter()
        .map(|space| space.name)
        .collect()
}

#[test]
fn the_newest_write_counts_over_older_ones_and_over_a_deletion() {
    let app = App::new();
    app.put(
        "000002.ldb",
        &table(&[
            database(),
            entry(5, GARDEN, &plain(10.0, "Old garden")),
            entry(6, BAKERY, &plain(10.0, "Bakery newsletter")),
        ]),
    );
    let deleted = (9, entry_key(6, &format!("project:{BAKERY}")), None);
    app.put(
        "000003.log",
        &log(&[
            entry(8, GARDEN, &plain(20.0, "Garden shop website")),
            deleted,
        ]),
    );
    assert_eq!(names(&app), ["Garden shop website"]);
}

#[test]
fn a_write_after_a_deletion_brings_the_project_back() {
    let app = App::new();
    let deleted = (5, entry_key(6, &format!("project:{BAKERY}")), None);
    app.put("000002.ldb", &table(&[database(), deleted]));
    app.put(
        "000003.log",
        &log(&[entry(7, BAKERY, &plain(1.0, "Bakery newsletter"))]),
    );
    assert_eq!(names(&app), ["Bakery newsletter"]);
}

#[test]
fn a_record_split_over_log_blocks_is_put_together() {
    let app = App::new();
    // Letters in no order, so that packing does not make them short.
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let long: String = (0..90_000)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            char::from(b'a' + (seed % 26) as u8)
        })
        .collect();
    let chat = vec![said("2026-01-01T00:00:00Z", &long)];
    let session = coordinator("Garden shop website", "idle", "", "");
    let value = value(1.0, vec![session], Vec::new(), chat);
    let bytes = log(&[database(), entry(2, GARDEN, &value)]);
    assert!(bytes.len() > 2 * 32768);
    app.put("000001.log", &bytes);
    assert_eq!(names(&app), ["Garden shop website"]);
}

#[test]
fn a_name_of_two_byte_letters_reads_whole_and_the_order_ignores_case() {
    let app = App::new();
    app.put(
        "000001.log",
        &log(&[
            database(),
            entry(2, GARDEN, &plain(1.0, "Сад і город")),
            entry(3, BAKERY, &plain(1.0, "bakery newsletter")),
            entry(4, "chan_01ThirdOne", &plain(1.0, "Café site")),
        ]),
    );
    assert_eq!(
        names(&app),
        ["bakery newsletter", "Café site", "Сад і город"]
    );
}

fn rows_of_every_state() -> Vec<J> {
    vec![
        thread(
            "cmsg_01WorksOld",
            "working",
            "2026-01-02T10:00:00.5Z",
            "Old work",
        ),
        thread("cmsg_01Quiet1", "idle", "2026-01-09T10:00:00Z", "Quiet"),
        thread(
            "cmsg_01AsksOld",
            "needs_input",
            "2026-01-01T10:00:00Z",
            "Old question",
        ),
        thread(
            "cmsg_01WorksNew",
            "working",
            "2026-01-03T10:00:00Z",
            "New work",
        ),
        thread(
            "cmsg_01AsksNew",
            "needs_input",
            "2026-01-02T10:00:00.487752+02:00",
            "New question",
        ),
        thread("cmsg_x/../y", "working", "2026-01-03T10:00:00Z", "Bad id"),
    ]
}

#[test]
fn threads_that_wait_come_first_and_dense_and_sparse_arrays_read_alike() {
    for sparse in [false, true] {
        let array = |items| {
            if sparse {
                J::Sparse(items)
            } else {
                J::Array(items)
            }
        };
        let mut session = coordinator("Garden shop website", "idle", "", "");
        if let J::Object(properties) = &mut session {
            properties[1].1 = array(vec![text("x"), text("hearth-overview")]);
        }
        let value = J::Object(vec![
            ("writtenAt", J::Num(1_800_000_000_000.0)),
            (
                "tree",
                J::Object(vec![
                    ("kind", text("code_project")),
                    (
                        "sessions",
                        J::Object(vec![("sessions", array(vec![session]))]),
                    ),
                    (
                        "threadList",
                        J::Object(vec![("rows", array(rows_of_every_state()))]),
                    ),
                ]),
            ),
        ]);
        let app = App::new();
        app.put("000001.log", &log(&[database(), entry(2, GARDEN, &value)]));
        let space = found(app.reader().read()).remove(0);
        assert_eq!(space.id, GARDEN);
        assert_eq!(space.as_of, 1_800_000_000_000);
        // 2026-01-09 10:00:00 UTC, of a quiet thread, which has no row.
        assert_eq!(space.newest, Some(1_767_952_800_000));
        assert_eq!(space.link, "claude://code/project/chan_01GardenShop");
        let threads: Vec<(&str, Doing)> = space
            .threads
            .iter()
            .map(|thread| (thread.id.as_str(), thread.doing))
            .collect();
        assert_eq!(
            threads,
            [
                ("cmsg_01AsksNew", Doing::Asks),
                ("cmsg_01AsksOld", Doing::Asks),
                ("cmsg_01WorksNew", Doing::Works),
                ("cmsg_01WorksOld", Doing::Works),
            ]
        );
        assert_eq!(
            space.threads[0].link,
            "claude://code/project/chan_01GardenShop?thread=cmsg_01AsksNew"
        );
        // 2026-01-02 08:00:00.487 UTC.
        assert_eq!(space.threads[0].since, Some(1_767_340_800_487));
    }
}

#[test]
fn the_main_chat_says_whether_it_works_asks_or_rests() {
    for (worker, bucket, category, doing) in [
        ("running", "", "", Doing::Works),
        ("working", "blocked", "need_input", Doing::Works),
        ("requires_action", "", "", Doing::Asks),
        ("idle", "blocked", "", Doing::Asks),
        ("idle", "review_ready", "need_input", Doing::Asks),
        ("idle", "review_ready", "done", Doing::Idle),
        ("sleeping", "new_word", "other", Doing::Idle),
    ] {
        let app = App::new();
        let session = coordinator("Garden shop website", worker, bucket, category);
        let value = value(1.0, vec![session], Vec::new(), Vec::new());
        app.put("000001.log", &log(&[database(), entry(2, GARDEN, &value)]));
        assert_eq!(
            found(app.reader().read())[0].doing,
            doing,
            "{worker} {bucket}"
        );
    }
}

#[test]
fn a_project_asks_when_a_thread_asks_whatever_the_main_chat_does() {
    let one = |status| {
        vec![thread(
            "cmsg_01OneThread",
            status,
            "2026-01-02T10:00:00Z",
            "One",
        )]
    };
    for (worker, status, doing) in [
        ("running", "needs_input", Doing::Asks),
        ("idle", "needs_input", Doing::Asks),
        ("idle", "working", Doing::Idle),
        ("running", "idle", Doing::Works),
    ] {
        let app = App::new();
        let session = coordinator("Garden shop website", worker, "", "");
        let value = value(1.0, vec![session], one(status), Vec::new());
        app.put("000001.log", &log(&[database(), entry(2, GARDEN, &value)]));
        let space = &found(app.reader().read())[0];
        assert_eq!(space.doing, doing, "{worker} {status}");
    }
}

#[test]
fn what_cannot_be_named_or_linked_is_left_out_and_the_newest_account_counts() {
    let app = App::new();
    let nameless = value(1.0, Vec::new(), Vec::new(), Vec::new());
    let mut other_title = coordinator("x", "idle", "", "");
    if let J::Object(properties) = &mut other_title {
        properties[0].1 = text("Bakery newsletter");
    }
    let older_elsewhere = (
        9,
        entry_key(7, &format!("project:{GARDEN}")),
        Some(writers::stored(&plain(5.0, "Older name"))),
    );
    // Another origin's database of the same name, numbered 7.
    let mut origin = writers::database_key("claude-conversation-store");
    let last = origin
        .iter()
        .position(|&byte| byte == b'1')
        .expect("the origin");
    origin[last] = b'2';
    app.put(
        "000001.log",
        &log(&[
            database(),
            (2, origin, Some(vec![7])),
            entry(3, GARDEN, &plain(10.0, "Garden shop website")),
            older_elsewhere,
            entry(4, "chan_01Nameless", &nameless),
            entry(5, "chan_x", &plain(1.0, "Short id")),
            entry(6, "chan_bad/path1", &plain(1.0, "Bad id")),
            entry(
                7,
                BAKERY,
                &value(1.0, vec![other_title], Vec::new(), Vec::new()),
            ),
            (
                8,
                entry_key(6, &format!("chat_{}", "project:chan_01Another")),
                Some(vec![1]),
            ),
        ]),
    );
    assert_eq!(names(&app), ["Bakery newsletter", "Garden shop website"]);
}

#[test]
fn no_folder_no_database_and_no_project_are_all_empty() {
    let app = App::new();
    assert_eq!(app.reader().read(), Spaces::Found(Vec::new()));
    app.put(
        "000001.log",
        &log(&[entry(2, GARDEN, &plain(1.0, "Garden"))]),
    );
    assert_eq!(app.reader().read(), Spaces::Found(Vec::new()));
    app.put("000001.log", &log(&[database()]));
    assert_eq!(app.reader().read(), Spaces::Found(Vec::new()));
}

#[test]
fn an_unchanged_folder_is_not_read_again() {
    let app = App::new();
    let writes = [
        database(),
        entry(2, GARDEN, &plain(1.0, "Garden shop website")),
    ];
    app.put("000001.log", &log(&writes));
    let mut reader = app.reader();
    let first = reader.read();
    let path = app.database().join("000001.log");
    let changed = std::fs::metadata(&path).and_then(|about| about.modified());
    let changed = changed.expect("the file's time");
    // Other bytes of the same size at the same time: only a read would tell.
    app.put("000001.log", &vec![9; log(&writes).len()]);
    let file = std::fs::File::options()
        .write(true)
        .open(&path)
        .expect("open");
    file.set_modified(changed).expect("the old time");
    drop(file);
    assert_eq!(reader.read(), first);
    assert!(matches!(app.reader().read(), Spaces::Unreadable(_)));
    let file = std::fs::File::options()
        .write(true)
        .open(&path)
        .expect("open");
    file.set_modified(changed + Duration::from_secs(5))
        .expect("a new time");
    drop(file);
    assert_eq!(reader.read(), first, "the last good result");
}

#[test]
fn the_last_good_result_is_kept_for_three_reads() {
    let app = App::new();
    let writes = [
        database(),
        entry(2, GARDEN, &plain(1.0, "Garden shop website")),
    ];
    app.put("000001.log", &log(&writes));
    let mut reader = app.reader();
    let good = reader.read();
    app.put(
        "000001.log",
        &log(&[database(), (3, writes[1].1.clone(), Some(vec![1, 2]))]),
    );
    for _ in 0..3 {
        assert_eq!(reader.read(), good);
    }
    assert_eq!(
        reader.read(),
        Spaces::Unreadable("no project entry can be decoded".to_string())
    );
    app.put("000001.log", &log(&writes));
    assert_eq!(reader.read(), good);
}

#[test]
fn a_tree_without_its_thread_list_is_another_shape() {
    let app = App::new();
    let value = J::Object(vec![
        ("writtenAt", J::Num(1.0)),
        ("tree", J::Object(vec![("kind", text("code_project"))])),
    ]);
    app.put("000001.log", &log(&[database(), entry(2, GARDEN, &value)]));
    assert!(matches!(app.reader().read(), Spaces::Unreadable(_)));
    let bytes = writers::serialized(&value);
    let doc = v8::read(&bytes).ok().expect("a value");
    assert!(matches!(
        tree::project(GARDEN, doc.root()),
        Err(tree::Problem::Shape)
    ));
}
