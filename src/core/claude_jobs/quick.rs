//! A quick first look at a transcript's end, for ClaudeDeck's statuses.
//!
//! After WinCraft starts, every chat's transcript is read once from
//! `FIRST_WINDOW` before its end, a few refreshes at a time, so the session
//! files are still read between them. Until a chat's read is done, its
//! status would be plain Idle with no last line (all chats looked idle for
//! minutes on 2026-12-14). The last turn needs only the transcript's last
//! records, so it is read from the last MB first and shown at once.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::core::claude_turns::{Tail, Turn};

/// How much of a transcript's end the quick look reads.
pub const QUICK_BYTES: u64 = 1024 * 1024;

/// The last turn of the transcript at `path`, from its last `QUICK_BYTES`.
/// None when those bytes hold no whole line: the full read tells the turn
/// later, and an empty turn shown meanwhile would look like an idle chat.
pub fn last_turn(path: &Path) -> std::io::Result<Option<Turn>> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let from = len.saturating_sub(QUICK_BYTES);
    file.seek(SeekFrom::Start(from))?;
    let mut bytes = Vec::new();
    file.take(len - from).read_to_end(&mut bytes)?;
    Ok(turn_of(&bytes, from > 0))
}

/// The turn the lines in `bytes` tell, None when they hold no line. `cut`
/// says the bytes start inside a line, which is then left out.
pub fn turn_of(bytes: &[u8], cut: bool) -> Option<Turn> {
    let mut lines = bytes.split(|byte| *byte == b'\n');
    if cut {
        lines.next();
    }
    let mut tail = Tail::default();
    for line in lines {
        if let Ok(text) = std::str::from_utf8(line) {
            tail.line(text.trim_end_matches('\r'));
        }
    }
    (!tail.is_empty()).then(|| tail.turn())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::claude_turns::End;

    fn said(text: &str) -> String {
        format!(
            r#"{{"parentUuid":"p","isSidechain":false,"message":{{"model":"m","type":"message","role":"assistant","content":[{{"type":"text","text":"{text}"}}]}},"requestId":"r","type":"assistant","uuid":"a"}}"#
        )
    }

    fn typed(text: &str) -> String {
        format!(
            r#"{{"parentUuid":"p","isSidechain":false,"promptId":"x","type":"user","message":{{"role":"user","content":"{text}"}},"uuid":"u"}}"#
        )
    }

    #[test]
    fn the_end_of_a_transcript_tells_the_last_turn() {
        let text = format!(
            "{}\n{}\n{}\n",
            said("Old."),
            said("Done now."),
            typed("Next please")
        );
        let turn = turn_of(text.as_bytes(), false).unwrap();
        assert_eq!(turn.end, End::UserMessage);
        assert_eq!(turn.text.as_deref(), Some("Done now."));
    }

    #[test]
    fn a_line_cut_at_the_start_is_left_out() {
        let text = format!("{}\n{}\n", said("Cut off here."), said("Whole."));
        let turn = turn_of(&text.as_bytes()[20..], true).unwrap();
        assert_eq!(turn.end, End::Replied);
        assert_eq!(turn.text.as_deref(), Some("Whole."));
    }

    #[test]
    fn a_small_file_is_read_whole() {
        let dir = std::env::temp_dir().join(format!("wincraft-quick-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("chat.jsonl");
        std::fs::write(&path, format!("{}\r\n{}\r\n", typed("Go"), said("Gone."))).unwrap();
        let turn = last_turn(&path).unwrap().unwrap();
        assert_eq!(turn.end, End::Replied);
        assert_eq!(turn.text.as_deref(), Some("Gone."));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_last_line_bigger_than_the_quick_look_gives_no_turn() {
        let dir = std::env::temp_dir().join(format!("wincraft-quick-big-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("chat.jsonl");
        let big = said(&"x".repeat(QUICK_BYTES as usize + 10));
        std::fs::write(&path, format!("{}\n{big}\n", typed("Go"))).unwrap();
        assert_eq!(last_turn(&path).unwrap(), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
