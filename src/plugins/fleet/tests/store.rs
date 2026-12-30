//! Writing the user's arrangement to its file. What the file holds is
//! tested in `deck_engine::list::store`.

use super::*;
use crate::plugins::fleet::store::{load, save, Loaded};

#[test]
fn a_saved_list_reads_back_and_leaves_no_half_written_file() {
    let folder = std::env::temp_dir().join(format!("wincraft-fleet-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    let path = folder.join("fleet.list.json");
    let saved = Saved {
        shown_subs: BTreeSet::from(["a".to_string()]),
        ..Saved::default()
    };
    save(&path, &saved);
    let Loaded::Read(read) = load(&path) else {
        panic!("read back");
    };
    assert_eq!(read.version, VERSION);
    assert_eq!(read.shown_subs, saved.shown_subs);
    assert!(!folder.join("fleet.list.json.tmp").exists());
    let _ = std::fs::remove_dir_all(&folder);
}
