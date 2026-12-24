//! Small helpers for files.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Notepad and Windows PowerShell 5 write UTF-8 with a byte order mark, which
/// serde_json rejects as "expected value at line 1 column 1".
pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Writes through a temporary file next to it, so a reader never sees half
/// a file. The folder is made when it is missing.
pub fn write_whole(path: &Path, text: &str) -> Result<(), String> {
    let failed = |err: std::io::Error| format!("cannot write {}: {err}", path.display());
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    let part = path.with_extension("json.tmp");
    fs::write(&part, text).map_err(failed)?;
    fs::rename(&part, path).map_err(failed)
}

/// A first read starts this far before the end of a chat's file. Nothing older
/// is shown: a job is ignored after 3 hours, News keeps
/// the last 21 replies, Servers the last week of ssh calls, and the status
/// needs the last few lines. Reading whole transcripts from the first byte
/// meant 3.4 GB after each start (2026-12-14); this window makes it about
/// 600 MB, and a busy chat writes far less than this in 3 hours.
pub const FIRST_WINDOW: u64 = 8 * 1024 * 1024;

/// The offset of the first line that starts after `from`, or `len` when
/// no line does.
pub fn line_start_after(file: &mut fs::File, from: u64, len: u64) -> io::Result<u64> {
    file.seek(SeekFrom::Start(from))?;
    let mut chunk = vec![0u8; 64 * 1024];
    let mut at = from;
    while at < len {
        let got = file.read(&mut chunk)?;
        if got == 0 {
            break;
        }
        if let Some(end) = chunk[..got].iter().position(|b| *b == b'\n') {
            return Ok(at + end as u64 + 1);
        }
        at += got as u64;
    }
    Ok(len)
}

/// Cuts a file that is read in chunks into its lines, and keeps the last one
/// while its end is missing. It holds that line's bytes and no more: one
/// stays for every chat, and a buffer as large as a chunk took 1 MB each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    unfinished: Vec<u8>,
}

impl Lines {
    /// Hands each whole line to `each`, without its line end.
    pub fn feed(&mut self, bytes: &[u8], mut each: impl FnMut(&str)) {
        let mut rest = bytes;
        while let Some(end) = rest.iter().position(|b| *b == b'\n') {
            let (line, after) = rest.split_at(end);
            if self.unfinished.is_empty() {
                each(&String::from_utf8_lossy(line));
            } else {
                let mut whole = std::mem::take(&mut self.unfinished);
                whole.extend_from_slice(line);
                each(&String::from_utf8_lossy(&whole));
            }
            rest = &after[1..];
        }
        self.unfinished.reserve_exact(rest.len());
        self.unfinished.extend_from_slice(rest);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(lines: &mut Lines, bytes: &[u8]) -> Vec<String> {
        let mut found = Vec::new();
        lines.feed(bytes, |line| found.push(line.to_string()));
        found
    }

    #[test]
    fn a_line_comes_whole_however_the_file_is_cut() {
        let text = "one\n\ntwo \u{457}\u{1f600}\nthree\nnot ended".as_bytes();
        for size in 1..=text.len() {
            let mut lines = Lines::default();
            let found: Vec<String> = text
                .chunks(size)
                .flat_map(|chunk| cut(&mut lines, chunk))
                .collect();
            assert_eq!(
                found,
                ["one", "", "two \u{457}\u{1f600}", "three"],
                "{size}"
            );
            assert_eq!(lines.unfinished, b"not ended", "{size}");
        }
    }

    /// Fleet held 115 MB of empty buffers for 200 chats (2026-12-24).
    #[test]
    fn only_the_unfinished_line_is_kept_in_memory() {
        let mut lines = Lines::default();
        let mut chunk = vec![b'x'; 1024 * 1024];
        chunk[1000] = b'\n';
        assert_eq!(cut(&mut lines, &chunk).len(), 1);
        let kept = chunk.len() - 1001;
        assert_eq!(lines.unfinished.len(), kept);
        assert_eq!(lines.unfinished.capacity(), kept);
        assert_eq!(cut(&mut lines, b" the end\nnext")[0].len(), kept + 8);
        assert_eq!(lines.unfinished.capacity(), 4);
        cut(&mut lines, b"\n");
        assert_eq!(lines.unfinished.capacity(), 0);
    }
}
