//! Wakes a thread that sleeps until there is something to do.

use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Bell {
    rung: Mutex<bool>,
    wake: Condvar,
}

impl Bell {
    /// Wakes the sleeper, or keeps it from its next sleep.
    pub fn ring(&self) {
        if let Ok(mut rung) = self.rung.lock() {
            *rung = true;
        }
        self.wake.notify_one();
    }

    /// Sleeps until rung, or for `most` when given.
    pub fn sleep(&self, most: Option<Duration>) {
        let Ok(mut rung) = self.rung.lock() else {
            return;
        };
        let until = most.map(|most| Instant::now() + most);
        while !*rung {
            let woke = match until {
                None => self.wake.wait(rung).ok(),
                Some(until) => {
                    let Some(left) = until.checked_duration_since(Instant::now()) else {
                        break;
                    };
                    self.wake
                        .wait_timeout(rung, left)
                        .ok()
                        .map(|(guard, _)| guard)
                }
            };
            let Some(guard) = woke else {
                return;
            };
            rung = guard;
        }
        *rung = false;
    }
}
