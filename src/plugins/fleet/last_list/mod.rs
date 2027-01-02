//! The last list: which chats stay in the list though their window is gone.
//! With "Only open windows" on, a closed chat leaves the list at once. When
//! the Claude app restarts, or the PC does, all its windows go together, and
//! the list must not change for that. So Fleet keeps the chats whose window
//! was there shortly before the last one went, until their own windows are
//! back or the first one has been back for a minute.
//!
//! The rules are here, with the time given in; `no_windows` tells what the
//! chats are and draws the line, `file` keeps the list over a restart.

pub mod file;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use file::{File, Kept};

/// How long before the last window went a chat may have been closed to be
/// kept, and how long a kept chat waits for its window after the first one
/// came back. An app closes and opens its windows one after another.
pub const SOON_MS: u64 = 60_000;
/// How long no window must be open before the line says so.
pub const SAY_AFTER_MS: u64 = 2_000;

/// What the line over the list says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// Nothing is remembered: all chats show.
    All,
    /// The list shows the last one.
    Last,
}

/// What one read of the chats found.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// The chats with a window of the agent's app.
    pub app: BTreeSet<String>,
    /// The chats that run in a terminal.
    pub terminals: BTreeSet<String>,
    /// A terminal window is open that is no chat.
    pub other: bool,
    /// The chats the user did not hide.
    pub visible: HashSet<String>,
}

/// The windows that come and go together.
#[derive(Debug)]
struct Group {
    open: BTreeSet<String>,
    /// The chats whose window went lately, and when that was seen.
    gone: HashMap<String, u64>,
    kept: BTreeSet<String>,
    /// All windows are gone.
    out: bool,
    /// When the first window came back, while kept chats wait for theirs.
    back: Option<u64>,
    /// Nobody looked for a while, and windows were open before that: if some
    /// are open at the next look too, the kept ones were closed one by one.
    unsure: bool,
}

impl Group {
    fn new(kept: BTreeSet<String>) -> Group {
        Group {
            open: BTreeSet::new(),
            gone: HashMap::new(),
            kept,
            out: true,
            back: None,
            unsure: false,
        }
    }

    fn follow(&mut self, open: &BTreeSet<String>, out: bool, now: u64) {
        for id in self.open.difference(open) {
            self.gone.insert(id.clone(), now);
        }
        self.gone
            .retain(|id, at| !open.contains(id) && now.saturating_sub(*at) <= SOON_MS);
        self.open.clone_from(open);
        let unsure = std::mem::take(&mut self.unsure);
        if out {
            if !self.out {
                self.kept.extend(self.gone.drain().map(|(id, _)| id));
                self.back = None;
            }
        } else {
            if self.out {
                self.back = Some(now);
            }
            self.kept.retain(|id| !open.contains(id));
            if unsure || self.ends_at().is_some_and(|end| end <= now) {
                self.kept.clear();
            }
            if self.kept.is_empty() {
                self.back = None;
            }
        }
        self.out = out;
    }

    /// When the kept chats stop waiting for their windows.
    fn ends_at(&self) -> Option<u64> {
        self.back.map(|back| back + SOON_MS)
    }

    fn pause(&mut self) {
        let unsure = !self.out && self.back.is_none();
        let mut kept = std::mem::take(&mut self.kept);
        if !self.out {
            kept.append(&mut self.open);
            kept.extend(self.gone.drain().map(|(id, _)| id));
        }
        *self = Group {
            unsure,
            ..Group::new(kept)
        };
    }

    /// What a restart should find.
    fn worth(&self) -> BTreeSet<String> {
        if self.out {
            return self.kept.clone();
        }
        self.open.iter().chain(self.gone.keys()).cloned().collect()
    }
}

pub struct LastList {
    app: Group,
    terminals: Group,
    /// The windows were read since the start, or since nobody looked.
    read: bool,
    none_since: Option<u64>,
    says: Option<Says>,
    stays: Arc<HashSet<String>>,
    next: Option<u64>,
    file: File,
}

impl Default for LastList {
    fn default() -> LastList {
        LastList::new(Kept::default())
    }
}

impl LastList {
    fn new(kept: Kept) -> LastList {
        let mut made = LastList {
            app: Group::new(kept.app),
            terminals: Group::new(kept.terminals),
            read: false,
            none_since: None,
            says: None,
            stays: Arc::default(),
            next: None,
            file: File::default(),
        };
        made.set_stays();
        made
    }

    /// The chats that count as ones with a window, though theirs is gone.
    pub fn stays(&self) -> Arc<HashSet<String>> {
        Arc::clone(&self.stays)
    }

    pub fn says(&self) -> Option<Says> {
        self.says
    }

    /// Whether it is too early to say that no window is open.
    pub fn too_early(&self) -> bool {
        !self.read || (self.none_since.is_some() && self.says.is_none())
    }

    /// Whether the time alone changes something by `now`.
    pub fn due(&self, now: u64) -> bool {
        self.next.is_some_and(|next| next <= now)
    }

    /// Takes in what a read of the chats found; None while the windows were
    /// not read yet.
    pub fn follow(&mut self, found: Option<&Found>, now: u64) {
        let Some(found) = found else {
            self.pause();
            return;
        };
        self.read = true;
        let terminal = found.other || !found.terminals.is_empty();
        let none = !terminal && found.app.is_empty();
        self.app.follow(&found.app, found.app.is_empty(), now);
        // Each terminal is closed by the user, so the others do not wait for
        // it. They go together only when the PC restarts.
        self.terminals.follow(&found.terminals, none, now);
        self.set_stays();
        self.none_since = none.then(|| self.none_since.unwrap_or(now));
        let say_at = self.none_since.map(|since| since + SAY_AFTER_MS);
        self.says = match say_at {
            Some(at) if at <= now => self.words(&found.visible),
            _ => None,
        };
        let waits = say_at.filter(|at| *at > now);
        let ends = [self.app.ends_at(), self.terminals.ends_at(), waits];
        self.next = ends.into_iter().flatten().min();
    }

    fn words(&self, visible: &HashSet<String>) -> Option<Says> {
        if self.stays.iter().any(|id| visible.contains(id)) {
            Some(Says::Last)
        } else {
            (!visible.is_empty()).then_some(Says::All)
        }
    }

    fn set_stays(&mut self) {
        let kept = self.app.kept.iter().chain(&self.terminals.kept);
        let stays: HashSet<String> = kept.cloned().collect();
        if stays != *self.stays {
            self.stays = Arc::new(stays);
        }
    }

    /// Nobody looks at the windows from now on.
    pub fn pause(&mut self) {
        if !self.read {
            return;
        }
        self.app.pause();
        self.terminals.pause();
        self.read = false;
        self.none_since = None;
        self.says = None;
        self.next = None;
        self.set_stays();
    }

    /// The list a restart should find. None while windows come back: what was
    /// kept before is better than a half of it.
    fn worth(&self) -> Option<Kept> {
        if self.app.back.is_some() || self.terminals.back.is_some() {
            return None;
        }
        let kept = Kept {
            app: self.app.worth(),
            terminals: self.terminals.worth(),
        };
        (kept != Kept::default()).then_some(kept)
    }
}
