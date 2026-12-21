//! "Quiet" windows: a burst made them flash, so they carry no mark, but
//! their taskbar buttons may be orange. They are never shown or counted as
//! marked. "Mark all as seen" tells Windows about them too, because a
//! grouped taskbar button stays orange until every window of the group that
//! flashed was told to stop.

use super::*;

/// What one "Mark all as seen" covers.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The windows that lost a mark, which the undo brings back.
    pub marked: Vec<isize>,
    /// How many quiet windows there were.
    pub quiet: usize,
    /// Every window to be told to stop: the marked and the quiet ones and
    /// those the strip shows, each once, in a fixed order.
    pub windows: Vec<isize>,
}

impl Attention {
    pub fn has_quiet(&self) -> bool {
        !self.quiet.is_empty()
    }

    /// Takes every mark and every quiet window. `shown` are the windows the
    /// strip shows, none for the palette command.
    pub fn mark_all_seen(&mut self, shown: &[isize]) -> Seen {
        let marked = self.clear_all();
        let quiet = std::mem::take(&mut self.quiet);
        let mut windows: Vec<isize> = marked.iter().chain(&quiet).chain(shown).copied().collect();
        windows.sort_unstable();
        windows.dedup();
        Seen {
            marked,
            quiet: quiet.len(),
            windows,
        }
    }

    /// These windows were told to stop, and are told once more a moment
    /// later. One that flashes in between is left out: that is new.
    pub fn repeat_stop(&mut self, windows: &[isize]) {
        self.stop_again.extend(windows);
    }

    /// The windows whose second stop is due.
    pub fn take_stop_again(&mut self) -> Vec<isize> {
        let mut windows: Vec<isize> = self.stop_again.drain().collect();
        windows.sort_unstable();
        windows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLASH: usize = 0x8006;
    const ACTIVATED: usize = 4;
    const DESTROYED: usize = 2;

    /// Windows 10 to 13 flashed in a burst, and 1 is marked from before.
    fn after_a_burst() -> (Attention, Instant) {
        let mut attention = Attention::default();
        let start = Instant::now();
        attention.shell_message_at(FLASH, 1, 99, start);
        let burst = start + Duration::from_secs(10);
        for hwnd in 10..14 {
            attention.shell_message_at(FLASH, hwnd, 99, burst);
        }
        (attention, burst)
    }

    #[test]
    fn a_burst_leaves_its_windows_quiet_and_not_marked() {
        let (attention, _) = after_a_burst();
        assert!(attention.has_quiet());
        assert_eq!(attention.quiet, HashSet::from([10, 11, 12, 13]));
        assert_eq!(attention.count(), 1);
        assert!(!attention.wants(10));
    }

    #[test]
    fn a_quiet_window_is_dropped_when_activated_closed_or_marked() {
        let (mut attention, burst) = after_a_burst();
        assert!(!attention.shell_message(ACTIVATED, 10, 0));
        assert!(!attention.shell_message(DESTROYED, 11, 0));
        assert_eq!(attention.quiet, HashSet::from([12, 13]));
        let later = burst + Duration::from_secs(20);
        assert!(attention.shell_message_at(FLASH, 12, 99, later));
        assert_eq!(attention.quiet, HashSet::from([13]));
        // The last one gone changes the strip: its hint goes.
        assert!(attention.shell_message(ACTIVATED, 13, 0));
        assert!(!attention.has_quiet());
    }

    #[test]
    fn mark_all_seen_covers_marked_quiet_and_shown_windows_once() {
        let (mut attention, _) = after_a_burst();
        let seen = attention.mark_all_seen(&[40, 10, 1]);
        assert_eq!(seen.marked, [1]);
        assert_eq!(seen.quiet, 4);
        assert_eq!(seen.windows, [1, 10, 11, 12, 13, 40]);
        assert!(!attention.has_quiet());
        assert_eq!(attention.count(), 0);
        assert_eq!(attention.mark_all_seen(&[]), Seen::default());
    }

    #[test]
    fn with_no_mark_the_strips_windows_are_still_told() {
        let seen = Attention::default().mark_all_seen(&[7, 8]);
        assert!(seen.marked.is_empty());
        assert_eq!(seen.windows, [7, 8]);
    }

    #[test]
    fn the_undo_brings_back_marks_and_never_quiet_windows() {
        let (mut attention, _) = after_a_burst();
        let seen = attention.mark_all_seen(&[]);
        attention.restore(&seen.marked);
        assert!(attention.wants(1));
        assert_eq!(attention.count(), 1);
        assert!(!attention.has_quiet());
    }

    #[test]
    fn the_second_stop_leaves_out_windows_that_flashed_again_or_closed() {
        let mut attention = Attention::default();
        attention.repeat_stop(&[3, 1, 2, 4]);
        attention.shell_message(FLASH, 2, 99);
        // In front, so it gets no mark, but it is new attention all the same.
        attention.shell_message(FLASH, 3, 3);
        attention.shell_message(DESTROYED, 4, 0);
        assert_eq!(attention.take_stop_again(), [1]);
        assert!(attention.take_stop_again().is_empty());
    }
}
