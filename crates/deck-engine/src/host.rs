//! What the engine asks of the app it runs in: the clock, the local day,
//! writing a file safely, and what only the system knows about processes.
//! Each system does these its own way.

use std::path::Path;
use std::time::Duration;

use crate::terminal::{Process, Program, Seen};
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

    /// Ends `calm`, on a thread that does other work after this.
    fn calm_over(&self) {}

    /// A variable of this process's environment.
    fn variable(&self, _name: &str) -> Option<String> {
        None
    }

    /// The nearest process above this one that `wanted` picks.
    fn parent(&self, _wanted: &dyn Fn(&Program) -> bool) -> Option<Process> {
        None
    }

    /// The running processes that `wanted` picks. Only a hook asks.
    fn programs(&self, _wanted: &dyn Fn(&Program) -> bool) -> Vec<Seen> {
        Vec::new()
    }

    /// Whether this very process still runs, not a later one with its
    /// number. True when the system cannot tell.
    fn runs(&self, _process: &Process) -> bool {
        true
    }

    /// Whether a process with this number runs. False when the system
    /// cannot tell.
    fn alive(&self, _pid: u32) -> bool {
        false
    }

    /// The console window the process writes to, as a number of the system;
    /// 0 when it has none.
    fn console(&self, _process: &Process) -> i64 {
        0
    }
}

#[cfg(test)]
pub(crate) mod fake {
    //! A host for tests: its time moves only when a test says so, and what
    //! is saved is written at once.

    use std::path::Path;
    use std::sync::Mutex;
    use std::time::Duration;

    use super::Host;
    use crate::terminal::{Process, Program, Seen};
    use crate::time::Slot;

    #[derive(Default)]
    pub struct Fake {
        up: Mutex<Duration>,
        /// The clock, in Unix ms; 0 is the real one.
        pub now: Mutex<u64>,
        pub variables: Mutex<Vec<(&'static str, &'static str)>>,
        /// The processes above this one, nearest first, with their path and
        /// command line. They run while they are in this list.
        pub parents: Mutex<Vec<(Process, &'static str, &'static str)>>,
        /// The other processes that run, with their path and command line.
        pub others: Mutex<Vec<(Seen, &'static str, &'static str)>>,
        /// The threads that are calm now.
        pub calm: Mutex<Vec<std::thread::ThreadId>>,
    }

    impl Fake {
        pub fn pass(&self, time: Duration) {
            *self.up.lock().unwrap() += time;
        }
    }

    impl Host for Fake {
        fn calm(&self) {
            self.calm.lock().unwrap().push(std::thread::current().id());
        }

        fn calm_over(&self) {
            let own = std::thread::current().id();
            self.calm.lock().unwrap().retain(|thread| *thread != own);
        }

        fn now_ms(&self) -> u64 {
            match *self.now.lock().unwrap() {
                0 => crate::time::now_ms(),
                now => now,
            }
        }

        fn variable(&self, name: &str) -> Option<String> {
            let variables = self.variables.lock().unwrap();
            let known = variables.iter().find(|(known, _)| *known == name)?;
            Some(known.1.to_string())
        }

        fn parent(&self, wanted: &dyn Fn(&Program) -> bool) -> Option<Process> {
            let parents = self.parents.lock().unwrap();
            parents
                .iter()
                .find(|(_, path, command)| wanted(&Program { path, command }))
                .map(|(process, ..)| *process)
        }

        fn programs(&self, wanted: &dyn Fn(&Program) -> bool) -> Vec<Seen> {
            let others = self.others.lock().unwrap();
            let wanted = others
                .iter()
                .filter(|(_, path, command)| wanted(&Program { path, command }));
            wanted.map(|(seen, ..)| seen.clone()).collect()
        }

        fn runs(&self, process: &Process) -> bool {
            let parents = self.parents.lock().unwrap();
            let others = self.others.lock().unwrap();
            parents.iter().any(|(known, ..)| known == process)
                || others.iter().any(|(seen, ..)| seen.process == *process)
        }

        fn alive(&self, pid: u32) -> bool {
            let others = self.others.lock().unwrap();
            others.iter().any(|(seen, ..)| seen.process.pid == pid)
        }

        fn console(&self, process: &Process) -> i64 {
            i64::from(process.pid) * 10
        }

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
