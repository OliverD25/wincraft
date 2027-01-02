//! The last list: which chats stay in the list though their window is gone.
//! With "Only open windows" on, a closed chat leaves the list at once. When
//! the Claude app restarts, or the PC does, all its windows go together, and
//! the list must not change for that. So Fleet keeps the chats whose window
//! was there shortly before the last one went, until their own windows are
//! back or no more of them come.
//!
//! Claude's main window tells a restart from windows the user closed: while
//! the same one stands, there was none. Then the closed chats stay only if
//! the list would be empty without them. The last list that was not empty is
//! held apart all the time and shows when no window of any kind is left, so
//! all chats show only when there never was one.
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
/// kept, and how long a kept chat waits after the last window that came back.
/// An app closes and opens its windows one after another.
pub const SOON_MS: u64 = 60_000;
/// How long a kept chat waits at most after the first window came back.
pub const BACK_WITHIN_MS: u64 = 5 * 60_000;
/// Two reads further apart than this had a break between them, such as the
/// sleep of the PC: a hidden Fleet reads every 30 seconds at least, and this
/// is 30 more. No time limit runs in a break.
const BREAK_MS: u64 = 60_000;
/// How long no window must be open before the line says so.
pub const SAY_AFTER_MS: u64 = 2_000;

/// What the line over the list says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// No list was ever remembered: all chats show.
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
    /// The main window of the Claude app.
    pub main: Option<isize>,
    /// The chats the user did not hide.
    pub visible: HashSet<String>,
}

/// What holds for a group at one read.
struct Now {
    /// The chats whose window is gone are kept.
    hold: bool,
    /// The windows went in a restart, so they may come back.
    restart: bool,
    /// The app restarted since the last read.
    swapped: bool,
    at: u64,
}

/// The windows that come and go together.
#[derive(Debug)]
struct Group {
    open: BTreeSet<String>,
    /// The chats whose window went lately, and when that was seen.
    gone: HashMap<String, u64>,
    kept: BTreeSet<String>,
    hold: bool,
    /// When the first and the last window came back, while kept chats wait
    /// for theirs.
    back: Option<(u64, u64)>,
}

impl Group {
    fn new(kept: BTreeSet<String>) -> Group {
        Group {
            open: BTreeSet::new(),
            gone: HashMap::new(),
            kept,
            hold: true,
            back: None,
        }
    }

    fn follow(&mut self, open: &BTreeSet<String>, now: &Now) {
        for id in self.open.difference(open) {
            self.gone.insert(id.clone(), now.at);
        }
        self.gone
            .retain(|id, at| !open.contains(id) && now.at - *at <= SOON_MS);
        self.open.clone_from(open);
        self.hold = now.hold;
        if now.hold || now.swapped {
            self.kept.extend(self.gone.keys().cloned());
        }
        if now.hold {
            self.back = None;
            return;
        }
        let waiting = self.kept.len();
        self.kept.retain(|id| !open.contains(id));
        let (first, last) = self.back.unwrap_or((now.at, now.at));
        let last = match self.kept.len() < waiting {
            true => now.at,
            false => last,
        };
        self.back = Some((first, last));
        if !now.restart || self.ends_at().is_some_and(|end| end <= now.at) {
            self.kept.clear();
        }
        if self.kept.is_empty() {
            self.back = None;
        }
    }

    /// When the kept chats stop waiting for their windows.
    fn ends_at(&self) -> Option<u64> {
        let (first, last) = self.back?;
        Some((first + BACK_WITHIN_MS).min(last + SOON_MS))
    }

    /// Whether nothing waits any more, so the next windows that go do it for
    /// a reason of their own.
    fn settled(&self) -> bool {
        !self.hold && self.kept.is_empty()
    }

    fn pause(&mut self) {
        let mut kept = std::mem::take(&mut self.kept);
        if !self.hold {
            kept.append(&mut self.open);
            kept.extend(self.gone.drain().map(|(id, _)| id));
        }
        *self = Group::new(kept);
    }

    /// What a restart should find.
    fn worth(&self) -> BTreeSet<String> {
        if self.hold {
            return self.kept.clone();
        }
        self.open.iter().chain(self.gone.keys()).cloned().collect()
    }
}

pub struct LastList {
    app: Group,
    terminals: Group,
    /// The last list that was not empty. The ended terminals may be gone from
    /// the chats, so its app part stays while only terminals are open.
    last: Kept,
    /// The chats the user did not hide, as read last.
    visible: HashSet<String>,
    /// Claude's main window as seen last; it stays here while it is gone.
    main: Option<isize>,
    /// The main window is another one, or this run began, and the windows
    /// may still come back.
    restarted: bool,
    /// The same for the terminals, which go together only with the PC.
    began: bool,
    /// The time the limits go by, which stands still in a break, and the time
    /// of the last read that it was made from.
    clock: u64,
    read_at: Option<u64>,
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
        let last = Kept {
            app: match kept.last.is_empty() {
                true => kept.app.clone(),
                false => kept.last,
            },
            terminals: kept.terminals.clone(),
            last: BTreeSet::new(),
        };
        let mut made = LastList {
            app: Group::new(kept.app),
            terminals: Group::new(kept.terminals),
            last,
            visible: HashSet::new(),
            main: None,
            restarted: true,
            began: true,
            clock: 0,
            read_at: None,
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
        let say_at = self.none_since.map(|since| since + SAY_AFTER_MS);
        !self.read || say_at.is_some_and(|at| self.clock < at)
    }

    /// Whether the time alone changes something by `now`, a steady time.
    pub fn due(&self, now: u64) -> bool {
        let since = now.saturating_sub(self.read_at.unwrap_or(now));
        self.next.is_some_and(|next| next <= self.clock + since)
    }

    fn tick(&mut self, now: u64) {
        let since = now.saturating_sub(self.read_at.unwrap_or(now));
        if since <= BREAK_MS {
            self.clock += since;
        }
        self.read_at = Some(now);
    }

    /// Takes in what a read of the chats found; None while the windows were
    /// not read yet. `now` is a steady time: a clock the user sets would end
    /// the limits too early or too late.
    pub fn follow(&mut self, found: Option<&Found>, now: u64) {
        self.tick(now);
        let Some(found) = found else {
            self.pause();
            return;
        };
        self.read = true;
        let at = self.clock;
        let swapped = self.see_main(found.main);
        let terminal = found.other || !found.terminals.is_empty();
        let none = !terminal && found.app.is_empty();
        let restart = self.restarted || found.main.is_none();
        let app = Now {
            hold: found.app.is_empty() && (restart || none),
            restart,
            swapped,
            at,
        };
        self.app.follow(&found.app, &app);
        let terminals = Now {
            hold: none,
            restart: self.began,
            swapped: false,
            at,
        };
        self.terminals.follow(&found.terminals, &terminals);
        self.restarted &= !self.app.settled();
        self.began &= !self.terminals.settled();
        self.visible.clone_from(&found.visible);
        self.none_since = none.then(|| self.none_since.unwrap_or(at));
        self.note_last();
        self.set_stays();
        let say_at = self.none_since.map(|since| since + SAY_AFTER_MS);
        self.says = match say_at {
            Some(say) if say <= at => self.words(),
            _ => None,
        };
        let waits = say_at.filter(|say| *say > at);
        let ends = [self.app.ends_at(), self.terminals.ends_at(), waits];
        self.next = ends.into_iter().flatten().min();
    }

    /// Notes the main window. Whether it took the place of another one.
    fn see_main(&mut self, main: Option<isize>) -> bool {
        if main.is_none() || main == self.main {
            return false;
        }
        self.restarted = true;
        std::mem::replace(&mut self.main, main).is_some()
    }

    /// None also when every chat of the last list is hidden or deleted: then
    /// only "Add a chat…" shows.
    fn words(&self) -> Option<Says> {
        if self.any_visible(self.stays.iter()) {
            Some(Says::Last)
        } else {
            let never = self.stays.is_empty() && !self.visible.is_empty();
            never.then_some(Says::All)
        }
    }

    fn any_visible<'a>(&self, mut ids: impl Iterator<Item = &'a String>) -> bool {
        ids.any(|id| self.visible.contains(id))
    }

    /// Holds the list as it is now apart, unless it is empty or windows are
    /// still coming back.
    fn note_last(&mut self) {
        let Some((app, terminals)) = self.worth() else {
            return;
        };
        if self.any_visible(app.iter()) {
            self.last.app = app;
            self.last.terminals = terminals;
        } else if !terminals.is_empty() {
            self.last.terminals = terminals;
        }
    }

    fn set_stays(&mut self) {
        let kept = self.app.kept.iter().chain(&self.terminals.kept);
        let mut stays: HashSet<String> = kept.cloned().collect();
        let nothing_open = !self.read || self.none_since.is_some();
        if nothing_open && !self.any_visible(stays.iter()) {
            let last = self.last.app.iter().chain(&self.last.terminals);
            stays.extend(last.cloned());
        }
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

    /// The chats of the app and of the terminals that a restart should find.
    /// None while windows come back: what was kept before is better than a
    /// half of it.
    fn worth(&self) -> Option<(BTreeSet<String>, BTreeSet<String>)> {
        if self.app.back.is_some() || self.terminals.back.is_some() {
            return None;
        }
        Some((self.app.worth(), self.terminals.worth()))
    }

    /// What the file should hold, if anything.
    fn to_keep(&self) -> Option<Kept> {
        let (app, terminals) = self.worth()?;
        let last = match app == self.last.app {
            true => BTreeSet::new(),
            false => self.last.app.clone(),
        };
        let kept = Kept {
            app,
            terminals,
            last,
        };
        (kept != Kept::default()).then_some(kept)
    }
}
