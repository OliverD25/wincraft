//! Values that the browser moved into files of their own.

use std::fs;

use super::super::moved_values;
use super::made_up::*;
use super::writers::{entry_key, log, note, objects, payload, Write};
use crate::spaces::Spaces;

const NAME: &str = "Bakery newsletter";

fn names(spaces: Spaces) -> Vec<String> {
    found(spaces).into_iter().map(|space| space.name).collect()
}

fn put(app: &App, writes: &[Write]) {
    app.put("000001.log", &log(&[&[database()], writes].concat()));
}

#[test]
fn a_moved_value_reads_packed_or_not() {
    for packed in [true, false] {
        let app = App::new();
        put(
            &app,
            &moved(&app, 2, BAKERY, &plain(1.0, NAME), 0x9c, packed),
        );
        assert_eq!(names(app.reader().read()), [NAME]);
        let counts = moved_values(app.0.clone()).expect("counts");
        assert_eq!((counts.values, counts.files, counts.unpacked), (1, 1, 1));
    }
}

#[test]
fn the_note_says_which_object_of_the_entry_it_is() {
    let app = App::new();
    let bytes = payload(&plain(1.0, NAME), true);
    app.put_moved(0x23884, &bytes);
    let list = objects(&[(0x23883, 3), (0x23884, bytes.len())]);
    put(
        &app,
        &[
            (
                2,
                entry_key(6, &format!("project:{BAKERY}")),
                Some(note(bytes.len(), 1)),
            ),
            (3, files_key(BAKERY), Some(list)),
        ],
    );
    assert_eq!(names(app.reader().read()), [NAME]);
}

#[test]
fn a_file_that_is_gone_or_of_another_size_or_no_longer_listed_is_not_decoded() {
    let unreadable = Spaces::Unreadable("no project entry can be decoded".to_string());
    let app = App::new();
    let writes = moved(&app, 2, BAKERY, &plain(1.0, NAME), 0x9c, true);
    put(&app, &writes);
    let path = app.moved_file(0x9c);
    let bytes = fs::read(&path).expect("the moved value");
    fs::remove_file(&path).expect("remove");
    assert_eq!(app.reader().read(), unreadable);
    app.put_moved(0x9c, &bytes[..bytes.len() - 1]);
    assert_eq!(app.reader().read(), unreadable);
    app.put_moved(0x9c, &bytes);
    put(&app, &[writes[0].clone(), (9, files_key(BAKERY), None)]);
    assert_eq!(app.reader().read(), unreadable);
}

#[test]
fn a_project_that_cannot_be_decoded_keeps_its_row_for_three_reads() {
    let app = App::new();
    let [value, list] = moved(&app, 2, BAKERY, &plain(1.0, NAME), 0x9c, true);
    let garden = entry(4, GARDEN, &plain(1.0, "Garden shop website"));
    put(&app, &[value.clone(), list.clone(), garden.clone()]);
    let mut reader = app.reader();
    let both = [NAME, "Garden shop website"];
    assert_eq!(names(reader.read()), both);

    let path = app.moved_file(0x9c);
    let bytes = fs::read(&path).expect("the moved value");
    fs::remove_file(&path).expect("remove");
    // A new write makes the reader look again.
    let newer = entry(9, GARDEN, &plain(2.0, "Garden shop website"));
    put(
        &app,
        &[value.clone(), list.clone(), garden.clone(), newer.clone()],
    );
    for _ in 0..3 {
        assert_eq!(names(reader.read()), both);
    }
    assert_eq!(names(reader.read()), ["Garden shop website"]);
    assert_eq!(names(app.reader().read()), ["Garden shop website"]);

    app.put_moved(0x9c, &bytes);
    put(&app, &[value, list, garden]);
    assert_eq!(names(reader.read()), both);
}
