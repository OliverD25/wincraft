//! The Claude Code turns (`deck_engine::claude::turns`), and the user's
//! compaction setting.

pub use deck_engine::claude::turns::*;

pub(crate) mod context {
    pub use deck_engine::claude::turns::context::*;

    /// The user's `autoCompactWindow`, read from Claude Code's settings at
    /// most once a minute. Only read, never written.
    pub fn compact_setting() -> Option<u64> {
        crate::core::agents::claude().compact_setting()
    }
}
