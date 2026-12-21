//! Telling windows apart by their program and title, for anything that
//! has to find a window again after it was closed and opened, or after a
//! restart: LayoutKeeper's saved layout, WindowNamer's names and
//! QuickJump's pins.

/// Left, top, right, bottom in screen pixels, as `GetWindowRect` reports it.
pub type Rect = [i32; 4];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowIdentity {
    pub exe: String,
    pub name: Option<String>,
    pub title: String,
    pub rect: Rect,
    pub maximized: bool,
    /// The taskbar group; empty for windows saved before groups were kept.
    pub group: String,
}

/// The browsers append their product name to the page title. A window the
/// user named through "Name window…" shows the bare name instead, and keeps
/// it across tab changes and reboots, which makes it the best key there is.
/// Edge writes a zero-width space inside its product name.
pub const PRODUCT_SUFFIXES: &[&str] = &[
    " - Google Chrome",
    " - Microsoft Edge",
    " - Microsoft\u{200b} Edge",
    " - Mozilla Firefox",
    " - Brave",
];

/// A browser window's page title, without the product name the browser
/// adds; None for any other title, a window the user named in Chrome among
/// them.
pub fn page_title(title: &str) -> Option<&str> {
    PRODUCT_SUFFIXES
        .iter()
        .find_map(|suffix| title.strip_suffix(suffix))
}

/// The title without a browser's product name, or the whole title.
pub fn bare_title(title: &str) -> &str {
    page_title(title).unwrap_or(title).trim()
}

/// Whether `title` holds `part`, in any case. An empty part is in every
/// title.
pub fn title_contains(title: &str, part: &str) -> bool {
    title.to_lowercase().contains(&title_key(part))
}

/// The program's file name in lower case, the part of its path that stays
/// the same when an app updates itself into a new folder.
pub fn exe_key(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

/// The browsers keep their product name in front of each web app's name:
/// "Chrome · Gemini".
pub fn browser_name(exe: &str) -> Option<&'static str> {
    match exe {
        "chrome.exe" => Some("Chrome"),
        "msedge.exe" => Some("Edge"),
        "firefox.exe" => Some("Firefox"),
        "brave.exe" => Some("Brave"),
        _ => None,
    }
}

/// A name for a program known only by its file: "telegram.exe" -> "Telegram".
pub fn program_name(exe: &str) -> String {
    if let Some(browser) = browser_name(exe) {
        return browser.to_string();
    }
    let stem = exe.strip_suffix(".exe").unwrap_or(exe);
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => exe.to_string(),
    }
}

pub fn name_from_title(title: &str) -> Option<String> {
    if title.is_empty()
        || PRODUCT_SUFFIXES
            .iter()
            .any(|suffix| title.ends_with(suffix))
    {
        return None;
    }
    Some(title.to_string())
}

impl WindowIdentity {
    /// The label a person recognises: the name when there is one.
    pub fn label(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.title)
    }

    pub fn new(exe: &str, title: &str, rect: Rect, maximized: bool) -> Self {
        Self {
            exe: exe.to_string(),
            name: name_from_title(title),
            title: title.to_string(),
            rect,
            maximized,
            group: String::new(),
        }
    }

    pub fn in_group(mut self, group: &str) -> Self {
        self.group = group.to_string();
        self
    }
}

/// What two titles are compared by: case and the spaces around do not count.
pub fn title_key(title: &str) -> String {
    title.trim().to_lowercase()
}

/// For each of one app's window titles, whether another window of that app
/// has the same title. Titles are the names a person sees, so a WindowNamer
/// name stands for the window. A restore cannot tell such windows apart.
/// Empty titles are never flagged; windows of different apps are not
/// compared, because the caller gives one app's titles at a time.
pub fn same_titles(titles: &[&str]) -> Vec<bool> {
    let keys: Vec<String> = titles.iter().map(|title| title_key(title)).collect();
    keys.iter()
        .map(|key| !key.is_empty() && keys.iter().filter(|other| *other == key).count() > 1)
        .collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Matching {
    /// (saved index, live index)
    pub pairs: Vec<(usize, usize)>,
    pub unmatched_saved: Vec<usize>,
    pub unmatched_live: Vec<usize>,
}

/// One way to tell that a saved window and a live one are the same.
type Rule<'a> = &'a dyn Fn(&WindowIdentity, &WindowIdentity) -> bool;

/// Pairs saved windows with live ones, strongest evidence first. Each live
/// window is used at most once, and a pass only sees what earlier passes left.
pub fn match_windows(saved: &[WindowIdentity], live: &[WindowIdentity]) -> Matching {
    let mut saved_used = vec![false; saved.len()];
    let mut live_used = vec![false; live.len()];
    let mut pairs = Vec::new();

    let unique_rect = |rect: &Rect, exe: &str| {
        live.iter()
            .filter(|window| window.exe == exe && &window.rect == rect)
            .count()
            == 1
    };

    // Apps other than the browsers often keep one window whose title
    // changes with what it shows (Telegram shows the open chat). When a
    // taskbar group holds exactly one window on each side, it is the same.
    let alone_in_group = |group: &str| {
        !group.is_empty()
            && saved.iter().filter(|window| window.group == group).count() == 1
            && live.iter().filter(|window| window.group == group).count() == 1
    };

    let rules: [Rule; 5] = [
        &|s, l| s.name.is_some() && s.name == l.name,
        &|s, l| s.title == l.title && s.rect == l.rect,
        &|s, l| s.title == l.title,
        // Most windows are maximized and share one rectangle, so a rectangle
        // only identifies a window that is neither maximized nor duplicated.
        &|s, l| !s.maximized && !l.maximized && s.rect == l.rect && unique_rect(&l.rect, &l.exe),
        &|s, l| s.group == l.group && alone_in_group(&s.group),
    ];

    for rule in rules {
        for (s_index, s) in saved.iter().enumerate() {
            if saved_used[s_index] {
                continue;
            }
            let found = live
                .iter()
                .enumerate()
                .find(|(l_index, l)| !live_used[*l_index] && s.exe == l.exe && rule(s, l));
            if let Some((l_index, _)) = found {
                saved_used[s_index] = true;
                live_used[l_index] = true;
                pairs.push((s_index, l_index));
            }
        }
    }

    pairs.sort_unstable();
    Matching {
        pairs,
        unmatched_saved: (0..saved.len()).filter(|i| !saved_used[*i]).collect(),
        unmatched_live: (0..live.len()).filter(|i| !live_used[*i]).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Rect = [-11, -11, 3851, 2099];

    fn chrome(title: &str, rect: Rect, maximized: bool) -> WindowIdentity {
        WindowIdentity::new("chrome.exe", title, rect, maximized)
    }

    #[test]
    fn the_deck_window_saved_under_its_old_title_is_still_found() {
        let saved = WindowIdentity::new("wincraft.exe", "WinCraft \u{b7} ClaudeDeck", FULL, true)
            .in_group("WinCraft.ClaudeDeck");
        let live = WindowIdentity::new("wincraft.exe", "WinCraft \u{b7} Fleet", FULL, false)
            .in_group("WinCraft.ClaudeDeck");
        assert_eq!(match_windows(&[saved], &[live]).pairs, [(0, 0)]);
    }

    #[test]
    fn a_bare_title_drops_the_browser_name_only() {
        assert_eq!(bare_title("Inbox - Gmail - Google Chrome"), "Inbox - Gmail");
        assert_eq!(bare_title(" Thesis "), "Thesis");
        assert_eq!(page_title("Thesis"), None);
    }

    #[test]
    fn a_title_holds_a_part_in_any_case() {
        assert!(title_contains("Inbox - Gmail - Google Chrome", "gmail"));
        assert!(title_contains("Anything", ""));
        assert!(title_contains("Anything", "  THING "));
        assert!(!title_contains("Inbox", "Outlook"));
    }

    #[test]
    fn a_program_is_known_by_its_file_name() {
        assert_eq!(
            exe_key(r"C:\Users\a\AppData\Local\AnthropicClaude\app-1.2\Claude.exe"),
            "claude.exe"
        );
        assert_eq!(exe_key("chrome.exe"), "chrome.exe");
        assert_eq!(exe_key(""), "");
    }

    #[test]
    fn a_named_window_has_no_product_suffix() {
        assert_eq!(
            name_from_title("Dev Sandbox Workspace").as_deref(),
            Some("Dev Sandbox Workspace")
        );
        assert_eq!(name_from_title("Dashboard - SerpApi - Google Chrome"), None);
        assert_eq!(name_from_title("New tab - Microsoft\u{200b} Edge"), None);
        assert_eq!(name_from_title(""), None);
    }

    #[test]
    fn the_name_beats_a_matching_title() {
        // The title matches the second live window, the name the first.
        let saved = vec![chrome("Research", FULL, true)];
        let mut other = chrome("x - Google Chrome", FULL, true);
        other.title = "Research".to_string();
        other.name = Some("Something else".to_string());
        let live = vec![chrome("Research", [0, 0, 10, 10], false), other];

        let matching = match_windows(&saved, &live);
        assert_eq!(matching.pairs, vec![(0, 0)]);
    }

    #[test]
    fn a_maximized_rect_never_matches_alone() {
        let saved = vec![chrome("Old page - Google Chrome", FULL, true)];
        let live = vec![chrome("New page - Google Chrome", FULL, true)];
        let matching = match_windows(&saved, &live);
        assert!(matching.pairs.is_empty());
        assert_eq!(matching.unmatched_saved, vec![0]);
        assert_eq!(matching.unmatched_live, vec![0]);
    }

    #[test]
    fn a_unique_restored_rect_matches_when_the_title_changed() {
        let rect = [100, 100, 900, 700];
        let saved = vec![chrome("Old page - Google Chrome", rect, false)];
        let live = vec![
            chrome("New page - Google Chrome", rect, false),
            chrome("Other - Google Chrome", FULL, true),
        ];
        assert_eq!(match_windows(&saved, &live).pairs, vec![(0, 0)]);
    }

    #[test]
    fn a_shared_restored_rect_is_not_evidence() {
        let rect = [100, 100, 900, 700];
        let saved = vec![chrome("Old - Google Chrome", rect, false)];
        let live = vec![
            chrome("A - Google Chrome", rect, false),
            chrome("B - Google Chrome", rect, false),
        ];
        assert!(match_windows(&saved, &live).pairs.is_empty());
    }

    #[test]
    fn leftovers_on_both_sides_are_reported_and_each_window_is_used_once() {
        let saved = vec![
            chrome("Mail", FULL, true),
            chrome("Mail", FULL, true),
            chrome("Gone", FULL, true),
        ];
        let live = vec![
            chrome("Mail", FULL, true),
            chrome("Fresh - Google Chrome", FULL, true),
        ];
        let matching = match_windows(&saved, &live);
        assert_eq!(matching.pairs, vec![(0, 0)]);
        assert_eq!(matching.unmatched_saved, vec![1, 2]);
        assert_eq!(matching.unmatched_live, vec![1]);
    }

    fn telegram(title: &str) -> WindowIdentity {
        WindowIdentity::new("telegram.exe", title, FULL, true).in_group("Telegram.TelegramDesktop")
    }

    #[test]
    fn a_lone_window_in_its_group_matches_whatever_its_title() {
        let saved = vec![telegram("Saved Messages")];
        let live = vec![telegram("Family chat")];
        assert_eq!(match_windows(&saved, &live).pairs, vec![(0, 0)]);
    }

    #[test]
    fn two_windows_in_a_group_are_not_guessed() {
        let saved = vec![telegram("Saved Messages"), telegram("Work chat")];
        let live = vec![telegram("Family chat")];
        assert!(match_windows(&saved, &live).pairs.is_empty());

        let saved = vec![telegram("Saved Messages")];
        let live = vec![telegram("Family chat"), telegram("Work chat")];
        assert!(match_windows(&saved, &live).pairs.is_empty());
    }

    #[test]
    fn windows_without_a_group_never_match_by_being_alone() {
        let saved = vec![chrome("Old - Google Chrome", FULL, true)];
        let live = vec![chrome("New - Google Chrome", FULL, true)];
        assert!(match_windows(&saved, &live).pairs.is_empty());
    }

    #[test]
    fn another_program_never_matches() {
        let saved = vec![chrome("Notes", FULL, true)];
        let live = vec![WindowIdentity::new("msedge.exe", "Notes", FULL, true)];
        assert!(match_windows(&saved, &live).pairs.is_empty());
    }

    #[test]
    fn windows_that_share_a_title_are_flagged_whatever_the_case() {
        assert_eq!(
            same_titles(&["Inbox", "inbox ", "Docs", "INBOX"]),
            [true, true, false, true]
        );
        assert_eq!(same_titles(&["A", "B"]), [false, false]);
        assert!(same_titles(&[]).is_empty());
    }

    #[test]
    fn empty_titles_are_never_flagged() {
        assert_eq!(same_titles(&["", "  ", ""]), [false, false, false]);
    }

    #[test]
    fn a_name_given_by_hand_ends_the_clash() {
        // Two browser windows with the same page title; one is named.
        assert_eq!(
            same_titles(&["New Tab - Google Chrome", "Work"]),
            [false, false]
        );
        assert_eq!(
            same_titles(&["New Tab - Google Chrome", "New Tab - Google Chrome"]),
            [true, true]
        );
    }
}
