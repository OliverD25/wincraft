//! One look at the folder: the newest entry of every project, decoded.

use std::collections::hash_map::Entry as Slot;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

use super::cursor::{little_endian, Bad};
use super::keys::{self, Key};
use super::leveldb::{self, Entry};
use super::moved::{self, Wrapped};
use super::tree::{self, Problem, Project};
use super::v8;
use crate::spaces::Space;

pub(super) const FILE_LIMIT: u64 = 64 << 20;

/// What one look at the files gave.
pub(super) enum Look {
    Found {
        /// By name.
        spaces: Vec<Space>,
        /// The ids of projects that are there but cannot be decoded now.
        failed: Vec<String>,
    },
    Unreadable(String),
}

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
    files: HashMap<(u64, String), Write<Vec<u8>>>,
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
            Some(Key::Files(database, id)) => {
                keep(&mut self.files, (database, id), entry.seq, || {
                    entry.value.map(<[u8]>::to_vec)
                });
            }
            None => {}
        }
    }
}

pub(super) fn keep<K: std::hash::Hash + Eq, V>(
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

/// Up to `FILE_LIMIT` bytes of a file; `None` when it is longer.
pub(super) fn contents(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut data = Vec::new();
    File::open(path)?
        .take(FILE_LIMIT + 1)
        .read_to_end(&mut data)?;
    Ok((data.len() as u64 <= FILE_LIMIT).then_some(data))
}

/// Gives every entry of the files of `stamps` to `each`, and says whether one
/// of the files could not be parsed. A file that is gone is `NotFound`.
pub(super) fn entries(
    folder: &Path,
    stamps: &[Stamp],
    each: &mut dyn FnMut(Entry<'_>),
) -> io::Result<bool> {
    let mut broken = false;
    for stamp in stamps {
        let path = folder.join(&stamp.name);
        let Some(data) = contents(&path)? else {
            broken = true;
            continue;
        };
        let parsed = if path.extension().is_some_and(|end| end == "log") {
            leveldb::log(&data, each)
        } else {
            leveldb::table(&data, each)
        };
        // A table that is still being written is broken too; the files it is
        // made from are still there, so the others are read all the same.
        broken |= parsed.is_err();
    }
    Ok(broken)
}

/// Reads the files of `stamps`. An error says that one could not be read.
/// With `again`, a moved value whose file cannot be read is such an error
/// too; without it, that project cannot be decoded.
pub(super) fn scan(folder: &Path, stamps: &[Stamp], again: bool) -> io::Result<Look> {
    let mut newest = Newest::default();
    let broken = entries(folder, stamps, &mut |entry| newest.take(entry))?;
    let unreadable = |why: &str| Ok(Look::Unreadable(why.to_string()));
    let databases: Vec<u64> = newest
        .databases
        .values()
        .filter_map(|found| found.1)
        .collect();
    let mut entries = 0;
    let mut projects: HashMap<String, Project> = HashMap::new();
    let mut failed = Vec::new();
    for ((database, id), (_, value)) in newest.projects {
        let Some(value) = value.filter(|_| databases.contains(&database)) else {
            continue;
        };
        entries += 1;
        let key = (database, id);
        let files = newest.files.get(&key).and_then(|found| found.1.as_deref());
        let id = key.1;
        let decoded = match moved::wrapped(&value) {
            Ok(Wrapped::Here(bytes)) => decode(&id, bytes),
            Ok(Wrapped::Moved(moved)) => match moved.read(folder, database, files) {
                Ok(bytes) => decode(&id, &bytes),
                Err(_) if again => return Err(io::ErrorKind::NotFound.into()),
                Err(_) => Err(Problem::Entry),
            },
            Err(Bad) => Err(Problem::Entry),
        };
        match decoded {
            Ok(project) => {
                // The same project under another account: the later one.
                if projects
                    .get(&id)
                    .is_none_or(|old| old.written < project.written)
                {
                    projects.insert(id, project);
                }
            }
            Err(Problem::Shape) => return unreadable("the projects have another shape now"),
            Err(Problem::Entry) => failed.push(id),
        }
    }
    if entries > 0 && projects.is_empty() {
        return unreadable("no project entry can be decoded");
    }
    if entries == 0 && broken {
        return unreadable("a database file cannot be parsed");
    }
    failed.retain(|id| !projects.contains_key(id));
    // Two accounts may both fail on one project: it gets one row.
    failed.sort();
    failed.dedup();
    let mut spaces: Vec<Space> = projects
        .into_values()
        .filter_map(|project| project.space)
        .collect();
    sort(&mut spaces);
    Ok(Look::Found { spaces, failed })
}

pub(super) fn sort(spaces: &mut [Space]) {
    spaces.sort_by_cached_key(|space| (space.name.to_lowercase(), space.id.clone()));
}

/// The engine's bytes, packed or not.
fn decode(id: &str, bytes: &[u8]) -> Result<Project, Problem> {
    let bytes = moved::unpacked(bytes)?;
    let doc = v8::read(&bytes)?;
    tree::project(id, doc.root())
}
