//! What Fleet asks of the Claude app for a chat: open it,
//! rename it. A session in a terminal has its terminal brought forward. A chat with a window of its own is brought forward; the rest
//! is shown in the app's main window through the app's link for the chat
//! (see `core::claude_app`). When a step fails, WinCraft says so in a
//! notice that names Fleet. Rename asks for the new name in WinCraft's rename box, then
//! changes it in the app, so there is one name for the chat.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::core::app::app;
use crate::core::ui_bridge::{ArrangeAction, HostChannel, HostRequest, Prompt};
use crate::core::{agents, claude_app, host, terminal_window, window_names};

use super::window::bring_forward;

/// The `host::post_to_plugins` ids a worker or the list sends: a notice
/// is waiting, or the rename box should open. Both are handled on the host
/// thread.
pub(crate) const NOTICE_POST_ID: usize = 0xC1A0_DEC1;
pub(crate) const RENAME_POST_ID: usize = 0xC1A0_DEC2;
/// The number of the rename box's question.
pub(crate) const PROMPT_RENAME_CHAT: u32 = 1;

static PENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// The chat being renamed, while the rename box is open.
static RENAMING: Mutex<Option<Renaming>> = Mutex::new(None);

/// A chat whose rename box is open: its id (for its link), its title now,
/// and its window if it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Renaming {
    pub id: String,
    pub title: String,
    pub window: Option<isize>,
}
/// Windows whose WindowNamer name is to be cleared by the list.
static CLEARS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// How a chat is opened: its own window, the app's link for it, or not at
/// all. Fleet never presses buttons in the app to open a chat.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum OpenWay {
    Window(isize),
    /// It runs in a terminal: that window, with its tab.
    Terminal,
    Link,
    NoLink,
}

/// Decides how a chat is opened. A chat with a window of its own is brought
/// forward; else the app's link shows it; a chat the app has no link for
/// is not opened. A session in a terminal has no other way: its window can
/// hold more tabs than one.
pub(crate) fn open_way(window: Option<isize>, id: &str) -> OpenWay {
    match window {
        _ if agents::in_terminal(id) => OpenWay::Terminal,
        Some(window) => OpenWay::Window(window),
        None if agents::chat_link(id).is_some() => OpenWay::Link,
        None => OpenWay::NoLink,
    }
}

/// Opens the chat: its window when it has one, else the chat in the app
/// through its link.
pub(super) fn open_chat(window: Option<isize>, id: &str, title: &str, to_host: &HostChannel) {
    match open_way(window, id) {
        OpenWay::Window(_) => bring_forward(window, to_host),
        OpenWay::Terminal => {
            bring_forward(window, to_host);
            open_terminal(id, title);
        }
        OpenWay::Link => open_in_app(id, title),
        OpenWay::NoLink => {
            log::info!("Fleet: \"{title}\" has no link in the Claude app; not opened");
            say(not_opened_notice(id, title.trim()));
        }
    }
}

/// Opens a chat the palette found with no window of its own, as a click
/// on its row would.
pub(super) fn open_without_window(id: &str, title: &str) {
    match open_way(None, id) {
        OpenWay::Link => open_in_app(id, title),
        OpenWay::Terminal => open_terminal(id, title),
        _ => say(not_opened_notice(id, title.trim())),
    }
}

/// Brings the terminal of a session to the front, with its tab where that
/// is possible.
fn open_terminal(id: &str, title: &str) {
    let gone = terminal_gone_notice(title.trim());
    match agents::terminal_of(id) {
        Some(console) => terminal_window::show(console, move || say(gone)),
        None => say(gone),
    }
}

/// The words of the notice when a session's terminal has no window that can
/// be shown. A terminal inside another program has none either.
pub fn terminal_gone_notice(title: &str) -> String {
    format!("{list} could not find the terminal of \"{title}\". It may be closed, or inside another program.", list = app().list_name)
}

/// The words of the notice for a chat that nothing here can show.
fn not_opened_notice(id: &str, title: &str) -> String {
    match agents::go_on_command(id) {
        Some(command) => no_terminal_notice(title, &command),
        None => no_link_notice(title),
    }
}

/// The words of the notice for a chat of an agent with no app, when the
/// terminal it runs in is not known.
pub fn no_terminal_notice(title: &str, command: &str) -> String {
    format!("{list} knows no open terminal with \"{title}\". If the chat is closed, go on with it in a terminal: {command}", list = app().list_name)
}

/// The words of the notice when the app has no chat to open. It names
/// the list, so the user knows who is talking.
pub fn no_link_notice(title: &str) -> String {
    format!("{list} cannot open \"{title}\" in the Claude app: it has no chat there. Open it where it runs.", list = app().list_name)
}

/// The words of the notice when the app cannot show the chat. It names
/// the list, so the user knows who is talking.
pub fn show_failed_notice(title: &str) -> String {
    format!(
        "{list} could not show \"{title}\" in the Claude app.",
        list = app().list_name
    )
}

/// Makes the app's main window show the chat, also when the chat has a
/// window of its own.
pub(super) fn show_in_app(id: &str, title: &str) {
    #[cfg(test)]
    SHOWN.with_borrow_mut(|shown| shown.push(id.to_string()));
    if !agents::show_chat(id) {
        say(show_failed_notice(title.trim()));
    }
}

#[cfg(test)]
thread_local! {
    /// The chats a test asked to see in the app's main window.
    pub(super) static SHOWN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What the row says while the chat is being opened in the app.
pub(crate) const OPENING_LINE: &str = "Opening in the Claude app\u{2026}";
/// A second open of the same chat within this long of the first is ignored.
const REPEAT: Duration = Duration::from_secs(2);
/// An open that never reported its end is forgotten after this long.
const STALE: Duration = Duration::from_secs(15);

/// The chats being opened in the app, and when each open began and ended.
#[derive(Default)]
pub(crate) struct Opening {
    entries: Vec<(String, Instant, Option<Instant>)>,
}

impl Opening {
    /// Whether the open may start. False for a chat that is being opened,
    /// or was opened a moment ago: a double-click must open it once.
    pub(crate) fn begin(&mut self, title: &str, now: Instant) -> bool {
        self.entries.retain(|(_, began, ended)| match ended {
            Some(ended) => now.saturating_duration_since(*ended) < REPEAT,
            None => now.saturating_duration_since(*began) < STALE,
        });
        if self.entries.iter().any(|(name, _, _)| name == title) {
            return false;
        }
        self.entries.push((title.to_string(), now, None));
        true
    }

    pub(crate) fn end(&mut self, title: &str, now: Instant) {
        for (name, _, ended) in &mut self.entries {
            if name == title && ended.is_none() {
                *ended = Some(now);
            }
        }
    }

    /// Whether the chat's open is still running.
    pub(crate) fn is_opening(&self, title: &str, now: Instant) -> bool {
        self.entries.iter().any(|(name, began, ended)| {
            name == title && ended.is_none() && now.saturating_duration_since(*began) < STALE
        })
    }
}

static OPENING: Mutex<Opening> = Mutex::new(Opening {
    entries: Vec::new(),
});

/// Opens a kept chat the Claude app archived or no longer has: an archived
/// one through the app's link, as any chat without a window; for one the
/// app no longer has, a notice says so.
pub(super) fn open_away(away: super::keep::Away, id: &str, title: &str) {
    match away {
        super::keep::Away::Archived => open_in_app_or(id, title, super::keep::archived_notice),
        super::keep::Away::NotFound => say(super::keep::not_found_notice(title.trim())),
    }
}

fn open_in_app(id: &str, title: &str) {
    open_in_app_or(id, title, show_failed_notice);
}

/// Opens the chat through the app's link; `failed` words the notice when
/// Windows could not open it.
fn open_in_app_or(id: &str, title: &str, failed: fn(&str) -> String) {
    open_once(title, failed, |finished| {
        agents::show_chat_then(id, finished)
    });
}

/// Runs `show`, which opens the title's chat or project in the app and
/// calls what it gets when it is done; not while the same one is being
/// opened. False from `show` says `failed` in a notice.
pub(super) fn open_once(
    title: &str,
    failed: fn(&str) -> String,
    show: impl FnOnce(Box<dyn FnOnce() + Send>) -> bool,
) {
    let allowed = OPENING
        .lock()
        .map(|mut opening| opening.begin(title, Instant::now()))
        .unwrap_or(true);
    if !allowed {
        log::info!("Fleet: \"{title}\" is already being opened; the repeat is ignored");
        return;
    }
    let name = title.to_string();
    let shown = show(Box::new(move || {
        if let Ok(mut opening) = OPENING.lock() {
            opening.end(&name, Instant::now());
        }
    }));
    if !shown {
        say(failed(title.trim()));
    }
}

/// Puts "Opening in the Claude app…" on the rows of the chats being
/// opened, so a click shows something at once.
pub(super) fn show_opening(chats: &mut [super::model::Chat]) {
    let Ok(opening) = OPENING.lock() else {
        return;
    };
    let now = Instant::now();
    for chat in chats {
        if chat.window.is_none() && opening.is_opening(&chat.title, now) {
            chat.text = Some(OPENING_LINE.to_string());
        }
    }
}

/// Starts a rename: the host thread opens the rename box.
pub(super) fn ask_rename(id: &str, title: &str, window: Option<isize>) {
    log::info!("Fleet: asking for a new name for \"{title}\"");
    if let Ok(mut renaming) = RENAMING.lock() {
        *renaming = Some(Renaming {
            id: id.to_string(),
            title: title.to_string(),
            window,
        });
    }
    host::post_to_plugins(RENAME_POST_ID);
}

/// Opens the rename box, started with the chat's name now. Host thread.
pub(crate) fn ask_pending_rename(plugin: &str) {
    let Some(Renaming { title, window, .. }) =
        RENAMING.lock().ok().and_then(|renaming| renaming.clone())
    else {
        log::info!("Fleet: the rename box was asked for with no chat waiting");
        return;
    };
    host::ask(Prompt {
        plugin: plugin.to_string(),
        id: PROMPT_RENAME_CHAT,
        target: window.unwrap_or(0),
        chip: "Rename".to_string(),
        placeholder: format!("Name for \u{201c}{title}\u{201d}"),
        text: title,
        action: "Rename to".to_string(),
        subtitle: "Claude chat".to_string(),
        ..Default::default()
    });
}

/// What a typed name asks for: the chat's app title now, the new name, and
/// the window whose WindowNamer name is to be cleared.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RenamePlan {
    pub id: String,
    pub title: String,
    pub name: String,
    pub clear: Option<isize>,
    /// The chat's own window, when it has one.
    pub window: Option<isize>,
}

/// Decides what the answer of the rename box asks for. The chat is named by
/// its title in the Claude app (the session title), as kept when the box
/// was opened, never by a window title or a WindowNamer name.
pub(crate) fn plan_rename(
    renaming: Option<Renaming>,
    window: isize,
    typed: &str,
    namer_name: bool,
) -> Option<RenamePlan> {
    let Some(Renaming { id, title, .. }) = renaming else {
        log::info!("Fleet: a rename answer came with no rename waiting; ignored");
        return None;
    };
    let name = typed.trim();
    if name.is_empty() || name == title {
        log::info!("Fleet: rename \"{title}\": the name is empty or the same; nothing done");
        return None;
    }
    Some(RenamePlan {
        id,
        title,
        name: name.to_string(),
        clear: (window != 0 && namer_name).then_some(window),
        window: (window != 0).then_some(window),
    })
}

/// The new name was typed. Renames the chat in the app, and drops the
/// WindowNamer name of its window: the app sets the window title itself.
pub(crate) fn rename_answered(window: isize, name: &str) {
    let renaming = RENAMING
        .lock()
        .ok()
        .and_then(|mut renaming| renaming.take());
    rename_answered_with(renaming, window, name, |plan| {
        claude_app::rename_chat(&plan.id, &plan.title, &plan.name, plan.window, say);
    });
}

/// `rename_answered` with the rename that waited, and the start of the
/// rename in the app, given.
pub(crate) fn rename_answered_with(
    renaming: Option<Renaming>,
    window: isize,
    typed: &str,
    start: impl FnOnce(&RenamePlan),
) {
    let namer_name = window != 0 && window_names::custom(window).is_some();
    let Some(plan) = plan_rename(renaming, window, typed, namer_name) else {
        return;
    };
    log::info!(
        "Fleet: rename answer: \"{}\" becomes \"{}\" in the Claude app",
        plan.title,
        plan.name
    );
    start(&plan);
    if let Some(window) = plan.clear {
        if let Ok(mut clears) = CLEARS.lock() {
            clears.push(window);
        }
    }
}

/// Clears the WindowNamer names that are waiting. Runs in the list's
/// refresh, which can reach WindowNamer through the host.
pub(super) fn send_pending_clears(to_host: &HostChannel) {
    let windows = CLEARS
        .lock()
        .map(|mut clears| std::mem::take(&mut *clears))
        .unwrap_or_default();
    for hwnd in windows {
        to_host.send(HostRequest::Arrange {
            plugin: super::ID.to_string(),
            action: ArrangeAction::Rename { hwnd, name: None },
        });
    }
}

/// Shows a notice, from any thread.
pub(super) fn say(text: String) {
    log::info!("Fleet: notice waiting: {text}");
    if let Ok(mut pending) = PENDING.lock() {
        pending.push(text);
    }
    host::post_to_plugins(NOTICE_POST_ID);
}

/// Shows the waiting notices. Runs on the host thread.
pub(crate) fn show_pending() {
    let texts = PENDING
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default();
    for text in texts {
        host::notify(app().list_name, &text);
    }
}

/// For tests: the rename that waits for the host thread.
#[cfg(test)]
pub(super) fn pending_rename() -> Option<Renaming> {
    RENAMING.lock().ok().and_then(|renaming| renaming.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renaming(id: &str, title: &str, window: Option<isize>) -> Renaming {
        Renaming {
            id: id.to_string(),
            title: title.to_string(),
            window,
        }
    }

    fn plain(title: &str) -> crate::plugins::fleet::model::Chat {
        use crate::plugins::fleet::model::{Chat, Mark};
        Chat {
            away: None,
            server: None,
            id: title.into(),
            title: title.to_string(),
            folder: None,
            branch: None,
            model: None,
            parent: None,
            created: 0,
            mark: Mark::Unknown,
            since: None,
            jobs: 0,
            window: None,
            text: None,
            full: None,
            fork: None,
            terminal: None,
            news: false,
            job_on: None,
            focused_at: None,
            context: None,
        }
    }

    #[test]
    fn the_notice_for_a_chat_that_cannot_be_shown_names_fleet_and_the_chat() {
        assert_eq!(
            show_failed_notice("Fix login"),
            "WinCraft Chats could not show \"Fix login\" in the Claude app."
        );
    }

    #[test]
    fn a_chat_with_its_own_window_is_brought_forward_even_with_a_link() {
        assert_eq!(open_way(Some(7), "local_abc"), OpenWay::Window(7));
        assert_eq!(open_way(Some(7), "3f2a9c1e"), OpenWay::Window(7));
    }

    #[test]
    fn a_session_in_a_terminal_always_opens_through_its_terminal() {
        assert_eq!(open_way(None, "terminal/0f3a"), OpenWay::Terminal);
        // The window alone would leave another tab in front.
        assert_eq!(open_way(Some(7), "terminal/0f3a"), OpenWay::Terminal);
        // It is not listed any more.
        assert_eq!(agents::terminal_of("terminal/0f3a"), None);
        assert_eq!(
            terminal_gone_notice("Fix login"),
            "WinCraft Chats could not find the terminal of \"Fix login\". It may be closed, or inside another program."
        );
    }

    #[test]
    fn a_chat_with_no_window_opens_by_its_link_only_when_the_app_has_one() {
        assert_eq!(open_way(None, "local_abc-1"), OpenWay::Link);
        assert_eq!(
            open_way(None, "3f2a9c1e-7b64-4d0a-9e51-0c8d2b7a6f10"),
            OpenWay::NoLink
        );
        assert_eq!(open_way(None, ""), OpenWay::NoLink);
    }

    #[test]
    fn the_notice_for_a_chat_with_no_link_names_fleet_and_says_what_to_do() {
        assert_eq!(
            no_link_notice("Fix login"),
            "WinCraft Chats cannot open \"Fix login\" in the Claude app: it has no chat there. Open it where it runs."
        );
    }

    #[test]
    fn opening_by_link_ends_the_opening_line() {
        open_in_app("local_ends-line", "Ends its line");
        assert!(!OPENING
            .lock()
            .unwrap()
            .is_opening("Ends its line", Instant::now()));
    }

    #[test]
    fn a_waiting_notice_is_handed_over_once() {
        PENDING.lock().unwrap().push("one".to_string());
        let first = PENDING.lock().map(|mut p| std::mem::take(&mut *p)).unwrap();
        // Tests of the window add theirs at the same time.
        assert!(first.contains(&"one".to_string()));
        assert!(!PENDING.lock().unwrap().contains(&"one".to_string()));
    }

    #[test]
    fn the_answer_of_the_rename_box_starts_the_rename_in_the_app_by_its_title() {
        let mut started = Vec::new();
        let waiting = Some(renaming("local_a1", "App title", Some(7)));
        rename_answered_with(waiting, 7, "  New name ", |plan| {
            started.push((
                plan.id.clone(),
                plan.title.clone(),
                plan.name.clone(),
                plan.window,
            ));
        });
        assert_eq!(
            started,
            [(
                "local_a1".to_string(),
                "App title".to_string(),
                "New name".to_string(),
                Some(7)
            )]
        );
    }

    #[test]
    fn an_empty_or_unchanged_answer_or_a_stray_one_starts_nothing() {
        let waiting = || Some(renaming("local_s", "Same", None));
        let mut started = 0;
        rename_answered_with(waiting(), 0, "   ", |_| started += 1);
        rename_answered_with(waiting(), 0, "Same", |_| started += 1);
        rename_answered_with(None, 0, "Anything", |_| started += 1);
        assert_eq!(started, 0);
    }

    #[test]
    fn the_plan_clears_the_windowname_only_when_there_is_one() {
        let waiting = || Some(renaming("local_t", "T", Some(9)));
        let with = plan_rename(waiting(), 9, "New", true).unwrap();
        assert_eq!(with.clear, Some(9));
        let without = plan_rename(waiting(), 9, "New", false).unwrap();
        assert_eq!(without.clear, None);
        let no_window = plan_rename(waiting(), 0, "New", true).unwrap();
        assert_eq!(no_window.clear, None);
        assert_eq!(with.title, "T");
    }

    #[test]
    fn a_repeat_open_of_the_same_chat_is_ignored_while_it_runs_and_for_two_seconds() {
        let start = Instant::now();
        let mut opening = Opening::default();
        assert!(opening.begin("A", start));
        assert!(
            !opening.begin("A", start + Duration::from_millis(300)),
            "running"
        );
        assert!(opening.begin("B", start), "another chat is not blocked");
        opening.end("A", start + Duration::from_secs(1));
        assert!(
            !opening.begin("A", start + Duration::from_millis(2500)),
            "just ended"
        );
        assert!(
            opening.begin("A", start + Duration::from_millis(3500)),
            "after the window"
        );
    }

    #[test]
    fn an_open_that_never_ended_is_forgotten() {
        let start = Instant::now();
        let mut opening = Opening::default();
        assert!(opening.begin("A", start));
        assert!(opening.is_opening("A", start + Duration::from_secs(1)));
        assert!(!opening.is_opening("A", start + STALE + Duration::from_secs(1)));
        assert!(opening.begin("A", start + STALE + Duration::from_secs(1)));
    }

    #[test]
    fn the_row_of_a_chat_being_opened_reads_opening_until_the_open_ends() {
        let mut chat = plain("Row being opened");
        chat.text = Some("Last: done".into());
        OPENING
            .lock()
            .unwrap()
            .begin("Row being opened", Instant::now());
        let mut chats = vec![chat];
        show_opening(&mut chats);
        assert_eq!(chats[0].text.as_deref(), Some(OPENING_LINE));
        OPENING
            .lock()
            .unwrap()
            .end("Row being opened", Instant::now());
        let mut again = vec![plain("Row being opened")];
        show_opening(&mut again);
        assert_ne!(again[0].text.as_deref(), Some(OPENING_LINE));
        // A chat with a window of its own is not "opened in the app".
        OPENING.lock().unwrap().begin("Windowed", Instant::now());
        let mut windowed = plain("Windowed");
        windowed.window = Some(5.into());
        let mut chats = vec![windowed];
        show_opening(&mut chats);
        assert_ne!(chats[0].text.as_deref(), Some(OPENING_LINE));
    }
}
