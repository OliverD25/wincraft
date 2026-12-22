//! The one setting of the user the deck needs: when Claude Code compacts a
//! chat. Only read, never written.

use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::turns::context::setting_of;

/// The settings file is read at most this often.
pub const EVERY: Duration = Duration::from_secs(60);

/// The setting as read last, and when.
#[derive(Default)]
pub struct Setting {
    read: Mutex<Option<(Duration, Option<u64>)>>,
}

impl Setting {
    /// `autoCompactWindow` from the settings file, read again only when the
    /// last read is older than `EVERY`.
    pub fn get(&self, file: Option<&Path>, uptime: Duration) -> Option<u64> {
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, setting)) = *read {
            if uptime.saturating_sub(at) < EVERY {
                return setting;
            }
        }
        let setting = file
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| setting_of(&text));
        *read = Some((uptime, setting));
        setting
    }
}
