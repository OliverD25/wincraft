//! The Claude Code turns (`deck_engine::claude::turns`), and the one part of
//! them that reads the user's own settings.

pub use deck_engine::claude::turns::*;

pub(crate) mod context {
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    pub use deck_engine::claude::turns::context::*;

    /// The settings file is read at most this often.
    const SETTING_EVERY: Duration = Duration::from_secs(60);

    fn settings_file() -> Option<PathBuf> {
        let folder = std::env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".claude"))
            })?;
        Some(folder.join("settings.json"))
    }

    static SETTING: Mutex<Option<(Instant, Option<u64>)>> = Mutex::new(None);

    /// The user's `autoCompactWindow`, read from Claude Code's settings at most
    /// once a minute. Only read, never written.
    pub fn compact_setting() -> Option<u64> {
        let Ok(mut cached) = SETTING.lock() else {
            return None;
        };
        if let Some((at, setting)) = *cached {
            if at.elapsed() < SETTING_EVERY {
                return setting;
            }
        }
        let setting = settings_file()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| setting_of(&text));
        *cached = Some((Instant::now(), setting));
        setting
    }
}
