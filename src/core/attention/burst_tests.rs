//! An app that starts or restarts flashes all its windows, again and again.

use super::*;

const FLASH: usize = 0x8006;
const ACTIVATED: usize = 4;

fn after(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
}

#[test]
fn windows_that_flash_again_and_again_in_a_burst_stay_unmarked() {
    let mut attention = Attention::default();
    let start = Instant::now();
    // As chrome://restart did: 11 windows, each once a second for 8 s.
    for second in 0..=8 {
        for hwnd in 10..21 {
            let now = after(start, second * 1_000 + hwnd as u64);
            attention.shell_message_at(FLASH, hwnd, 99, now);
            if second > 0 || hwnd >= 13 {
                assert_eq!(attention.count(), 0, "second {second}, window {hwnd}");
            }
        }
    }
    assert_eq!(attention.count(), 0);
}

#[test]
fn a_repeat_flash_in_a_burst_changes_nothing_on_screen() {
    let mut attention = Attention::default();
    let start = Instant::now();
    for hwnd in 10..14 {
        attention.shell_message_at(FLASH, hwnd, 99, start);
    }
    assert!(!attention.shell_message_at(FLASH, 10, 99, after(start, 1_000)));
    assert!(!attention.shell_message_at(FLASH, 15, 99, after(start, 1_100)));
}

#[test]
fn a_mark_from_before_the_burst_stays_when_its_window_flashes_in_it() {
    let mut attention = Attention::default();
    let start = Instant::now();
    attention.shell_message_at(FLASH, 1, 99, start);
    for second in 10..18 {
        for hwnd in [10, 1, 11, 12, 13] {
            attention.shell_message_at(FLASH, hwnd, 99, after(start, second * 1_000));
        }
        assert!(attention.wants(1), "second {second}");
        assert_eq!(attention.count(), 1, "second {second}");
    }
}

#[test]
fn a_mark_from_before_the_burst_that_was_seen_does_not_come_back_in_it() {
    let mut attention = Attention::default();
    let start = Instant::now();
    attention.shell_message_at(FLASH, 1, 99, start);
    for hwnd in [1, 10, 11, 12, 13] {
        attention.shell_message_at(FLASH, hwnd, 99, after(start, 10_000));
    }
    attention.shell_message_at(ACTIVATED, 1, 0, after(start, 10_500));
    attention.shell_message_at(FLASH, 1, 99, after(start, 11_000));
    assert!(!attention.wants(1));
}

#[test]
fn a_single_window_that_flashes_after_the_burst_gets_its_mark() {
    let mut attention = Attention::default();
    let start = Instant::now();
    for second in 0..=8 {
        for hwnd in 10..14 {
            attention.shell_message_at(FLASH, hwnd, 99, after(start, second * 1_000));
        }
    }
    let later = after(start, 8_000 + 3_001);
    assert!(attention.shell_message_at(FLASH, 10, 99, later));
    assert!(attention.wants(10));
    assert_eq!(attention.count(), 1);
}
