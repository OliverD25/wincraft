use std::time::Instant;

use windows_sys::Win32::Foundation::{GetLastError, ERROR_HOTKEY_ALREADY_REGISTERED, HWND};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
};

use crate::core::app::app;
use crate::core::hotkeys;
use crate::core::traits::Hotkey;
use crate::plugins::shortcut_detector::known;
use crate::plugins::shortcut_detector::owners::Owners;

/// Probe ids live far away from the host's sequential hotkey ids so a scan can
/// never unregister a hotkey a plugin is relying on.
const PROBE_ID_BASE: i32 = 0x7000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Free,
    TakenByApp,
    Windows,
    WinCraft,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Free => "Free",
            Status::TakenByApp => "App",
            Status::Windows => "Windows",
            Status::WinCraft => app().name,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub hotkey: Hotkey,
    pub status: Status,
    /// What the combination does, when that is known.
    pub meaning: String,
    /// Who holds it: "Windows", "WinCraft", an app, or empty when nobody
    /// does or nobody knows.
    pub holder: String,
    pub source: &'static str,
    /// Windows refused to give it to WinCraft, or keeps it for itself.
    pub taken: bool,
}

/// The Owner cell for a taken combination nobody could name.
pub const UNKNOWN_APP: &str = "unknown app";

/// The Owner cell of a combination Windows itself uses.
pub const WINDOWS: &str = "Windows";

impl Entry {
    /// The Owner cell: the holder, "unknown app" for a taken combination
    /// with none, and empty for a free one.
    pub fn owner(&self) -> &str {
        if self.holder.is_empty() && self.status == Status::TakenByApp {
            UNKNOWN_APP
        } else {
            &self.holder
        }
    }
}

#[derive(Clone)]
pub struct ScanResult {
    pub entries: Vec<Entry>,
    pub probed: usize,
    pub elapsed_ms: u32,
    /// Where the owners of taken combinations were looked up.
    pub owners: Owners,
}

impl ScanResult {
    pub fn count(&self, status: Status) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.status == status)
            .count()
    }

    pub fn find(&self, hotkey: Hotkey) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.hotkey == hotkey)
    }

    /// The parts of the bottom line, which the window joins with dots.
    pub fn summary(&self) -> [String; 4] {
        [
            format!(
                "{} combinations checked in {} ms",
                thousands(self.probed),
                self.elapsed_ms
            ),
            format!(
                "{} taken by apps",
                thousands(self.count(Status::TakenByApp))
            ),
            format!("{} Windows", thousands(self.count(Status::Windows))),
            format!("{} {}", thousands(self.count(Status::WinCraft)), app().name),
        ]
    }

    /// The bottom line as one text, for the log.
    pub fn status_line(&self) -> String {
        self.summary().join(" \u{b7} ")
    }
}

/// The 15 non-empty modifier sets, ordered the way the filter dropdown reads
/// rather than by bit value.
pub const HOOK_NOTE: &str =
    "Apps that use keyboard hooks (AutoHotkey, PowerToys) cannot be detected.";

pub fn modifier_sets() -> Vec<u32> {
    vec![
        MOD_WIN,
        MOD_WIN | MOD_ALT,
        MOD_WIN | MOD_CONTROL,
        MOD_WIN | MOD_SHIFT,
        MOD_WIN | MOD_CONTROL | MOD_ALT,
        MOD_WIN | MOD_CONTROL | MOD_SHIFT,
        MOD_WIN | MOD_ALT | MOD_SHIFT,
        MOD_WIN | MOD_CONTROL | MOD_ALT | MOD_SHIFT,
        MOD_CONTROL,
        MOD_CONTROL | MOD_ALT,
        MOD_CONTROL | MOD_SHIFT,
        MOD_CONTROL | MOD_ALT | MOD_SHIFT,
        MOD_ALT,
        MOD_ALT | MOD_SHIFT,
        MOD_SHIFT,
    ]
}

pub fn scan(probe_hwnd: HWND, wincraft: &[(String, String, Hotkey)], owners: Owners) -> ScanResult {
    let start = Instant::now();
    let keys = hotkeys::all_keys();
    let sets = modifier_sets();
    let mut entries = Vec::with_capacity(sets.len() * keys.len());
    let mut next_id = PROBE_ID_BASE;

    for modifiers in sets {
        for vk in &keys {
            let taken = probe_taken(probe_hwnd, next_id, modifiers, *vk);
            next_id += 1;
            let hotkey = Hotkey {
                modifiers: modifiers | MOD_NOREPEAT,
                vk: *vk,
            };
            let mut entry = classify(hotkey, taken, owner_in(wincraft, hotkey));
            owners.apply(&mut entry);
            entries.push(entry);
        }
    }

    let probed = entries.len();
    ScanResult {
        entries,
        probed,
        elapsed_ms: start.elapsed().as_millis() as u32,
        owners,
    }
}

pub fn verdict(probe_hwnd: HWND, hotkey: Hotkey, wincraft: &[(String, String, Hotkey)]) -> Entry {
    if known::is_reserved(hotkey) {
        let meaning = known::meaning(hotkey).unwrap_or("Windows keeps this one");
        return Entry {
            hotkey,
            status: Status::Windows,
            meaning: meaning.to_string(),
            holder: WINDOWS.to_string(),
            source: "windows list",
            taken: true,
        };
    }
    let taken = probe_taken(
        probe_hwnd,
        PROBE_ID_BASE - 1,
        hotkey.modifiers & !MOD_NOREPEAT,
        hotkey.vk,
    );
    classify(hotkey, taken, owner_in(wincraft, hotkey))
}

/// One line as the Check a shortcut box and `--hotkey-verdict` show it:
/// "App · owner — meaning", "WinCraft — command", "Windows — meaning" or
/// "Free · no app or Windows shortcut uses it".
pub fn verdict_text(entry: &Entry) -> String {
    match entry.status {
        Status::Free => "Free \u{b7} no app or Windows shortcut uses it".to_string(),
        Status::TakenByApp if entry.meaning.is_empty() => {
            format!("App \u{b7} {}", entry.owner())
        }
        Status::TakenByApp => {
            format!("App \u{b7} {} \u{2014} {}", entry.owner(), entry.meaning)
        }
        Status::Windows if known::is_reserved(entry.hotkey) => format!(
            "Windows \u{2014} reserved, no app can have it: {}",
            entry.meaning
        ),
        Status::Windows => format!("Windows \u{2014} {}", entry.meaning),
        Status::WinCraft => format!("{} \u{2014} {}", app().name, entry.meaning),
    }
}

/// Pure decision table, kept apart from the Win32 probe so it can be tested.
/// A combination on the Windows list is Windows' whether or not the probe
/// failed: the shell holds most of them. `Owners::apply` names an app in
/// its place only when that is certain.
pub fn classify(hotkey: Hotkey, probe_failed: bool, wincraft: Option<(&str, &str)>) -> Entry {
    if let Some((plugin, label)) = wincraft {
        return Entry {
            hotkey,
            status: Status::WinCraft,
            meaning: format!("{plugin}: {label}"),
            holder: app().name.to_string(),
            source: app().name,
            taken: true,
        };
    }
    match known::meaning(hotkey) {
        Some(meaning) => Entry {
            hotkey,
            status: Status::Windows,
            meaning: meaning.to_string(),
            holder: WINDOWS.to_string(),
            source: "windows list",
            taken: probe_failed,
        },
        None => Entry {
            hotkey,
            status: if probe_failed {
                Status::TakenByApp
            } else {
                Status::Free
            },
            meaning: String::new(),
            holder: String::new(),
            source: "probe",
            taken: probe_failed,
        },
    }
}

fn owner_in(wincraft: &[(String, String, Hotkey)], hotkey: Hotkey) -> Option<(&str, &str)> {
    wincraft
        .iter()
        .find(|(_, _, mine)| *mine == hotkey)
        .map(|(plugin, label, _)| (plugin.as_str(), label.as_str()))
}

fn probe_taken(hwnd: HWND, id: i32, modifiers: u32, vk: u32) -> bool {
    if unsafe { RegisterHotKey(hwnd, id, modifiers, vk) } != 0 {
        unsafe { UnregisterHotKey(hwnd, id) };
        return false;
    }
    let error = unsafe { GetLastError() };
    if error == ERROR_HOTKEY_ALREADY_REGISTERED {
        return true;
    }
    log::debug!(
        "probe of {} failed with error {error}, treating it as free",
        hotkeys::format(Hotkey {
            modifiers: modifiers | MOD_NOREPEAT,
            vk
        })
    );
    false
}

fn thousands(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> Hotkey {
        hotkeys::parse(text).expect(text)
    }

    #[test]
    fn there_are_fifteen_modifier_sets() {
        let sets = modifier_sets();
        assert_eq!(sets.len(), 15);
        for (index, set) in sets.iter().enumerate() {
            assert_ne!(*set, 0);
            assert!(!sets[index + 1..].contains(set), "{set} appears twice");
        }
    }

    #[test]
    fn wincraft_wins_over_everything_else() {
        let entry = classify(
            key("Win+E"),
            true,
            Some(("ScreenDimmer", "Toggle monitor 1")),
        );
        assert_eq!(entry.status, Status::WinCraft);
        assert_eq!(entry.meaning, "ScreenDimmer: Toggle monitor 1");
        assert_eq!(entry.owner(), "WinCraft");
        assert_eq!(
            verdict_text(&entry),
            "WinCraft \u{2014} ScreenDimmer: Toggle monitor 1"
        );
    }

    #[test]
    fn a_windows_shortcut_the_shell_holds_is_windows_not_app() {
        let entry = classify(key("Win+E"), true, None);
        assert_eq!(entry.status, Status::Windows);
        assert_eq!(entry.meaning, "Open File Explorer");
        assert_eq!(entry.owner(), "Windows");
        assert!(entry.taken);
        assert_eq!(entry.source, "windows list");
        assert_eq!(verdict_text(&entry), "Windows \u{2014} Open File Explorer");
    }

    #[test]
    fn the_windows_list_explains_a_combination_the_probe_won() {
        let entry = classify(key("Win+E"), false, None);
        assert_eq!(entry.status, Status::Windows);
        assert_eq!(entry.meaning, "Open File Explorer");
        assert!(!entry.taken);
        assert_eq!(verdict_text(&entry), "Windows \u{2014} Open File Explorer");
    }

    #[test]
    fn an_unknown_combination_that_registers_is_free() {
        let entry = classify(key("Win+Alt+F7"), false, None);
        assert_eq!(entry.status, Status::Free);
        assert!(entry.meaning.is_empty());
        assert!(entry.owner().is_empty());
        assert_eq!(
            verdict_text(&entry),
            "Free \u{b7} no app or Windows shortcut uses it"
        );
    }

    #[test]
    fn every_verdict_starts_with_its_short_status_word() {
        let unknown_app = classify(key("Ctrl+Alt+F9"), true, None);
        assert_eq!(verdict_text(&unknown_app), "App \u{b7} unknown app");
        assert_eq!(unknown_app.owner(), "unknown app");
        let mut named = unknown_app.clone();
        named.holder = "ShareX, probably".to_string();
        named.meaning = "Capture a region".to_string();
        assert_eq!(
            verdict_text(&named),
            "App \u{b7} ShareX, probably \u{2014} Capture a region"
        );
        let words: Vec<&str> = [
            Status::Free,
            Status::TakenByApp,
            Status::Windows,
            Status::WinCraft,
        ]
        .iter()
        .map(|status| status.label())
        .collect();
        assert_eq!(words, ["Free", "App", "Windows", "WinCraft"]);
    }

    #[test]
    fn a_reserved_key_has_no_prefix_in_its_meaning() {
        // Win+L is reserved, so the verdict never probes it.
        let entry = verdict(std::ptr::null_mut(), key("Win+L"), &[]);
        assert_eq!(entry.status, Status::Windows);
        assert_eq!(entry.meaning, "Lock the PC");
        assert_eq!(
            verdict_text(&entry),
            "Windows \u{2014} reserved, no app can have it: Lock the PC"
        );
    }

    #[test]
    fn the_bottom_line_groups_thousands_and_joins_with_dots() {
        let entries = vec![
            classify(key("Win+E"), false, None),
            classify(key("Ctrl+Alt+F9"), true, None),
            classify(key("Win+Alt+S"), false, Some(("ShortcutManager", "Open"))),
        ];
        let scan = ScanResult {
            entries,
            probed: 1_575,
            elapsed_ms: 57,
            owners: Owners::default(),
        };
        assert_eq!(
            scan.status_line(),
            "1,575 combinations checked in 57 ms \u{b7} 1 taken by apps \u{b7} 1 Windows \u{b7} 1 WinCraft"
        );
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_575), "1,575");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }
}
