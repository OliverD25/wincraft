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
