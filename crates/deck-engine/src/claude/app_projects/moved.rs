//! Large values: the browser writes them into files of their own, in a folder
//! beside the database, and leaves a short note in their place.

use std::borrow::Cow;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use super::cursor::{Bad, Cursor};
use super::keys::{self, BLOBS, DATA};
use super::leveldb::Entry;
use super::{scan, snappy, Reader};

const VALUE_LIMIT: usize = 32 << 20;
/// Before a note that says where the value went.
const NOTE: [u8; 3] = [0xff, 0x11, 0x01];
/// Before the engine's bytes: the browser says that they are packed.
const PACKED: [u8; 3] = [0xff, 0x11, 0x02];
/// The kind byte of a stored object that is plain bytes, not a user's file.
const BLOB: u8 = 0;

pub(super) enum Wrapped<'a> {
    Here(&'a [u8]),
    Moved(Moved),
}

/// The note: how long the value is, and which of the entry's objects it is.
pub(super) struct Moved {
    size: u64,
    index: u64,
}

/// What stands after the database's version number.
pub(super) fn wrapped(value: &[u8]) -> Result<Wrapped<'_>, Bad> {
    let mut input = Cursor::new(value);
    input.varint()?;
    let rest = input.take(input.left())?;
    match rest.strip_prefix(&NOTE) {
        Some(note) => {
            let mut note = Cursor::new(note);
            Ok(Wrapped::Moved(Moved {
                size: note.varint()?,
                index: note.varint()?,
            }))
        }
        None => Ok(Wrapped::Here(rest)),
    }
}

pub(super) fn unpacked(bytes: &[u8]) -> Result<Cow<'_, [u8]>, Bad> {
    match bytes.strip_prefix(&PACKED) {
        Some(packed) => Ok(Cow::Owned(snappy::decompress(packed, VALUE_LIMIT)?)),
        None if bytes.len() <= VALUE_LIMIT => Ok(Cow::Borrowed(bytes)),
        None => Err(Bad),
    }
}

impl Moved {
    /// The value's bytes from its file. `folder` is the database's, and
    /// `objects` the entry that lists what was moved out of the value's.
    pub(super) fn read(
        &self,
        folder: &Path,
        database: u64,
        objects: Option<&[u8]>,
    ) -> io::Result<Vec<u8>> {
        let wrong = || io::Error::from(io::ErrorKind::InvalidData);
        let (number, size) = objects
            .and_then(|objects| object(objects, self.index).ok())
            .ok_or_else(wrong)?;
        let data = scan::contents(&file(folder, database, number))?.ok_or_else(wrong)?;
        let length = data.len() as u64;
        if length != size || length != self.size {
            return Err(wrong());
        }
        Ok(data)
    }
}

/// The number and size of the object at `index` of an entry's list.
fn object(objects: &[u8], index: u64) -> Result<(u64, u64), Bad> {
    let mut input = Cursor::new(objects);
    let mut at = 0;
    loop {
        // A user's file has more fields, so nothing past one can be found.
        if input.byte()? != BLOB {
            return Err(Bad);
        }
        let number = input.varint()?;
        keys::string(&mut input)?; // the kind of content
        let size = input.varint()?;
        if at == index {
            return Ok((number, size));
        }
        at += 1;
    }
}

/// `<database>/<the number's second byte>/<number>`, in hex, in the folder
/// that has the database's name and ends in "blob".
pub(super) fn file(folder: &Path, database: u64, number: u64) -> PathBuf {
    folder
        .with_extension("blob")
        .join(format!("{database:x}"))
        .join(format!("{:02x}", (number >> 8) & 0xff))
        .join(format!("{number:x}"))
}

/// How many values of the folder were moved, and how far they can be read.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MovedValues {
    pub values: usize,
    pub files: usize,
    pub unpacked: usize,
}

/// Reads every moved value, whatever its key, to try the path on real data.
/// Only counts come out.
pub fn moved_values(app: PathBuf) -> io::Result<MovedValues> {
    let folder = Reader::new(app).folder;
    // By database, object store and key: the value and its list of objects.
    let mut data = HashMap::new();
    let mut lists = HashMap::new();
    let mut each = |entry: Entry<'_>| {
        let Ok(prefix) = keys::prefix(entry.key) else {
            return;
        };
        let map = match prefix.index {
            DATA => &mut data,
            BLOBS => &mut lists,
            _ => return,
        };
        let key = (prefix.database, prefix.store, prefix.rest.to_vec());
        scan::keep(map, key, entry.seq, || entry.value.map(<[u8]>::to_vec));
    };
    scan::entries(&folder, &scan::stamps(&folder)?, &mut each)?;
    let mut found = MovedValues::default();
    for (key, (_, value)) in &data {
        let Some(Ok(Wrapped::Moved(moved))) = value.as_deref().map(wrapped) else {
            continue;
        };
        found.values += 1;
        let list = lists.get(key).and_then(|list| list.1.as_deref());
        let Ok(bytes) = moved.read(&folder, key.0, list) else {
            continue;
        };
        found.files += 1;
        if unpacked(&bytes).is_ok() {
            found.unpacked += 1;
        }
    }
    Ok(found)
}
