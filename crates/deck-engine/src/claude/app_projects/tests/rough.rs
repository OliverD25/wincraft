//! Broken, cut and random bytes: an error at worst, never a panic.

use super::super::{leveldb, moved as away, snappy, v8};
use super::made_up::*;
use super::writers::{self, log, serialized, table, text, J};
use crate::spaces::Spaces;

fn full_value() -> J {
    let mut value = plain(1.0, "Garden shop website");
    if let J::Object(properties) = &mut value {
        properties.push((
            "more",
            J::Array(vec![
                J::Null,
                J::Bool(true),
                J::Int(-7),
                J::Date(5.0),
                J::Map(vec![text("k"), J::Int(1)]),
                J::Set(vec![text("s")]),
                J::Sparse(vec![J::Int(1)]),
                J::Ref(0),
                text("Сад"),
            ]),
        ));
    }
    value
}

#[test]
fn every_kind_of_value_is_read_past() {
    let bytes = serialized(&full_value());
    let doc = v8::read(&bytes).ok().expect("a value");
    let more = doc.root().get("more").and_then(v8::Value::items);
    let more: Vec<v8::Value<'_, '_>> = more.expect("an array").collect();
    assert_eq!(more.len(), 9);
    assert_eq!(more[2].number(), Some(-7.0));
    // The object named again is the root itself.
    assert!(more[7].get("writtenAt").is_some());
}

#[test]
fn a_value_deeper_than_the_limit_is_an_error() {
    let mut deep = J::Null;
    for _ in 0..1000 {
        deep = J::Array(vec![deep]);
    }
    assert!(v8::read(&serialized(&deep)).is_err());
}

#[test]
fn a_length_that_is_not_there_is_an_error() {
    let huge = [0xff, 0xff, 0xff, 0xff, 0x0f];
    assert!(v8::read(&[&b"A"[..], &huge].concat()).is_err());
    assert!(v8::read(&[&b"\""[..], &huge].concat()).is_err());
    assert!(snappy::decompress(&huge, 1 << 20).is_err());
    assert!(snappy::decompress(&[4, 0, b'a', 2, 9, 0], 100).is_err());
    let unpacked = snappy::decompress(&[9, 4, b'a', b'b', 13, 2], 100);
    assert_eq!(unpacked.ok(), Some(b"ababababa".to_vec()));
}

#[test]
fn a_broken_file_is_unreadable_and_a_cut_log_keeps_what_is_whole() {
    let app = App::new();
    app.put("000002.ldb", &[7; 200]);
    assert_eq!(
        app.reader().read(),
        Spaces::Unreadable("a database file cannot be parsed".to_string())
    );
    let writes = [
        database(),
        entry(2, GARDEN, &plain(1.0, "Garden shop website")),
        entry(3, BAKERY, &plain(1.0, "Bakery newsletter")),
    ];
    let bytes = log(&writes);
    app.put("000001.log", &bytes[..bytes.len() - 5]);
    // The broken table does not hide what the log holds.
    assert_eq!(found(app.reader().read())[0].name, "Garden shop website");
}

/// A small generator of the same numbers on every machine.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as usize
    }

    fn spoil(&mut self, good: &[u8]) -> Vec<u8> {
        let mut bytes = good.to_vec();
        for _ in 0..=self.roll(8) {
            let at = self.roll(bytes.len());
            bytes[at] = match self.roll(4) {
                0 => 0xff,
                1 => 0,
                _ => self.roll(256) as u8,
            };
        }
        if self.roll(5) == 0 {
            bytes.truncate(self.roll(bytes.len()));
        }
        bytes
    }
}

#[test]
fn random_bytes_changed_in_good_files_never_panic() {
    let writes = [database(), entry(2, GARDEN, &full_value())];
    let value = serialized(&full_value());
    let (logged, tabled, packed) = (log(&writes), table(&writes), writers::snappy(&value));
    let mut dice = Dice(0x5eed_1234_9abc_def1);
    let mut drop_entry = |_: leveldb::Entry<'_>| {};
    for _ in 0..4000 {
        let _ = leveldb::log(&dice.spoil(&logged), &mut drop_entry);
        let _ = leveldb::table(&dice.spoil(&tabled), &mut drop_entry);
        let _ = snappy::decompress(&dice.spoil(&packed), 1 << 20);
        let _ = v8::read(&dice.spoil(&value)).map(|doc| {
            let _ = super::super::tree::project(GARDEN, doc.root());
        });
    }
    let app = App::new();
    let writes = moved(&app, 2, BAKERY, &full_value(), 0x23884, true);
    let logged_moved = log(&[database(), writes[0].clone(), writes[1].clone()]);
    let note = writes[0].2.clone().expect("a note");
    let list = writes[1].2.clone().expect("a list");
    let file = writers::payload(&full_value(), true);
    // Few rounds: each writes four files, and a busy disk slows the tests that
    // run beside this one. The parsers had their thousands above.
    for round in 0..60 {
        let _ = away::wrapped(&dice.spoil(&note)).map(|found| {
            if let away::Wrapped::Moved(found) = found {
                let _ = found.read(&app.database(), 6, Some(&dice.spoil(&list)));
            }
        });
        app.put("000001.log", &dice.spoil(&logged));
        app.put("000002.ldb", &dice.spoil(&tabled));
        app.put("000003.log", &dice.spoil(&logged_moved));
        let whole = round % 3 == 0;
        app.put_moved(
            0x23884,
            &if whole {
                file.clone()
            } else {
                dice.spoil(&file)
            },
        );
        let _ = app.reader().read();
    }
}
