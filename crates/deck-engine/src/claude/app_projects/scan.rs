//! One look at the folder: the newest entry of every project, decoded.

use std::collections::hash_map::Entry as Slot;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

use super::cursor::{little_endian, Bad, Cursor};
use super::keys::{self, Key};
use super::leveldb::{self, Entry};
use super::tree::{self, Problem, Project};
use super::{snappy, v8};
use crate::spaces::Spaces;

const FILE_LIMIT: u64 = 64 << 20;
const VALUE_LIMIT: usize = 32 << 20;
/// Before the engine's bytes: the browser says that they are packed.
const PACKED: [u8; 3] = [0xff, 0x11, 0x02];

/// A database file and what tells that it changed.
#[derive(PartialEq, Eq)]
pub(super) struct Stamp {
    name: std::ffi::OsString,
    size: u64,
    changed: Option<SystemTime>,
}

/// The database files of `folder`, by name. No folder: none.
pub(super) fn stamps(folder: &Path) -> io::Result<Vec<Stamp>> {
    let listed = match fs::read_dir(folder) {
        Ok(listed) => listed,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut stamps = Vec::new();
    for entry in listed {
        let entry = entry?;
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|end| end == "log" || end == "ldb")
        {
            continue;
        }
        // Asked of the file itself: the folder's list is late with the size
        // of a file that another program holds open.
        let about = fs::metadata(&path)?;
        stamps.push(Stamp {
            name: entry.file_name(),
            size: about.len(),
            changed: about.modified().ok(),
        });
    }
    stamps.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(stamps)
}

/// The number of a write and what it wrote; `None` is a deletion.
type Write<T> = (u64, Option<T>);

/// The newest write of each key that is wanted.
#[derive(Default)]
struct Newest {
    /// The database's key, to its number.
    databases: HashMap<Vec<u8>, Write<u64>>,
    /// The database's number and the project's id, to the value's bytes.
    projects: HashMap<(u64, String), Write<Vec<u8>>>,
}

impl Newest {
    fn take(&mut self, entry: Entry<'_>) {
        match keys::read(entry.key) {
            Some(Key::Database) => {
                let number = entry.value.and_then(|value| little_endian(value).ok());
                keep(&mut self.databases, entry.key.to_vec(), entry.seq, || {
                    number
                });
            }
            Some(Key::Project(database, id)) => {
                keep(&mut self.projects, (database, id), entry.seq, || {
                    entry.value.map(<[u8]>::to_vec)
                });
            }
            None => {}
        }
    }
}

fn keep<K: std::hash::Hash + Eq, V>(
    map: &mut HashMap<K, (u64, V)>,
    key: K,
    seq: u64,
    value: impl FnOnce() -> V,
) {
    match map.entry(key) {
        Slot::Vacant(slot) => {
            slot.insert((seq, value()));
        }
        Slot::Occupied(mut slot) => {
            if slot.get().0 <= seq {
                slot.insert((seq, value()));
            }
        }
    }
}

/// Reads the files of `stamps`. An error says that one could not be read;
/// one that is gone is `NotFound`.
pub(super) fn scan(folder: &Path, stamps: &[Stamp]) -> io::Result<Spaces> {
    let mut newest = Newest::default();
    let mut broken = false;
    for stamp in stamps {
        let path = folder.join(&stamp.name);
        let mut data = Vec::new();
        File::open(&path)?
            .take(FILE_LIMIT + 1)
            .read_to_end(&mut data)?;
        if data.len() as u64 > FILE_LIMIT {
            broken = true;
            continue;
        }
        let mut each = |entry: Entry<'_>| newest.take(entry);
        let parsed = if path.extension().is_some_and(|end| end == "log") {
            leveldb::log(&data, &mut each)
        } else {
            leveldb::table(&data, &mut each)
        };
        // A table that is still being written is broken too; the files it is
        // made from are still there, so the others are read all the same.
        broken |= parsed.is_err();
    }
    Ok(spaces(newest, broken))
}

fn spaces(newest: Newest, broken: bool) -> Spaces {
    let unreadable = |why: &str| Spaces::Unreadable(why.to_string());
    let databases: Vec<u64> = newest
        .databases
        .values()
        .filter_map(|found| found.1)
        .collect();
    let mut entries = 0;
    let mut projects: HashMap<String, Project> = HashMap::new();
    let mut decoded = 0;
    for ((database, id), (_, value)) in newest.projects {
        let Some(value) = value.filter(|_| databases.contains(&database)) else {
            continue;
        };
        entries += 1;
        match decode(&id, &value) {
            Ok(project) => {
                decoded += 1;
                // The same project under another account: the later one.
                if projects
                    .get(&id)
                    .is_none_or(|old| old.written < project.written)
                {
                    projects.insert(id, project);
                }
            }
            Err(Problem::Shape) => return unreadable("the projects have another shape now"),
            Err(Problem::Entry) => {}
        }
    }
    if entries > 0 && decoded == 0 {
        return unreadable("no project entry can be decoded");
    }
    if entries == 0 && broken {
        return unreadable("a database file cannot be parsed");
    }
    let mut spaces: Vec<_> = projects
        .into_values()
        .filter_map(|project| project.space)
        .collect();
    spaces.sort_by_cached_key(|space| (space.name.to_lowercase(), space.id.clone()));
    Spaces::Found(spaces)
}

/// A value: the database's version number, then the engine's bytes, packed or
/// not. A value the browser moved into a file of its own is not read.
fn decode(id: &str, value: &[u8]) -> Result<Project, Problem> {
    let mut input = Cursor::new(value);
    input.varint()?;
    let rest = input.take(input.left())?;
    let unpacked;
    let bytes = match rest.strip_prefix(&PACKED) {
        Some(packed) => {
            unpacked = snappy::decompress(packed, VALUE_LIMIT)?;
            &unpacked[..]
        }
        None if rest.len() <= VALUE_LIMIT => rest,
        None => return Err(Bad.into()),
    };
    let doc = v8::read(bytes)?;
    tree::project(id, doc.root())
}
