//! What the held key and the others do to the mark, and when the list shows
//! or the marked session opens. Nothing here calls Windows.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME,
    VK_NEXT, VK_PRIOR, VK_RETURN, VK_UP,
};

use crate::core::hotkeys;
use crate::core::traits::Hotkey;

/// Let go sooner than this, the session opens and no list flashes.
pub const WAIT_MS: u64 = 150;

/// What a key asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Next,
    Back,
    First,
    Last,
    PageNext,
    PageBack,
    Open,
    Leave,
}

const OTHERS: [(u16, Step); 8] = [
    (VK_DOWN, Step::Next),
    (VK_UP, Step::Back),
    (VK_HOME, Step::First),
    (VK_END, Step::Last),
    (VK_NEXT, Step::PageNext),
    (VK_PRIOR, Step::PageBack),
    (VK_RETURN, Step::Open),
    (VK_ESCAPE, Step::Leave),
];

/// The user's hotkey, as the switcher needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    /// The keys that are held while the list shows, as `MOD_*` bits. 0 for a
    /// hotkey of one key alone: then each press is a tap.
    pub held: u32,
    /// The key that is tapped, and what is held with it.
    tap: Hotkey,
    /// The tap is the second step of a shortcut of two: Windows does not
    /// tell of it again by itself.
    second: bool,
}

impl Hold {
    /// From the keys as the settings write them.
    pub fn of(keys: &str) -> Option<Hold> {
        let keys = hotkeys::parse_shortcut(keys).ok()?;
        let tap = keys.second.unwrap_or(keys.first);
        let bits = |key: Hotkey| key.modifiers & (MOD_WIN | MOD_ALT | MOD_CONTROL | MOD_SHIFT);
        let of_tap = bits(tap);
        let all = if of_tap == 0 {
            bits(keys.first)
        } else {
            of_tap
        };
        // Shift goes back up, so it is held only where nothing else is.
        let without = all & !MOD_SHIFT;
        Some(Hold {
            held: if without == 0 { all } else { without },
            tap: Hotkey {
                modifiers: of_tap,
                vk: tap.vk,
            },
            second: keys.second.is_some(),
        })
    }

    /// The hotkeys Fleet has only while the key is held, for `step`.
    pub fn others(&self) -> Vec<Hotkey> {
        let repeats = OTHERS.iter().flat_map(|(vk, _)| {
            let vk = u32::from(*vk);
            let shifts: &[u32] = &[0, MOD_SHIFT];
            shifts.iter().map(move |shift| (*shift, vk))
        });
        let taps = [
            (MOD_SHIFT, self.tap.vk),
            (0, if self.second { self.tap.vk } else { 0 }),
        ];
        let taps = taps
            .into_iter()
            .filter(|(_, vk)| *vk != 0)
            .map(|(shift, vk)| (shift | MOD_NOREPEAT, vk));
        let mut all: Vec<Hotkey> = Vec::new();
        for (more, vk) in repeats.chain(taps) {
            let key = Hotkey {
                modifiers: self.held | more,
                vk,
            };
            let own = !self.second && hotkeys::same(key, self.tap);
            if !own && !all.iter().any(|one| hotkeys::same(*one, key)) {
                all.push(key);
            }
        }
        all
    }

    /// What one of `others` asks for.
    pub fn step(&self, vk: u32, shift: bool) -> Option<Step> {
        if vk == self.tap.vk {
            let back = shift && self.held & MOD_SHIFT == 0 && self.tap.modifiers & MOD_SHIFT == 0;
            return Some(if back { Step::Back } else { Step::Next });
        }
        let mut others = OTHERS.iter();
        others
            .find(|(key, _)| u32::from(*key) == vk)
            .map(|(_, step)| *step)
    }

    /// Whether all of it is held, by the `MOD_*` bits held now.
    pub fn is_held(&self, now: u32) -> bool {
        self.held != 0 && now & self.held == self.held
    }
}

/// How it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The marked session opens.
    Open,
    /// Nothing happens.
    Nothing,
}

/// The held keys, at one look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keys {
    Down,
    /// The user let go.
    Up,
    /// Esc is down, or the keyboard went to another desktop (the PC was
    /// locked): nobody chose the marked session.
    Gone,
}

/// What a look at the keyboard means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Nothing,
    /// Held long enough: the list comes on the screen.
    Show,
    End(End),
}

/// The mark in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walk {
    pub count: usize,
    pub marked: usize,
    /// The first row that shows, and how many do.
    pub first: usize,
    pub fits: usize,
    pressed: u64,
    shown: bool,
}

impl Walk {
    /// `count` sessions, at least one. `in_front`: the window in front shows
    /// the first of them, so the mark starts on the one before it.
    pub fn new(count: usize, in_front: bool, fits: usize, now: u64) -> Walk {
        Walk {
            count,
            marked: usize::from(in_front && count > 1),
            first: 0,
            fits: fits.clamp(1, count.max(1)),
            pressed: now,
            shown: false,
        }
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    pub fn step(&mut self, step: Step) -> Option<End> {
        let last = self.count.saturating_sub(1);
        let page = self.fits.saturating_sub(1).max(1);
        let to = match step {
            Step::Next if self.marked == last => 0,
            Step::Next => self.marked + 1,
            Step::Back if self.marked == 0 => last,
            Step::Back => self.marked - 1,
            Step::First => 0,
            Step::Last => last,
            Step::PageNext => self.marked + page,
            Step::PageBack => self.marked.saturating_sub(page),
            Step::Open => return Some(End::Open),
            Step::Leave => return Some(End::Nothing),
        };
        self.mark(to);
        None
    }

    /// Marks a row and brings it into view.
    pub fn mark(&mut self, row: usize) {
        self.marked = row.min(self.count.saturating_sub(1));
        let lowest = (self.marked + 1).saturating_sub(self.fits);
        self.first = self.first.clamp(lowest, self.marked);
    }

    /// The wheel moves the rows and not the mark. True when they moved.
    pub fn scroll(&mut self, rows: isize) -> bool {
        let most = self.count.saturating_sub(self.fits);
        let to = self.first.saturating_add_signed(rows).min(most);
        std::mem::replace(&mut self.first, to) != to
    }

    pub fn look(&mut self, keys: Keys, now: u64) -> Look {
        if keys == Keys::Up {
            Look::End(End::Open)
        } else if keys == Keys::Gone {
            Look::End(End::Nothing)
        } else if !self.shown && now.saturating_sub(self.pressed) >= WAIT_MS {
            self.shown = true;
            Look::Show
        } else {
            Look::Nothing
        }
    }
}
