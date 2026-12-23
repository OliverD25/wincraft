//! The keys that the app's IndexedDB writes into LevelDB: a prefix with the
//! numbers of the database, the object store and the index, then the key.

use super::cursor::{little_endian, Bad, Cursor};

const DATABASE: &str = "claude-conversation-store";
/// The kind byte of a global entry that says a database's number by its name.
const DATABASE_NAME: u8 = 201;
const STRING_KEY: u8 = 1;
/// The entries themselves are in the first object store, under index 1.
/// Index 3 says where the browser moved a large value to.
const STORE: u64 = 1;
pub(super) const DATA: u64 = 1;
pub(super) const BLOBS: u64 = 3;

pub(super) enum Key {
    /// Names the wanted database; the entry's value is its number.
    Database,
    /// A project's entry: the database's number and the project's id.
    Project(u64, String),
    /// The files that hold what was moved out of that entry.
    Files(u64, String),
}

/// The numbers a key begins with, and the rest of it.
pub(super) struct Prefix<'a> {
    pub(super) database: u64,
    pub(super) store: u64,
    pub(super) index: u64,
    pub(super) rest: &'a [u8],
}

pub(super) fn prefix(key: &[u8]) -> Result<Prefix<'_>, Bad> {
    let mut input = Cursor::new(key);
    let widths = input.byte()?;
    Ok(Prefix {
        database: little_endian(input.take(usize::from(widths >> 5) + 1)?)?,
        store: little_endian(input.take(usize::from((widths >> 2) & 7) + 1)?)?,
        index: little_endian(input.take(usize::from(widths & 3) + 1)?)?,
        rest: input.take(input.left())?,
    })
}

/// What `key` is, when it is one of the two kinds that are read.
pub(super) fn read(key: &[u8]) -> Option<Key> {
    parse(key).ok().flatten()
}

fn parse(key: &[u8]) -> Result<Option<Key>, Bad> {
    let Prefix {
        database,
        store,
        index,
        rest,
    } = prefix(key)?;
    let mut input = Cursor::new(rest);
    if (database, store, index) == (0, 0, 0) {
        if input.byte()? != DATABASE_NAME {
            return Ok(None);
        }
        string(&mut input)?; // the origin, the web address the data belongs to
        let name = string(&mut input)?;
        return Ok((name == DATABASE && input.done()).then_some(Key::Database));
    }
    let wanted = database != 0 && store == STORE && (index == DATA || index == BLOBS);
    if !wanted || input.byte()? != STRING_KEY {
        return Ok(None);
    }
    let name = string(&mut input)?;
    let id = name
        .strip_prefix("project:")
        .filter(|id| input.done() && id_of(id, "chan_"));
    Ok(id.map(|id| {
        if index == DATA {
            Key::Project(database, id.to_string())
        } else {
            Key::Files(database, id.to_string())
        }
    }))
}

/// A length in characters, then UTF-16BE.
pub(super) fn string(input: &mut Cursor<'_>) -> Result<String, Bad> {
    let length = input.length()?.checked_mul(2).ok_or(Bad)?;
    let units = input
        .take(length)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_be_bytes(*pair));
    char::decode_utf16(units)
        .map(|unit| unit.map_err(|_| Bad))
        .collect()
}

/// Whether `id` is `prefix` and then 6 to 120 letters, digits or `_`: only
/// such an id may go into a link.
pub(super) fn id_of(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix).is_some_and(|rest| {
        (6..=120).contains(&rest.len())
            && rest
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    })
}
