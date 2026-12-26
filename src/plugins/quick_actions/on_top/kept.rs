//! The windows WinCraft keeps on top, written down, so their lines are back
//! after WinCraft restarts (an update, a new sign-in keeps none of them).
//! Only the windows' numbers are kept, no names.

use std::path::{Path, PathBuf};

use crate::core::config;

/// A window and the process it belonged to: Windows gives the number of a
/// closed window to a new one some day.
pub type Kept = (isize, u32);

pub fn path() -> PathBuf {
    config::plugins_dir().join("quick_actions.on_top.json")
}

pub fn load(path: &Path) -> Vec<Kept> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// With no window left the file goes.
pub fn save(path: &Path, windows: &[Kept]) {
    if windows.is_empty() {
        let _ = std::fs::remove_file(path);
        return;
    }
    let text = serde_json::to_string(windows).unwrap_or_default();
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("QuickActions: could not write down the windows on top: {err}");
    }
}
