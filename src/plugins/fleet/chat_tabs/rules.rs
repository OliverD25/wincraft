//! The rules of the open tabs, with no drawing and no window: which tabs
//! there are, which one is picked, in what order they were used, what the
//! preview is and what closing, keeping, moving and opening again do.
//!
//! The preview is always the last tab, and there is at most one.

use super::super::page::{walk, Page};

/// So many tabs at most, the preview among them.
pub const MOST: usize = 20;
/// So many closed tabs can be opened again.
pub const REOPENS: usize = 10;

/// What a tab shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    Chat(String),
    /// A project of the Claude app or a thread of one: only in the preview.
    Space(String),
}

/// What a tab remembers of its page. How far it was scrolled egui keeps, by
/// the tab's `slot`.
#[derive(Default)]
pub struct Place {
    /// The page that was chosen, and the one that showed: a chosen page can
    /// be missing for the chat. None until it was drawn once.
    pub page: Page,
    pub on: Option<Page>,
    pub walk: Option<walk::Place>,
}

pub struct Tab {
    /// Its number while the app runs; from 1.
    pub slot: u64,
    pub of: Of,
    pub place: Place,
    /// Its chat was in the list at least once in this run.
    pub known: bool,
}

/// The tabs some menu lines close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Many {
    Others,
    Right,
    All,
}

#[derive(Default)]
pub struct Row {
    kept: Vec<Tab>,
    preview: Option<Tab>,
    picked: Option<u64>,
    /// The tabs by when they were used, the last one first.
    used: Vec<u64>,
    /// The tabs closed last, with the place each had; the newest at the end.
    closed: Vec<(usize, Tab)>,
    last_slot: u64,
    /// Grows with each change.
    pub rev: u64,
}

impl Row {
    /// Every tab from left to right.
    pub fn all(&self) -> impl Iterator<Item = &Tab> {
        self.kept.iter().chain(&self.preview)
    }

    pub fn kept(&self) -> &[Tab] {
        &self.kept
    }

    pub fn count(&self) -> usize {
        self.kept.len() + usize::from(self.preview.is_some())
    }

    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }

    pub fn get(&self, slot: u64) -> Option<&Tab> {
        self.all().find(|tab| tab.slot == slot)
    }

    pub fn get_mut(&mut self, slot: u64) -> Option<&mut Tab> {
        let mut all = self.kept.iter_mut().chain(&mut self.preview);
        all.find(|tab| tab.slot == slot)
    }

    pub fn find(&self, of: &Of) -> Option<u64> {
        self.all().find(|tab| tab.of == *of).map(|tab| tab.slot)
    }

    pub fn picked(&self) -> Option<&Tab> {
        self.get(self.picked?)
    }

    pub fn is_preview(&self, slot: u64) -> bool {
        self.preview.as_ref().is_some_and(|tab| tab.slot == slot)
    }

    /// The tabs in the order of Ctrl+Tab: the one used last first.
    pub fn round(&self) -> &[u64] {
        &self.used
    }

    pub fn can_reopen(&self) -> bool {
        !self.closed.is_empty()
    }

    pub fn pick(&mut self, slot: u64) {
        if self.get(slot).is_none() || self.picked == Some(slot) {
            return;
        }
        self.picked = Some(slot);
        self.used.retain(|used| *used != slot);
        self.used.insert(0, slot);
        self.rev += 1;
    }

    /// The right part shows something that is no tab.
    pub fn unpick(&mut self) {
        if self.picked.take().is_some() {
            self.rev += 1;
        }
    }

    fn tab(&mut self, of: Of, place: Place) -> Tab {
        self.last_slot += 1;
        Tab {
            slot: self.last_slot,
            of,
            place,
            known: false,
        }
    }

    /// Shows `of` in the preview tab, in the place of what it showed, and
    /// picks it. Whether the preview was picked before, so that the page
    /// goes on where it was.
    pub fn show(&mut self, of: Of, page: Page) -> bool {
        let before = self.preview.as_ref().map(|tab| tab.slot);
        let went_on = before.is_some() && before == self.picked;
        let place = Place {
            page,
            ..Place::default()
        };
        let mut tab = self.tab(of, place);
        if let Some(slot) = before {
            tab.slot = slot;
        }
        let slot = tab.slot;
        self.preview = Some(tab);
        self.rev += 1;
        self.pick(slot);
        self.stay_below_most(slot);
        went_on
    }

    /// Opens `of` in a tab that stays, or keeps the preview that shows it.
    /// It is not picked, and it counts as the one not used for longest.
    pub fn open(&mut self, of: Of, page: Page) -> u64 {
        if let Some(slot) = self.find(&of) {
            self.keep(slot);
            return slot;
        }
        let place = Place {
            page,
            ..Place::default()
        };
        let tab = self.tab(of, place);
        let slot = tab.slot;
        self.kept.push(tab);
        self.used.push(slot);
        self.rev += 1;
        self.stay_below_most(slot);
        slot
    }

    /// The preview stays from now on. Whether it was the preview; a project
    /// of the Claude app cannot stay.
    pub fn keep(&mut self, slot: u64) -> bool {
        let is_it = |tab: &mut Tab| tab.slot == slot && matches!(tab.of, Of::Chat(_));
        let Some(tab) = self.preview.take_if(is_it) else {
            return false;
        };
        self.kept.push(tab);
        self.rev += 1;
        true
    }

    fn take(&mut self, slot: u64) -> Option<(usize, Tab)> {
        let taken = match self.kept.iter().position(|tab| tab.slot == slot) {
            Some(at) => (at, self.kept.remove(at)),
            None => {
                let tab = self.preview.take_if(|tab| tab.slot == slot)?;
                (self.kept.len(), tab)
            }
        };
        self.used.retain(|used| *used != slot);
        if self.picked == Some(slot) {
            self.picked = None;
        }
        self.rev += 1;
        Some(taken)
    }

    /// Closes a tab, so that it can be opened again.
    pub fn close(&mut self, slot: u64) {
        if let Some((at, tab)) = self.take(slot) {
            if matches!(tab.of, Of::Chat(_)) {
                self.closed.push((at, tab));
                let old = self.closed.len().saturating_sub(REOPENS);
                self.closed.drain(..old);
            }
        }
    }

    /// Takes a tab away whose chat is gone: it never comes back.
    pub fn drop_gone(&mut self, slot: u64) {
        self.take(slot);
    }

    /// The tabs a menu line on `slot` closes.
    pub fn many(&self, slot: u64, many: Many) -> Vec<u64> {
        let all: Vec<u64> = self.all().map(|tab| tab.slot).collect();
        let at = all.iter().position(|other| *other == slot);
        match many {
            Many::All => all,
            Many::Others => all.into_iter().filter(|other| *other != slot).collect(),
            Many::Right => at.map_or_else(Vec::new, |at| all[at + 1..].to_vec()),
        }
    }

    /// Opens the tab closed last again, where it was, and gives its slot.
    /// One whose chat is not `known` any more or has a tab is left out.
    pub fn reopen(&mut self, known: impl Fn(&Of) -> bool) -> Option<u64> {
        while let Some((at, tab)) = self.closed.pop() {
            if !known(&tab.of)
                || self
                    .find(&tab.of)
                    .is_some_and(|slot| !self.is_preview(slot))
            {
                continue;
            }
            // Its chat shows in the preview by now: that one goes.
            if let Some(slot) = self.find(&tab.of) {
                self.take(slot);
            }
            let slot = tab.slot;
            self.kept.insert(at.min(self.kept.len()), tab);
            self.used.push(slot);
            self.rev += 1;
            self.stay_below_most(slot);
            return Some(slot);
        }
        None
    }

    /// Moves a tab that stays to place `to`, counted without it.
    pub fn move_to(&mut self, slot: u64, to: usize) {
        let Some(at) = self.kept.iter().position(|tab| tab.slot == slot) else {
            return;
        };
        let to = to.min(self.kept.len() - 1);
        if at != to {
            let tab = self.kept.remove(at);
            self.kept.insert(to, tab);
            self.rev += 1;
        }
    }

    /// One place to the left or to the right.
    pub fn step(&mut self, slot: u64, right: bool) {
        if let Some(at) = self.kept.iter().position(|tab| tab.slot == slot) {
            self.move_to(slot, if right { at + 1 } else { at.saturating_sub(1) });
        }
    }

    /// Closes the tabs not used for longest while there are too many, never
    /// the one that just came.
    fn stay_below_most(&mut self, came: u64) {
        while self.count() > MOST {
            let mut old = self.used.iter().rev();
            let Some(slot) = old.find(|slot| **slot != came).copied() else {
                return;
            };
            self.close(slot);
        }
    }

    /// The tabs saved before, in their order, `picked` used last.
    pub fn restore(&mut self, tabs: Vec<(String, Page)>, picked: Option<&str>) {
        for (chat, page) in tabs {
            self.open(Of::Chat(chat), page);
        }
        let slot = picked.and_then(|chat| self.find(&Of::Chat(chat.to_string())));
        if let Some(slot) = slot {
            self.used.retain(|used| *used != slot);
            self.used.insert(0, slot);
        }
        self.closed.clear();
    }
}

/// The widths of the tabs in `room`: each as wide as it wants, or all no
/// wider than one width that makes them fit, but never narrower than
/// `least` for that. The rest scrolls.
pub fn widths(wanted: &[f32], least: f32, room: f32) -> Vec<f32> {
    let sum = |most: f32| wanted.iter().map(|one| one.min(most)).sum::<f32>();
    let widest = wanted.iter().copied().fold(least, f32::max);
    if sum(widest) <= room {
        return wanted.to_vec();
    }
    let mut sorted = wanted.to_vec();
    sorted.sort_by(f32::total_cmp);
    // The narrow ones have what they want; the others share what is left.
    let mut left = room;
    let mut most = least;
    for (at, one) in sorted.iter().enumerate() {
        let share = left / (sorted.len() - at) as f32;
        if *one > share {
            most = share.max(least);
            break;
        }
        left -= one;
    }
    wanted.iter().map(|one| one.min(most)).collect()
}

/// How far the row is scrolled so that the tab from `left` to `right` is in
/// view, as near to `now` as it can be.
pub fn reveal(now: f32, (left, right): (f32, f32), room: f32) -> f32 {
    now.min(left).max(right - room).max(0.0)
}

/// The place, counted without it, of a tab that is dragged to `x`: after
/// every other one whose middle is left of it.
pub fn dropped_at(others: &[f32], x: f32) -> usize {
    let mut left = 0.0;
    let mut place = 0;
    for width in others {
        if x > left + width / 2.0 {
            place += 1;
        }
        left += width;
    }
    place
}
