//! What the engine asks of the app it runs in: the clock, the local day,
//! and writing a file safely. Each system does these its own way.

use std::path::Path;
use std::time::Duration;

use crate::time::Slot;

pub trait Host: Send + Sync {
    /// Now, in Unix ms.
    fn now_ms(&self) -> u64 {
        crate::time::now_ms()
    }

    /// A time that only goes up, also when the user changes the clock. "At
    /// most every few seconds" is measured with it.
    fn uptime(&self) -> Duration;

    /// The local day and hour of a moment in Unix ms.
    fn local_slot(&self, at_ms: u64) -> Slot;

    /// Writes the whole file, now or soon; a reader never sees half of it.
    /// `what` names the file in the log when the write fails.
    fn save(&self, path: &Path, text: String, what: &'static str);

    /// Writes the whole file before it returns, for a process that ends
    /// right after; a reader never sees half of it.
    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        crate::files::write_whole(path, text)
    }

    /// Gives the calling thread a low priority: it only counts in the
    /// background and must not slow the PC.
    fn calm(&self) {}
}

#[cfg(test)]
pub(crate) mod fake {
    //! A host for tests: its time moves only when a test says so, and what
    //! is saved is written at once.

    use std::path::Path;
    use std::sync::Mutex;
    use std::time::Duration;

    use super::Host;
    use crate::time::Slot;

    #[derive(Default)]
    pub struct Fake {
        up: Mutex<Duration>,
    }

    impl Fake {
        pub fn pass(&self, time: Duration) {
            *self.up.lock().unwrap() += time;
        }
    }

    impl Host for Fake {
        fn uptime(&self) -> Duration {
            *self.up.lock().unwrap()
        }

        /// UTC, so the tests do not depend on the machine's time zone.
        fn local_slot(&self, at_ms: u64) -> Slot {
            (
                (at_ms / 86_400_000) as i32,
                ((at_ms / 3_600_000) % 24) as u8,
            )
        }

        fn save(&self, path: &Path, text: String, _what: &'static str) {
            std::fs::write(path, text).unwrap();
        }
    }
}
