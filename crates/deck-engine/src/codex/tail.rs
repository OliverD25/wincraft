//! Reading a session file from where the last read stopped. A file not read
//! yet is read from its head, then from near its end: the middle of a big
//! one is skipped (Principle 5).

use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use super::rollout::{Rollout, Seen};
use crate::claude::transcripts::FIRST_WINDOW;

/// The part at a big file's start that holds what the session is and the
/// first prompt.
pub const HEAD_WINDOW: u64 = 1024 * 1024;
const CHUNK: usize = 256 * 1024;

#[derive(Debug, Default)]
pub struct Tail {
    /// Bytes of the file already taken.
    offset: u64,
    /// The unfinished last line, kept for the next read.
    partial: Vec<u8>,
    /// The head was read, and a big file's middle skipped.
    headed: bool,
    /// Read to the file's end at least once.
    pub caught_up: bool,
}

impl Tail {
    /// The head was read: what the session is is known.
    pub fn headed(&self) -> bool {
        self.headed
    }

    /// Reads what was appended to `path`. A file not read to its end yet
    /// takes its bytes from `budget` and stops when it is used up; the next
    /// read goes on from there. `head_only` stops after the head, for a
    /// session whose turns nobody needs. `seen` is told each line's kind.
    /// True when anything changed.
    pub fn read(
        &mut self,
        path: &Path,
        rollout: &mut Rollout,
        budget: &mut u64,
        head_only: impl Fn(&Rollout) -> bool,
        seen: &mut dyn FnMut(Seen),
    ) -> io::Result<bool> {
        let mut file = std::fs::File::open(path)?;
        let len = file.metadata()?.len();
        if len < self.offset {
            *self = Tail::default();
            *rollout = Rollout::default();
        }
        if len == self.offset && self.headed {
            let changed = !self.caught_up;
            self.caught_up = true;
            return Ok(changed);
        }
        let before = self.offset;
        if !self.headed {
            let target = len.min(HEAD_WINDOW);
            self.feed(&mut file, target, rollout, budget, seen)?;
            if self.offset < target {
                return Ok(self.offset != before);
            }
            self.headed = true;
        }
        if head_only(rollout) {
            return Ok(self.offset != before);
        }
        if len.saturating_sub(self.offset) > FIRST_WINDOW && !self.caught_up {
            self.offset = line_start_after(&mut file, len - FIRST_WINDOW, len)?;
            self.partial.clear();
            rollout.gap();
        }
        self.feed(&mut file, len, rollout, budget, seen)?;
        self.caught_up |= self.offset >= len;
        Ok(true)
    }

    fn feed(
        &mut self,
        file: &mut std::fs::File,
        to: u64,
        rollout: &mut Rollout,
        budget: &mut u64,
        seen: &mut dyn FnMut(Seen),
    ) -> io::Result<()> {
        let mut chunk = vec![0u8; CHUNK];
        file.seek(SeekFrom::Start(self.offset))?;
        while self.offset < to {
            let mut most = (to - self.offset).min(CHUNK as u64);
            if !self.caught_up {
                most = most.min(*budget);
            }
            if most == 0 {
                break;
            }
            let most = most as usize;
            let got = file.read(&mut chunk[..most])?;
            if got == 0 {
                break;
            }
            self.offset += got as u64;
            if !self.caught_up {
                *budget = budget.saturating_sub(got as u64);
            }
            self.take(&chunk[..got], rollout, seen);
        }
        Ok(())
    }

    fn take(&mut self, bytes: &[u8], rollout: &mut Rollout, seen: &mut dyn FnMut(Seen)) {
        // The kept part has no line end, so only the new bytes are searched.
        let mut from = self.partial.len();
        self.partial.extend_from_slice(bytes);
        let mut start = 0;
        while let Some(end) = self.partial[from..].iter().position(|b| *b == b'\n') {
            let line = String::from_utf8_lossy(&self.partial[start..from + end]);
            seen(rollout.line(&line));
            from += end + 1;
            start = from;
        }
        self.partial.drain(..start);
    }
}

/// The offset of the first line that starts after `from`, or `len` when no
/// line does.
fn line_start_after(file: &mut std::fs::File, from: u64, len: u64) -> io::Result<u64> {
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
