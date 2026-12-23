//! The thread that reads the app's copy of the projects while the setting
//! is on and Fleet reads its chats: every 10 seconds, the first time right
//! away. The reader itself skips files that did not change. The window only
//! takes the result; it never waits for the disk.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use deck_engine::host::Host;
use deck_engine::spaces::Spaces;

use crate::core::agents::Pc;

use super::super::servers::poll::Stop;

const EVERY: Duration = Duration::from_secs(10);

/// Asks the window to paint.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

type Latest = Arc<Mutex<Option<Arc<Spaces>>>>;

/// Reads until it is dropped.
pub struct Poller {
    stop: Arc<Stop>,
    latest: Latest,
}

impl Poller {
    pub fn start(read: impl FnMut() -> Spaces + Send + 'static, wake: Wake) -> Option<Poller> {
        let poller = Poller {
            stop: Arc::default(),
            latest: Arc::default(),
        };
        let (stop, latest) = (Arc::clone(&poller.stop), Arc::clone(&poller.latest));
        let spawned = std::thread::Builder::new()
            .name("fleet-projects".into())
            .spawn(move || run(read, &*wake, &stop, &latest));
        match spawned {
            Ok(_) => Some(poller),
            Err(err) => {
                log::warn!("Fleet: could not start reading Claude Projects: {err}");
                None
            }
        }
    }

    pub fn latest(&self) -> Option<Arc<Spaces>> {
        let latest = self.latest.lock();
        latest.unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for Poller {
    fn drop(&mut self) {
        self.stop.set();
    }
}

fn run(mut read: impl FnMut() -> Spaces, wake: &dyn Fn(), stop: &Stop, latest: &Latest) {
    // The list and the PC come first.
    Pc.calm();
    loop {
        let found = read();
        if stop.is_set() {
            return;
        }
        let changed = {
            let mut latest = latest.lock().unwrap_or_else(PoisonError::into_inner);
            let before = latest.as_deref();
            if let Some(why) = new_reason(before, &found) {
                log::warn!("Fleet cannot read Claude Projects: {why}");
            }
            let changed = before != Some(&found);
            if changed {
                *latest = Some(Arc::new(found));
            }
            changed
        };
        if changed {
            wake();
        }
        if stop.wait(EVERY) {
            return;
        }
    }
}

/// Why the projects cannot be read, when that is news for the log.
pub fn new_reason<'a>(before: Option<&Spaces>, now: &'a Spaces) -> Option<&'a str> {
    match now {
        Spaces::Unreadable(why) if before != Some(now) => Some(why),
        _ => None,
    }
}
