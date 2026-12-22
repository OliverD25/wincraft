//! Writing the user's arrangement to its file. What the file holds is
//! tested in `deck_engine::list::store`.

use super::*;
use crate::plugins::claude_deck::store::{load, save, Loaded};

#[test]
fn a_saved_list_reads_back_and_leaves_no_half_written_file() {
    let folder =
        std::env::temp_dir().join(format!("wincraft-claude-deck-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    let path = folder.join("claude_deck.list.json");
    save(&path, &folded_chat("a"));
    let Loaded::Read(read) = load(&path) else {
        panic!("read back");
    };
    assert_eq!(read.version, VERSION);
    assert_eq!(read.folded_chats, folded_chat("a").folded_chats);
    assert!(!folder.join("claude_deck.list.json.tmp").exists());
    let _ = std::fs::remove_dir_all(&folder);
}
