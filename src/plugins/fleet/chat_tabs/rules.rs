//! The rules of the open tabs, with no drawing and no window: which tabs
//! there are, which one is picked, in what order they were used, what the
//! preview is and what closing, keeping, moving and opening again do.
//!
//! The preview is always the last tab, and there is at most one. The pinned
//! tabs are the first ones, and only the user closes them. What is left of a
//! tab that closed is in `memory`.

use std::cmp::Reverse;

use super::super::page::{walk, Page};
use super::memory::{Closed, Memory};

/// So many tabs at most, the preview among them.
pub const MOST: usize = 20;
/// So many of them can be pinned: the preview always has room.
pub const MOST_PINNED: usize = MOST - 1;
/// While a tab is used, its time is worth saving this often.
pub const USED_STEP_MS: u64 = 10 * 60_000;

/// What a tab shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    Chat(String),
    /// A project of the Claude app or a thread of one: only in the preview.
    Space(String),
}

/// What a tab remembers of its page. How far it was scrolled egui keeps, by
/// the tab's `slot`.
#[derive(Clone, Default)]
pub struct Place {
    /// The page that was chosen, and the one that showed: a chosen page can
    /// be missing for the chat. None until it was drawn once.
    pub page: Page,
    pub on: Option<Page>,
    pub walk: Option<walk::Place>,
    /// The user did something here: chose the page, opened a task, ticked a
    /// step. Only then is the place of a replaced preview remembered.
    pub own: bool,
}

pub struct Tab {
    /// Its number while the app runs; from 1.
    pub slot: u64,
    pub of: Of,
    pub place: Place,
    /// Its chat was in the list at least once in this run.
    pub known: bool,
    pub pinned: bool,
    /// When it last showed while the window was in front.
    pub used_ms: u64,
}

/// A tab of the file.
pub struct Saved {
    pub chat: String,
    pub place: Place,
    pub pinned: bool,
    pub used_ms: u64,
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
    pub memory: Memory,
    last_slot: u64,
    /// The time of the PC, as of the last frame.
    pub now_ms: u64,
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
        !self.memory.closed().is_empty()
    }

    fn pins(&self) -> usize {
        self.kept.iter().filter(|tab| tab.pinned).count()
    }

    pub fn can_pin(&self) -> bool {
        self.pins() < MOST_PINNED
    }

    /// The picked tab shows and the window is in front. Its time never goes
    /// back with the clock.
    pub fn touch(&mut self) {
        let now = self.now_ms;
        let Some(tab) = self.picked.and_then(|slot| self.get_mut(slot)) else {
            return;
        };
        let before = tab.used_ms;
        tab.used_ms = before.max(now);
        if before / USED_STEP_MS != tab.used_ms / USED_STEP_MS {
            self.rev += 1;
        }
    }

    /// The tabs that stay and were not used for `after_ms`, but for the one
    /// that shows, the pinned ones and those to `spare`. A clock that went
    /// back makes none of them old.
    pub fn idle(&self, after_ms: u64, spare: impl Fn(&Tab) -> bool) -> Vec<u64> {
        let is_idle = |tab: &&Tab| {
            tab.known
                && !tab.pinned
                && self.picked != Some(tab.slot)
                && self.now_ms.saturating_sub(tab.used_ms) >= after_ms
                && !spare(tab)
        };
        let idle = self.kept.iter().filter(is_idle);
        idle.map(|tab| tab.slot).collect()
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

    /// A new tab of `of`, on the page that is remembered for it, else on
    /// `page`.
    fn tab(&mut self, of: Of, page: Page) -> Tab {
        self.last_slot += 1;
        let place = match &of {
            Of::Chat(id) => self.memory.place(id).cloned(),
            Of::Space(_) => None,
        };
        let place = place.unwrap_or_else(|| Place {
            page,
            ..Place::default()
        });
        Tab {
            slot: self.last_slot,
            of,
            place: Place { on: None, ..place },
            known: false,
            pinned: false,
            used_ms: self.now_ms,
        }
    }

    /// Shows `of` in the preview tab, in the place of what it showed, and
    /// picks it. Whether the preview was picked before, so that the page
    /// goes on where it was. The new place is its `own` when it is one that
    /// was remembered.
    pub fn show(&mut self, of: Of, page: Page) -> bool {
        let before = self.preview.as_ref().map(|tab| tab.slot);
        let went_on = before.is_some() && before == self.picked;
        self.remember_preview();
        let mut tab = self.tab(of, page);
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

    fn remember_preview(&mut self) {
        let Some(tab) = self.preview.as_ref().filter(|tab| tab.place.own) else {
            return;
        };
        if let Of::Chat(id) = &tab.of {
            self.memory.keep_place(id, tab.place.clone());
        }
    }

    /// Opens `of` in a tab that stays, or keeps the preview that shows it.
    /// It is not picked, and it counts as the one not used for longest.
    pub fn open(&mut self, of: Of, page: Page) -> u64 {
        if let Some(slot) = self.find(&of) {
            self.keep(slot);
            return slot;
        }
        let mut tab = self.tab(of, page);
        if let Of::Chat(id) = &tab.of {
            let closed = self.memory.take_closed(id);
            tab.slot = closed.and_then(|closed| closed.slot).unwrap_or(tab.slot);
        }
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
        if let Of::Chat(id) = &tab.of {
            self.memory.take_closed(id);
        }
        self.kept.push(tab);
        self.rev += 1;
        true
    }

    /// Pins a tab: it is the last of the pinned ones then. False when it
    /// cannot stay or too many are pinned.
    pub fn pin(&mut self, slot: u64) -> bool {
        let is_pinned = self.get(slot).is_some_and(|tab| tab.pinned);
        if is_pinned || !self.can_pin() {
            return is_pinned;
        }
        self.keep(slot);
        self.set_pinned(slot, true)
    }

    /// Takes the pin off: it is the first one after the pinned tabs then.
    pub fn unpin(&mut self, slot: u64) -> bool {
        self.get(slot).is_some_and(|tab| tab.pinned) && self.set_pinned(slot, false)
    }

    fn set_pinned(&mut self, slot: u64, pinned: bool) -> bool {
        let Some(at) = self.kept.iter().position(|tab| tab.slot == slot) else {
            return false;
        };
        let mut tab = self.kept.remove(at);
        tab.pinned = pinned;
        // Its age counts from now: a tab must not close as its pin goes.
        tab.used_ms = tab.used_ms.max(self.now_ms);
        self.kept.insert(self.pins(), tab);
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
        let Some((at, tab)) = self.take(slot) else {
            return;
        };
        if let Of::Chat(chat) = tab.of {
            self.memory.close(Closed {
                chat: chat.clone(),
                at,
                slot: Some(slot),
                closed_ms: self.now_ms,
                pinned: tab.pinned,
                known: tab.known,
            });
            self.memory.keep_place(&chat, tab.place);
        }
    }

    /// Takes a tab away whose chat is gone: it never comes back.
    pub fn drop_gone(&mut self, slot: u64) {
        if let Some((_, tab)) = self.take(slot) {
            if let Of::Chat(id) = &tab.of {
                self.memory.forget(id);
            }
        }
    }

    /// The tabs a menu line on `slot` closes: never a pinned one.
    pub fn many(&self, slot: u64, many: Many) -> Vec<u64> {
        let at = self.all().position(|tab| tab.slot == slot);
        let closes = |(place, tab): &(usize, &Tab)| match many {
            _ if tab.pinned => false,
            Many::All => true,
            Many::Others => tab.slot != slot,
            Many::Right => at.is_some_and(|at| *place > at),
        };
        let all = self.all().enumerate().filter(closes);
        all.map(|(_, tab)| tab.slot).collect()
    }

    /// Opens the tab closed last again, where it was, and gives its slot.
    /// One whose chat is not `known` is left out.
    pub fn reopen(&mut self, known: impl Fn(&str) -> bool) -> Option<u64> {
        let mut closed = self.memory.closed().iter().rev();
        let chat = closed.find(|closed| known(&closed.chat))?.chat.clone();
        self.reopen_chat(&chat)
    }

    /// Opens this closed tab again.
    pub fn reopen_chat(&mut self, chat: &str) -> Option<u64> {
        let closed = self.memory.take_closed(chat)?;
        let of = Of::Chat(chat.to_string());
        let slot = match self.find(&of) {
            // Its chat shows in the preview by now: that one stays then.
            Some(slot) => {
                self.keep(slot);
                slot
            }
            None => {
                let mut tab = self.tab(of, Page::default());
                let slot = closed.slot.unwrap_or(tab.slot);
                tab.slot = slot;
                self.kept.push(tab);
                self.used.push(slot);
                slot
            }
        };
        if closed.pinned {
            self.pin(slot);
        }
        self.move_to(slot, closed.at);
        self.rev += 1;
        self.stay_below_most(slot);
        Some(slot)
    }

    /// Moves a tab that stays to place `to`, counted without it: a pinned
    /// one among the pinned ones, another one after them.
    pub fn move_to(&mut self, slot: u64, to: usize) {
        let Some(at) = self.kept.iter().position(|tab| tab.slot == slot) else {
            return;
        };
        let pins = self.pins();
        let to = if self.kept[at].pinned {
            to.min(pins - 1)
        } else {
            to.clamp(pins, self.kept.len() - 1)
        };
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
    /// the one that just came and never a pinned one.
    fn stay_below_most(&mut self, came: u64) {
        while self.count() > MOST {
            let is_pinned = |slot| self.get(slot).is_some_and(|tab| tab.pinned);
            let mut old = self.used.iter().rev();
            let old = old.find(|slot| **slot != came && !is_pinned(**slot));
            let Some(slot) = old.copied() else {
                return;
            };
            self.close(slot);
        }
    }

    /// The tabs saved before, in their order, `picked` used last. One from
    /// an older file has no time: it counts as used now.
    pub fn restore(&mut self, tabs: Vec<Saved>, picked: Option<&str>) {
        for saved in tabs {
            let of = Of::Chat(saved.chat);
            if self.find(&of).is_some() || self.kept.len() == MOST {
                continue;
            }
            let mut tab = self.tab(of, Page::default());
            tab.place = saved.place;
            tab.pinned = saved.pinned && self.can_pin();
            if saved.used_ms > 0 {
                tab.used_ms = saved.used_ms;
            }
            self.kept.push(tab);
            self.rev += 1;
        }
        self.kept.sort_by_key(|tab| !tab.pinned);
        let is_picked = |tab: &Tab| matches!(&tab.of, Of::Chat(id) if Some(id.as_str()) == picked);
        let mut used: Vec<&Tab> = self.kept.iter().collect();
        used.sort_by_key(|tab| (!is_picked(tab), Reverse(tab.used_ms)));
        self.used = used.iter().map(|tab| tab.slot).collect();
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
