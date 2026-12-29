use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP, WM_PAINT};

use crate::core::config::{SearchConfig, ThemeChoice, ThemeName};
use crate::core::tips::TipsConfig;
use crate::core::traits::{FieldKind, Risk};

/// Posted to the host window when the UI thread has queued a request. The host
/// drains the channel inside its normal borrow, exactly like a tray click.
pub const WM_APP_UI: u32 = WM_APP + 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    General,
    /// The theme tiles and the light or dark mode.
    Themes,
    Plugins,
    /// Every command's shortcut.
    Shortcuts,
    /// The windows LayoutKeeper has saved.
    Layout,
    /// The palette's bookmarks.
    Bookmarks,
    Store,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Hotkey,
    Tray,
    Palette,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostCommand {
    OpenSettings,
    OpenStore,
    OpenAbout,
    OpenLayout,
    OpenLog,
    OpenConfig,
    /// Updates the installed Fleet and then WinCraft (`core::update_all`).
    UpdateAll,
    /// Check now, and install a newer release at once.
    UpdateWinCraft,
    /// Asks the installed Fleet to do the same (`core::other_update`).
    UpdateFleet,
    /// Opens the Fleet app, or installs it (`core::other_install`).
    OpenFleet,
    /// Turns the detailed log on or off.
    DetailedLog,
    /// Asks for a few words and writes them into the detailed log.
    DetailedLogMark,
    /// Copies the logs and the settings into one folder and opens it.
    DetailedLogReport,
    /// Deletes the detailed log's files.
    DetailedLogDelete,
    /// Forgets where the palette was dragged to: it opens centred again.
    PaletteCentre,
    /// Clears the orange "wants attention" mark of every window.
    MarkAllSeen,
    TogglePlugin(usize),
    Exit,
}

impl HostCommand {
    /// The stable name after "wincraft." in the public name. It is also the
    /// id of the command's shortcut in config.json, so it never changes.
    pub fn name(self) -> &'static str {
        match self {
            HostCommand::OpenSettings => "open-settings",
            HostCommand::OpenStore => "plugin-store",
            HostCommand::OpenLayout => "saved-layout",
            HostCommand::OpenAbout => "about",
            HostCommand::OpenConfig => "config-file",
            HostCommand::OpenLog => "log-file",
            HostCommand::UpdateAll => "update-all",
            HostCommand::UpdateWinCraft => "update",
            HostCommand::UpdateFleet => "update-fleet",
            HostCommand::OpenFleet => "open-fleet-app",
            HostCommand::DetailedLog => "detailed-log",
            HostCommand::DetailedLogMark => "detailed-log-mark",
            HostCommand::DetailedLogReport => "detailed-log-report",
            HostCommand::DetailedLogDelete => "detailed-log-delete",
            HostCommand::PaletteCentre => "palette-centre",
            HostCommand::MarkAllSeen => "mark-all-seen",
            HostCommand::Exit => "quit",
            HostCommand::TogglePlugin(_) => "turn-on-off",
        }
    }

    pub fn risk(self) -> Risk {
        match self {
            // `OpenFleet` can install a program: only the user starts that.
            HostCommand::Exit | HostCommand::DetailedLogDelete | HostCommand::OpenFleet => {
                Risk::High
            }
            HostCommand::UpdateAll
            | HostCommand::UpdateWinCraft
            | HostCommand::UpdateFleet
            | HostCommand::TogglePlugin(_) => Risk::Medium,
            _ => Risk::Low,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandId {
    Host(HostCommand),
    Plugin {
        index: usize,
        kind: ActionKind,
        action: u32,
    },
}

/// What a plugin tells the palette's inspector about one of its commands
/// while its row is selected: the state the command would change, read at
/// that moment and never in the background.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandDetails {
    /// One line on what Enter does now, such as "Now: Dark. Enter
    /// switches to Light".
    pub status: String,
    /// Name and value pairs under it, such as ("Wi-Fi", "192.168.1.20").
    pub lines: Vec<(String, String)>,
}

/// How a toggle command looks in the palette, fixed for the command: the
/// Lucide names of its icon when on and when off (see `Icon::named`), and
/// the colour of its tile when on. Off, the tile is the theme's outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleLook {
    pub icon_on: &'static str,
    pub icon_off: &'static str,
    pub tile: [u8; 3],
}

/// A toggle command's state now, read when the palette opens and again
/// right after the command runs from it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToggleState {
    /// None when there is nothing to switch or the state cannot be read:
    /// the tile shows off and the switch is left out.
    pub on: Option<bool>,
    /// The state in words, under the title: "Hidden files are shown".
    pub line: String,
}

impl ToggleState {
    pub fn on(line: impl Into<String>) -> Self {
        Self {
            on: Some(true),
            line: line.into(),
        }
    }

    pub fn off(line: impl Into<String>) -> Self {
        Self {
            on: Some(false),
            line: line.into(),
        }
    }

    /// Nothing to switch, such as no window for a per-window toggle; the
    /// line says why.
    pub fn without_switch(line: impl Into<String>) -> Self {
        Self {
            on: None,
            line: line.into(),
        }
    }

    pub fn unknown() -> Self {
        Self::without_switch("State unknown")
    }
}

/// The rows a command answers with instead of running at once, such as
/// the programs that listen on a port. The palette shows them in place of
/// its results; typing filters them, Enter picks one, Esc goes back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubList {
    /// The chip before the box, such as "Kill process on port".
    pub title: String,
    pub rows: Vec<ListRow>,
    /// The one line shown when there are no rows, such as "No program
    /// listens on a port".
    pub empty: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListRow {
    /// The plugin's own name for the row; it comes back when it is picked.
    pub id: String,
    pub title: String,
    pub detail: String,
    /// Not empty: Enter twice within 5 s, and this before the second.
    pub confirm: String,
    /// The row is what is set now, such as the sound device in use.
    pub current: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostSetting {
    StartWithWindows(bool),
    Theme(ThemeName),
    Mode(ThemeChoice),
    /// The palette search settings, sent whole after one of them changed.
    Search(SearchConfig),
    CheckUpdatesDaily(bool),
    /// About's "Download updates ahead".
    DownloadUpdatesAhead(bool),
    /// The tips' switch and what each tip has done, sent whole.
    Tips(TipsConfig),
    /// The detailed log's switch.
    DetailedLog(bool),
    /// General's "Let agents change WinCraft". Only the person can set it:
    /// the agent door refuses `wincraft.agent_door`.
    AgentDoor(bool),
    /// General's "Open on the main monitor".
    OpenOnMainMonitor(bool),
    /// "Show the chat list in WinCraft", on the list's own page.
    ChatList(bool),
}

/// One window in the Arrange strip.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeWindow {
    /// The window handle as a number: the strip draws its live picture from
    /// it and sends it back to say which window to act on.
    pub hwnd: isize,
    pub label: String,
    /// The id of the virtual desktop the window is on, as the registry spells
    /// it; empty when unknown or shown on every desktop.
    pub desktop: String,
    /// Which monitor the window is on ("Left", "Right"), the one it returns
    /// to when minimized; None on the primary monitor or with just one.
    pub monitor: Option<String>,
    /// The monitor the window is on now (for a minimized window, the one it
    /// returns to), as a place in the snapshot's `monitors`.
    pub on_monitor: Option<usize>,
    /// The monitor of the window in the last saved layout, as a place in
    /// `monitors`; None when the window has not been saved yet.
    pub saved_monitor: Option<usize>,
    /// The label is a name the user gave the window with WindowNamer.
    pub renamed: bool,
    /// Another window of the app has the same label, so a restore cannot
    /// tell them apart.
    pub same_title: bool,
    /// The window shows on every virtual desktop (Windows' "Show this window
    /// on all desktops", or the same for its whole app); its `desktop` is
    /// then empty.
    pub pinned: bool,
    /// The window flashed for attention and was not activated since, so its
    /// taskbar button is orange. The host fills it in; plugins leave it
    /// false.
    pub attention: bool,
    /// Custom WindowDeck: what the Claude chat in this window is doing and
    /// how old it is. The host fills it in for every window of the Claude
    /// desktop app while the "Claude card style" is not Off; None for every
    /// other window. Plugins leave it None.
    pub claude: Option<crate::core::claude_sessions::Card>,
}

/// A monitor for the strip's columns: every connected one in the order
/// Windows lists them, then the disconnected ones that still have saved
/// windows.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeMonitor {
    /// The GDI device name, such as "\\.\DISPLAY1": a move names the
    /// target monitor by it.
    pub device: String,
    /// The column's name: its place ("Left", "Centre", "Right").
    pub label: String,
    /// The name the monitor gives itself, such as "DELL U2720Q"; can be empty.
    pub name: String,
    /// The whole screen in physical pixels; all zero when disconnected.
    pub rect: [i32; 4],
    /// The screen without the taskbar, the same way.
    pub work: [i32; 4],
    pub primary: bool,
    pub connected: bool,
}

/// How the strip groups a desktop's windows: one column per monitor, or one
/// wrapping row as before 0.13. Auto is By monitor with two or more
/// monitors connected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArrangeView {
    #[default]
    Auto,
    ByMonitor,
    Flat,
}

impl ArrangeView {
    pub fn from_setting(value: &str) -> Self {
        match value {
            "monitor" => Self::ByMonitor,
            "flat" => Self::Flat,
            _ => Self::Auto,
        }
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::ByMonitor => "monitor",
            Self::Flat => "flat",
        }
    }

    /// The view to draw with `connected` monitors: never Auto.
    pub fn resolve(self, connected: usize) -> Self {
        match self {
            Self::Auto if connected >= 2 => Self::ByMonitor,
            Self::Auto => Self::Flat,
            view => view,
        }
    }
}

/// One taskbar group, windows in thumbnail order. Windows groups buttons by
/// AppUserModelID, so one program can have several (Chrome and each of its
/// installed web apps).
#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeGroup {
    pub key: String,
    pub label: String,
    pub windows: Vec<ArrangeWindow>,
}

impl ArrangeGroup {
    /// The group a scene asks for: by its place in the list ("0" is the
    /// first) or by its key, in any case.
    pub fn pick(groups: &[ArrangeGroup], wanted: &str) -> Option<usize> {
        let wanted = wanted.trim();
        if let Ok(index) = wanted.parse::<usize>() {
            return (index < groups.len()).then_some(index);
        }
        groups
            .iter()
            .position(|group| group.key.eq_ignore_ascii_case(wanted))
    }
}

/// A virtual desktop, in Task View order.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeDesktop {
    pub id: String,
    pub name: String,
    pub current: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeSnapshot {
    pub plugin: String,
    pub groups: Vec<ArrangeGroup>,
    pub desktops: Vec<ArrangeDesktop>,
    /// The group to show when the strip opens.
    pub focus: usize,
    /// The exe names being watched, for the strip's empty state.
    pub watched: Vec<String>,
    /// Whether resting the mouse on a card shows that window on its monitor.
    pub preview: bool,
    /// WindowNamer is on, so the card menu offers Rename.
    pub can_rename: bool,
    pub monitors: Vec<ArrangeMonitor>,
    /// The view the user picked last, kept in `look_plugin`'s settings.
    pub view: ArrangeView,
    /// The plugin that decides when the strip opens and keeps its look
    /// (WindowDeck); a new view is saved in its settings.
    pub look_plugin: String,
    /// The key hints under the view are on, as kept in `look_plugin`'s
    /// `show_hints` setting.
    pub hints: bool,
    /// A strip limited to a monitor that is not the main one shows the
    /// toolbar, as kept in `look_plugin`'s `toolbar_on_other_monitors`.
    pub toolbar_on_other_monitors: bool,
    /// WindowDeck's groups of related windows, as kept in `look_plugin`;
    /// None while its "Group related windows" is off.
    pub deck_groups: Option<Vec<crate::core::deck_groups::DeckGroup>>,
    /// The windows come from a plugin that saves their order (LayoutKeeper),
    /// so a new order for other desktops reaches their taskbar at the next
    /// restore. Without one the strip does not say so.
    pub keeps_order: bool,
    /// The taskbar button the mouse rests on, when a hover opened the strip
    /// (left, top, right, bottom in physical pixels). The strip then sits
    /// above it and leaves the keyboard with the window in front.
    pub anchor: Option<[i32; 4]>,
    /// Custom WindowDeck's "Animate the Claude cards": the working ring
    /// turns. It ignores the Windows animation setting on purpose.
    pub claude_animate: bool,
    /// WindowDeck's "Open a group as" is "A fan".
    pub group_fan: bool,
    /// Windows flashed in a burst and got no mark, so their taskbar buttons
    /// may be orange: the strip offers Ctrl+M for them too.
    pub quiet_windows: bool,
}

static ARRANGE_WINDOW: AtomicIsize = AtomicIsize::new(0);

/// The UI thread says which window is the Arrange strip, or 0 once it is
/// gone.
pub fn set_arrange_window(hwnd: isize) {
    ARRANGE_WINDOW.store(hwnd, Ordering::Relaxed);
}

/// The Arrange strip's window while it is on screen.
pub fn arrange_window() -> Option<isize> {
    Some(ARRANGE_WINDOW.load(Ordering::Relaxed)).filter(|hwnd| *hwnd != 0)
}

static ARRANGE_KEEPS_ESCAPE: AtomicBool = AtomicBool::new(false);
static ESCAPE_TAKEN_AT: AtomicU64 = AtomicU64::new(0);
/// How long after WindowDeck kept an Esc for itself the hover strip's
/// watcher still treats that press as WindowDeck's.
const ESCAPE_TAKEN_MS: u64 = 600;

/// WindowDeck would keep an Esc now for something open in it (an open
/// group, the Claude board, a title edit), instead of closing.
pub fn set_arrange_keeps_escape(keeps: bool) {
    ARRANGE_KEEPS_ESCAPE.store(keeps, Ordering::Relaxed);
}

/// WindowDeck just kept an Esc for itself.
pub fn note_escape_taken() {
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    ESCAPE_TAKEN_AT.store(now, Ordering::Relaxed);
}

/// Whether an Esc pressed at `now` (`GetTickCount64`) belongs to WindowDeck
/// and must not close the hover strip. The watcher may look at the key
/// before or after WindowDeck's frame acted on it, so both count.
pub fn arrange_keeps_escape(now: u64) -> bool {
    let taken = ESCAPE_TAKEN_AT.load(Ordering::Relaxed);
    ARRANGE_KEEPS_ESCAPE.load(Ordering::Relaxed)
        || (taken != 0 && now.saturating_sub(taken) < ESCAPE_TAKEN_MS)
}

/// When a Windows key last went down and last came up, in
/// `GetTickCount64` milliseconds (0: not seen), as WindowDeck's keyboard
/// hook saw it. The hook sees the key before any window can react to it,
/// so the strip knows Win is in use even when it loses the focus before
/// it could look at the key itself.
static WIN_DOWN_AT: AtomicU64 = AtomicU64::new(0);
static WIN_UP_AT: AtomicU64 = AtomicU64::new(0);
/// The Windows key's last press took a digit for WindowDeck.
static WIN_TOOK_DIGIT: AtomicBool = AtomicBool::new(false);

/// A keyboard hook saw a Windows key go down or come up; `took_digit` is
/// whether that press took a digit for WindowDeck.
pub fn note_win_key(down: bool, took_digit: bool) {
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if down {
        WIN_DOWN_AT.store(now, Ordering::Relaxed);
    } else {
        WIN_UP_AT.store(now, Ordering::Relaxed);
    }
    WIN_TOOK_DIGIT.store(took_digit, Ordering::Relaxed);
}

/// Whether the Windows key's last press took a digit for WindowDeck.
pub fn win_took_digit() -> bool {
    WIN_TOOK_DIGIT.load(Ordering::Relaxed)
}

/// When a Windows key last went down and last came up, if ever seen.
pub fn win_key_times() -> (Option<u64>, Option<u64>) {
    let seen = |at: u64| (at != 0).then_some(at);
    (
        seen(WIN_DOWN_AT.load(Ordering::Relaxed)),
        seen(WIN_UP_AT.load(Ordering::Relaxed)),
    )
}

/// What the strip asks the plugin to do.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrangeAction {
    Activate(isize),
    /// A taskbar group's windows in their new order.
    Reorder {
        group: String,
        order: Vec<isize>,
    },
    MoveToDesktop {
        hwnd: isize,
        desktop: String,
    },
    /// Show the window on every virtual desktop (`on`), or only on the one
    /// it is on now, like Windows' "Show this window on all desktops".
    ShowOnAllDesktops {
        hwnd: isize,
        on: bool,
    },
    /// Move the window to the monitor with this device name now, keeping
    /// its size and place relative to the screen.
    MoveToMonitor {
        hwnd: isize,
        monitor: String,
    },
    Close(isize),
    /// Give the window a name, or take its name away with None. Names
    /// belong to WindowNamer, whichever plugin draws the strip.
    Rename {
        hwnd: isize,
        name: Option<String>,
    },
    /// Ask for a name for the window, in the palette.
    AskName(isize),
    /// Start a new window of the app of `hwnd`, whose taskbar group is
    /// `group`, and bring it to the front. The strip's own plugin does it,
    /// whichever plugin gives the windows.
    NewWindow {
        group: String,
        hwnd: isize,
    },
    /// WindowDeck's groups of related windows, all of them, after the user
    /// changed one. The strip sends it to its look plugin, which saves them.
    SetGroups(Vec<crate::core::deck_groups::DeckGroup>),
}

impl ArrangeAction {
    /// The host sends these to WindowNamer instead of the strip's plugin.
    pub fn is_about_names(&self) -> bool {
        matches!(
            self,
            ArrangeAction::Rename { .. } | ArrangeAction::AskName(_)
        )
    }
}

/// A saved window, named by its place in the plugin's list. `title` is the
/// saved title, checked before an edit so a stale list cannot change the
/// wrong window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutRef {
    pub exe: String,
    pub index: usize,
    pub title: String,
}

/// One saved window on the Layout page.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutEntry {
    pub entry: LayoutRef,
    /// What the window is called: its WindowNamer name when open and named.
    pub title: String,
    /// The saved desktop's id, as the registry spells it; empty when the
    /// window was not on a desktop of its own.
    pub desktop: String,
    /// The saved desktop no longer exists.
    pub desktop_removed: bool,
    pub monitor: Option<String>,
    /// The window handle when the window is open now.
    pub hwnd: Option<isize>,
    /// The day the window was last seen open, when it is closed.
    pub closed_since: Option<String>,
    /// Another saved window of the app has the same title.
    pub same_title: bool,
}

/// The saved windows of one taskbar group.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutApp {
    pub key: String,
    pub label: String,
    pub windows: Vec<LayoutEntry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutSnapshot {
    pub plugin: String,
    /// "14:05", when this session saved at all.
    pub last_saved: Option<String>,
    pub desktops: Vec<ArrangeDesktop>,
    pub apps: Vec<LayoutApp>,
    /// WindowNamer is on, so an open window can be given a name.
    pub can_rename: bool,
}

/// What the Layout page asks the plugin to do.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction {
    /// Save another desktop for the window and, when it is open (`hwnd`),
    /// move it there now.
    SetDesktop {
        entry: LayoutRef,
        desktop: String,
        hwnd: Option<isize>,
    },
    /// Drop a closed window from the saved layout.
    Forget(LayoutRef),
    RestoreNow,
    SaveNow,
}

/// A search provider's question names its prompt `search:<provider id>`; the
/// palette answers it itself, with no round trip through the host.
pub const SEARCH_PROMPT: &str = "search:";

/// A question the palette asks for a plugin: one line of text, handed back
/// to the plugin's `on_prompt_answer` when the user presses Enter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prompt {
    /// The plugin that gets the answer. A search provider's question names
    /// it as `search:<provider id>` and is answered in the palette itself.
    pub plugin: String,
    /// The plugin's own number for the question.
    pub id: u32,
    /// What the answer is about, such as a window handle.
    pub target: isize,
    /// The chip before the box, such as "Rename"; also the Enter key's label.
    pub chip: String,
    pub placeholder: String,
    /// Put in the box and selected, so typing replaces it.
    pub text: String,
    /// The row under the box says what Enter does with the text typed, such
    /// as "Rename to" …
    pub action: String,
    /// … and with the box empty, or None when Enter then does nothing.
    pub empty_action: Option<String>,
    /// The row's second line.
    pub subtitle: String,
    /// What a search provider needs back with the answer; unused by plugins.
    pub payload: String,
}

impl Prompt {
    /// A search provider's question as a prompt.
    pub fn from_ask(ask: crate::search::Ask) -> Self {
        Self {
            plugin: format!("{SEARCH_PROMPT}{}", ask.provider),
            chip: ask.chip,
            placeholder: ask.placeholder,
            text: ask.text,
            action: ask.action,
            subtitle: ask.subtitle,
            payload: ask.payload,
            ..Default::default()
        }
    }
}

/// Screen rectangle in physical pixels, as Win32 reports it.
#[derive(Clone, Copy, Debug, Default)]
pub struct MonitorRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// One key for the strip from a keyboard hook, as egui names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrangeKey {
    pub key: egui::Key,
    pub modifiers: egui::Modifiers,
    /// The key was held down and Windows repeated it.
    pub repeat: bool,
}

pub enum UiCommand {
    ShowPalette(MonitorRect),
    /// The palette as a one-line box that answers a plugin's question.
    ShowPrompt(Prompt, MonitorRect),
    ShowSettings(Page),
    /// A plugin's own page in the settings window: a test scene, or a
    /// plugin window's request.
    ShowPluginPage(String),
    /// Test instances only: the hotkey dialog on a command, without the
    /// keyboard hook, with these keys shown as pressed.
    ShowHotkeyDialog {
        id: String,
        keys: Option<String>,
    },
    /// The palette forgets every pick it recorded.
    ClearPaletteUsage,
    /// Settings → Hotkeys with the hotkey dialog on the command whose first
    /// key press is this one, as ShortcutManager's Change asks.
    ChangeHotkeyOf(crate::core::traits::Hotkey),
    /// The palette forgets where it was dragged to and moves back to the centre.
    CentrePalette,
    /// The answer to `HostRequest::CommandDetails`; None when the plugin
    /// has nothing to say or is off.
    CommandDetails {
        id: CommandId,
        details: Option<CommandDetails>,
    },
    /// The state of every toggle command of an enabled plugin, read as the
    /// palette opens and after a toggle ran from it.
    ToggleStates(Vec<(CommandId, ToggleState)>),
    /// The answer to `HostRequest::OpenList`; None when the plugin is off.
    CommandList {
        id: CommandId,
        list: Option<SubList>,
    },
    /// Test instances only: text put in the palette's box as if typed,
    /// prefix and all. Nothing runs.
    TypeInPalette(String),
    /// Test instances only: the strip shows the peek for one card, as if the
    /// mouse rested on it.
    PeekCard(PeekCard),
    ShowArrange(ArrangeSnapshot),
    /// A fresh list for the Arrange window, if it is still open.
    ArrangeUpdate(ArrangeSnapshot),
    /// The strip just opened for a taskbar button: pick the window with
    /// this number (from 1) and take the keyboard.
    ArrangeSelect(usize),
    /// A short line the open strip shows for a moment.
    ArrangeNote(String),
    /// The answer to Ctrl+M in the strip: the windows whose marks were
    /// cleared (kept for Ctrl+Z) and how many windows were told to stop
    /// flashing, or `undone` after Ctrl+Z.
    ArrangeMarked {
        windows: Vec<isize>,
        stopped: usize,
        undone: bool,
    },
    /// The strip just opened for the window in front: pick its card.
    ArrangeSelectWindow(isize),
    /// Win and the same number again: pick the next card on this desktop.
    ArrangeSelectNext,
    /// A key the hover strip's keyboard hook kept from the app in front,
    /// while the mouse is in the strip: the strip handles it as if typed.
    ArrangeKey(ArrangeKey),
    /// Whether keys go to the hover strip now, because the mouse is in it.
    ArrangeKeysRouted(bool),
    HideArrange,
    /// No running plugin shows the strip any more: its window, kept hidden
    /// between openings, is freed.
    FreeArrange,
    /// The Layout page's data; None when no plugin keeps a layout.
    LayoutUpdate(Option<LayoutSnapshot>),
    /// Opens or closes one of a plugin's own windows.
    PluginWindow {
        plugin: String,
        window: String,
        open: bool,
    },
    /// Closes every window of a plugin that was switched off.
    ClosePluginWindows(String),
    HideAll,
    Snapshot(Box<UiSnapshot>),
    ThemeChanged,
    Quit,
}

/// Which card a test scene peeks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeekCard {
    /// The card at this place, counting from 0 across the rows.
    Index(usize),
    /// The first card with a monitor chip, else the first card.
    Chip,
}

/// Which settings page a test scene opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsTarget {
    Page(Page),
    Plugin(String),
    /// The Hotkeys page with the hotkey dialog open on a command, and the
    /// keys shown as pressed.
    HotkeyDialog {
        id: String,
        keys: Option<String>,
    },
}

pub enum HostRequest {
    UiReady {
        palette_hwnd: isize,
    },
    /// Ctrl+Del on the palette's "Update ready" row: no pinned row for this
    /// release tag, until a newer one comes out.
    HideUpdate {
        /// The row's update command, which says whose update it is.
        command: HostCommand,
        tag: String,
    },
    RunCommand(CommandId),
    /// The palette selected a plugin command's row: what its inspector
    /// should show. Asked once per selection.
    CommandDetails(CommandId),
    /// Enter on a command that answers with a sub-list: its rows.
    OpenList(CommandId),
    /// A row of that sub-list was picked.
    ListPick {
        id: CommandId,
        row: String,
    },
    /// A palette row's action that needs the host thread.
    RunAction(crate::search::Action),
    /// The text typed in answer to a `Prompt`.
    PromptAnswer {
        plugin: String,
        id: u32,
        target: isize,
        text: String,
    },
    Arrange {
        plugin: String,
        action: ArrangeAction,
    },
    /// The Layout page wants fresh data.
    LayoutRefresh,
    /// WindowDeck shows Claude cards: send it fresh data, so their status
    /// and age stay current while it is open.
    ClaudeRefresh,
    /// The user turned to a window with an update button (Fleet's): look for
    /// a newer version when the last check is old.
    UpdateWindowSeen,
    /// Fleet's window is open: read the chats again and write which
    /// have a window and which wait (`core::claude_windows`).
    FleetRefresh,
    /// A plugin's window asks for the plugin's own page in the settings
    /// window (Fleet's "All settings…").
    ShowPluginPage(String),
    Layout {
        plugin: String,
        action: LayoutAction,
    },
    /// The strip's own window, which only the host thread may bring forward
    /// right after the hotkey that opened it.
    FocusWindow(isize),
    /// Ctrl+M in the strip: clear every window's attention mark. Carries
    /// the windows of the app the strip shows.
    MarkAllSeen(Vec<isize>),
    /// Ctrl+Z after that: put the marks back on these windows.
    RestoreMarks(Vec<isize>),
    /// A digit typed in the strip: the strip for that taskbar button.
    ArrangeDigit(u8),
    /// Settings' "Clear usage history": the palette forgets every pick.
    ClearPaletteUsage,
    /// A plugin window's "Change" on one of WinCraft's own hotkeys: open the
    /// hotkey dialog on the command that holds it.
    ChangeHotkeyOf(crate::core::traits::Hotkey),
    /// The palette was dragged: remember its spot on this monitor (a device
    /// name), or forget it with `None`.
    SetPaletteSpot {
        monitor: String,
        spot: Option<crate::core::config::PaletteSpot>,
    },
    SetPluginEnabled {
        id: String,
        enabled: bool,
    },
    SetHotkey {
        plugin: String,
        action: String,
        binding: String,
    },
    SetSetting {
        plugin: String,
        key: String,
        value: Value,
    },
    /// A `Button` field on a plugin's settings page was clicked.
    PressButton {
        plugin: String,
        key: String,
    },
    ResetPlugin(String),
    /// From the Hotkeys page, all at once: Replace changes two.
    SetShortcuts(Vec<ShortcutChange>),
    SetHostSetting(HostSetting),
    /// About's "Check for updates".
    CheckForUpdates,
    /// About's "Update now" for the newer release the host knows of.
    UpdateNow,
    /// The same from the window of the app's only plugin.
    UpdateFromWindow,
    /// The button of an old copy's red strip (`core::old_copy`).
    RenewOldCopy,
    /// About's "Cancel" while the new version downloads.
    CancelUpdate,
    OpenPath(PathBuf),
    Exit,
}

/// A new shortcut for one command: `Some("")` removes it, None puts the
/// default back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutChange {
    pub id: String,
    pub binding: Option<String>,
}

/// One row of the Hotkeys page: a command the palette lists.
#[derive(Clone, Debug, PartialEq)]
pub struct ShortcutInfo {
    /// Stable across restarts: "wincraft.open-settings",
    /// "screen_dimmer.toggle_monitor_1".
    pub id: String,
    /// None for the palette's own hotkey, which is not a palette command.
    pub command: Option<CommandId>,
    /// "WinCraft" or the plugin's name.
    pub group: String,
    pub plugin: Option<String>,
    /// The plugin's category, for its icon; empty for WinCraft.
    pub category: String,
    /// The plugin's own icon name, before its category's; None for WinCraft.
    pub icon: Option<String>,
    pub label: String,
    pub description: String,
    /// "Win+Alt+K, S"; empty for none.
    pub binding: String,
    pub default_binding: String,
    /// False when another app holds the first key press.
    pub registered: bool,
    /// The palette's own hotkey takes one key press only.
    pub one_press: bool,
}

#[derive(Clone, Debug)]
pub struct HotkeyInfo {
    pub action: String,
    pub label: String,
    pub binding: String,
    pub default_binding: String,
    pub registered: bool,
}

#[derive(Clone, Debug)]
pub struct FieldInfo {
    pub key: String,
    pub label: String,
    pub help: String,
    pub kind: FieldKind,
    pub value: Value,
    /// The heading this field sits under, from the plugin's
    /// `settings_group`; None for the plain "Settings" heading.
    pub group: Option<String>,
    /// Pictures of a choice's options, from the plugin's
    /// `choice_sketches`; empty for none.
    pub sketches: &'static [crate::core::traits::Sketch],
    /// Drawn greyed out, from the plugin's `field_greyed`.
    pub greyed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub readme: String,
    /// What the plugin was called before; empty when it never had another name.
    pub former_name: String,
    /// The word that groups the plugin, from its metadata.
    pub category: String,
    /// The plugin's own icon name, from its metadata.
    pub icon: Option<String>,
    /// It runs.
    pub enabled: bool,
    /// Switched on, but the app that is only this plugin runs it now.
    pub stepped_back: bool,
    /// Switched on, but the chat list is off in this app: what is here is
    /// the link to the other app, whether that runs or not.
    pub list_off: bool,
    pub config_path: PathBuf,
    pub hotkeys: Vec<HotkeyInfo>,
    pub fields: Vec<FieldInfo>,
    pub status: Option<String>,
    /// A button on the plugin's page: its label and what it runs.
    pub page_action: Option<(String, CommandId)>,
}

impl PluginInfo {
    /// What the plugin's switch shows.
    pub fn switched_on(&self) -> bool {
        self.enabled || self.stepped_back || self.list_off
    }
}

impl PaletteEntry {
    /// Found by the plugin's old name too, alone or with words of the label.
    pub fn also_called(&mut self, former: &str) {
        if !former.is_empty() {
            self.words = format!("{} {former} {}", self.words, self.label);
        }
    }
}

#[derive(Clone, Debug)]
pub struct PaletteEntry {
    pub id: CommandId,
    pub group: String,
    pub label: String,
    pub hint: String,
    /// More words the palette finds it by, split by spaces.
    pub words: String,
    /// Not empty: Enter must be pressed twice within 5 s, and this says
    /// what the second Enter will do.
    pub confirm: String,
    /// Enter opens a sub-list of rows to pick from.
    pub list: bool,
    /// The plugin is off: the entry is shown dimmed and opens the plugin's page.
    pub disabled: bool,
    pub plugin: Option<String>,
    /// A second line under the label, such as a monitor's state.
    pub subtitle: Option<String>,
    /// The command's id on the Hotkeys page, and its keys there.
    pub shortcut_id: String,
    pub shortcut: String,
    /// Found by typing only: left out of the list under an empty box, as
    /// Settings, the store and the update now live in Settings.
    pub quiet: bool,
    /// A pill after the label, such as "0.20.20 available".
    pub badge: Option<String>,
    /// A toggle: the row shows its state, and Enter flips it with the
    /// palette left open.
    pub toggle: Option<ToggleLook>,
}

/// Everything the windows draw. Rebuilt whole after every change: a plugin's
/// worth of it is well under a kilobyte, so diffing would cost more code than
/// it saves.
#[derive(Clone, Debug, Default)]
pub struct UiSnapshot {
    pub version: String,
    pub start_with_windows: bool,
    pub agent_door: bool,
    pub open_on_main_monitor: bool,
    /// Set when this copy is not the installed one and so cannot change the
    /// logon task; shown in place of the setting's help text.
    pub autostart_note: Option<String>,
    pub theme: ThemeName,
    pub mode: ThemeChoice,
    pub palette_hotkey: String,
    pub palette_hotkey_registered: bool,
    pub config_path: PathBuf,
    pub log_path: PathBuf,
    pub plugins: Vec<PluginInfo>,
    pub commands: Vec<PaletteEntry>,
    pub shortcuts: Vec<ShortcutInfo>,
    pub search: SearchConfig,
    pub tips: TipsConfig,
    pub palette_spots: std::collections::BTreeMap<String, crate::core::config::PaletteSpot>,
    pub update: UpdateView,
    /// The other app, when it is installed; None in Fleet.
    pub other_update: Option<crate::core::other_update::OtherUpdate>,
    /// The user hid its newer version from the palette with Ctrl+Del.
    pub other_update_hidden: bool,
}

/// What the About page and the tray menu know about updates.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateView {
    pub check_daily: bool,
    /// About's "Download updates ahead".
    pub download_ahead: bool,
    /// The available release is downloaded and checked already.
    pub downloaded: bool,
    /// The user hid the available release from the palette with Ctrl+Del.
    pub hidden: bool,
    pub status: UpdateStatus,
    /// Unix seconds of the last answered check; 0 when there was none.
    pub last_check: u64,
    /// A release newer than the running version.
    pub available: Option<NewRelease>,
    /// Why Update now cannot run in this copy; None when it can.
    pub blocked: Option<String>,
    /// "Update to 0.17.0 failed, kept 0.16.0", after a rollback.
    pub failed: Option<String>,
    /// The release notes of the installed version, Markdown, when they are
    /// known: About shows them under "What's new".
    pub installed_notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewRelease {
    pub tag: String,
    /// Markdown.
    pub notes: String,
    pub page: String,
}

/// The line beside About's "Check for updates".
#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    NoRelease,
    Offline,
    /// A check failed for another reason than the network, said in full:
    /// GitHub's request limit, or a short reason.
    CheckFailed(String),
    /// Percent, when the server said how much there is.
    Downloading(Option<u8>),
    /// Swapping the files and restarting.
    Installing,
    Error(String),
}

/// Host → UI. The egui context arrives once the UI thread is up; until then
/// commands still queue, they are simply drawn on the next heartbeat.
pub struct UiChannel {
    tx: Sender<UiCommand>,
    ctx: Mutex<Option<egui::Context>>,
    /// The palette's window: the UI thread's root window.
    window: AtomicIsize,
}

impl UiChannel {
    pub fn send(&self, command: UiCommand) {
        if self.tx.send(command).is_err() {
            return;
        }
        if let Ok(guard) = self.ctx.lock() {
            if let Some(ctx) = guard.as_ref() {
                ctx.request_repaint();
            }
        }
        // eframe paints a hidden window at most every 100 ms however soon
        // it is asked to, and the palette's window, which reads these
        // commands, is hidden nearly all the time. A paint message posted
        // to it reaches eframe as a redraw event, which it paints at once.
        let window = self.window.load(Ordering::Relaxed);
        if window != 0 {
            unsafe { PostMessageW(window as HWND, WM_PAINT, 0, 0) };
        }
    }

    pub fn attach(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.ctx.lock() {
            *guard = Some(ctx);
        }
    }

    /// The palette's window, once the UI thread has it.
    pub fn attach_window(&self, window: isize) {
        self.window.store(window, Ordering::Relaxed);
    }
}

/// UI → host.
pub struct HostChannel {
    tx: Sender<HostRequest>,
    hwnd: AtomicIsize,
}

impl HostChannel {
    pub fn send(&self, request: HostRequest) {
        if self.tx.send(request).is_err() {
            return;
        }
        let hwnd = self.hwnd.load(Ordering::Relaxed);
        if hwnd != 0 {
            unsafe { PostMessageW(hwnd as HWND, WM_APP_UI, 0, 0) };
        }
    }

    pub fn set_host_window(&self, hwnd: HWND) {
        self.hwnd.store(hwnd as isize, Ordering::Relaxed);
    }
}

pub struct Bridge {
    pub to_ui: Arc<UiChannel>,
    pub to_host: Arc<HostChannel>,
    pub ui_rx: Receiver<UiCommand>,
    pub host_rx: Receiver<HostRequest>,
}

pub fn create() -> Bridge {
    let (ui_tx, ui_rx) = channel();
    let (host_tx, host_rx) = channel();
    Bridge {
        to_ui: Arc::new(UiChannel {
            tx: ui_tx,
            ctx: Mutex::new(None),
            window: AtomicIsize::new(0),
        }),
        to_host: Arc::new(HostChannel {
            tx: host_tx,
            hwnd: AtomicIsize::new(0),
        }),
        ui_rx,
        host_rx,
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_host_command: HostCommand {
        HostCommand::DetailedLogMark => to::row("commands.log-mark"),
        HostCommand::OpenFleet | HostCommand::DetailedLogDelete | HostCommand::Exit => to::row("commands.high-risk"),
        HostCommand::TogglePlugin(_) => to::row("plugins.turn-on"),
        HostCommand::OpenSettings => to::At::Commands(&["wincraft.open-settings"]),
        HostCommand::OpenStore => to::At::Commands(&["wincraft.plugin-store"]),
        HostCommand::OpenAbout => to::At::Commands(&["wincraft.about"]),
        HostCommand::OpenLayout => to::At::Commands(&["wincraft.saved-layout"]),
        HostCommand::OpenLog => to::At::Commands(&["wincraft.log-file"]),
        HostCommand::OpenConfig => to::At::Commands(&["wincraft.config-file"]),
        HostCommand::UpdateAll => to::At::Commands(&["wincraft.update-all"]),
        HostCommand::UpdateWinCraft => to::At::Commands(&["wincraft.update"]),
        HostCommand::UpdateFleet => to::At::Commands(&["wincraft.update-fleet"]),
        HostCommand::DetailedLog => to::At::Commands(&["wincraft.detailed-log"]),
        HostCommand::DetailedLogReport => to::At::Commands(&["wincraft.detailed-log-report"]),
        HostCommand::PaletteCentre => to::At::Commands(&["wincraft.palette-centre"]),
        HostCommand::MarkAllSeen => to::At::Commands(&["wincraft.mark-all-seen"]),
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_host_setting: HostSetting {
        HostSetting::Search(_) => to::row("settings.palette-search"),
        HostSetting::Tips(_) => to::row("settings.tips"),
        HostSetting::AgentDoor(_) => to::row("agents.switch"),
        HostSetting::StartWithWindows(_) => to::At::Settings(&["wincraft.start_with_windows"]),
        HostSetting::Theme(_) => to::At::Settings(&["wincraft.theme"]),
        HostSetting::Mode(_) => to::At::Settings(&["wincraft.mode"]),
        HostSetting::CheckUpdatesDaily(_) => to::At::Settings(&["wincraft.check_updates"]),
        HostSetting::DownloadUpdatesAhead(_) => to::At::Settings(&["wincraft.download_updates_ahead"]),
        HostSetting::DetailedLog(_) => to::At::Settings(&["wincraft.detailed_log"]),
        HostSetting::OpenOnMainMonitor(_) => to::At::Settings(&["wincraft.open_on_main_monitor"]),
        HostSetting::ChatList(_) => to::At::Settings(&["wincraft.chat_list_in_wincraft"]),
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_arrange_action: ArrangeAction {
        ArrangeAction::Activate(_) => to::row("windows.switch"),
        ArrangeAction::Reorder{..} => to::row("windows.order"),
        ArrangeAction::MoveToDesktop{..} | ArrangeAction::ShowOnAllDesktops{..} => to::row("windows.desktop"),
        ArrangeAction::MoveToMonitor{..} => to::row("windows.monitor"),
        ArrangeAction::Close(_) => to::row("windows.close"),
        ArrangeAction::Rename{..} | ArrangeAction::AskName(_) => to::row("windows.rename"),
        ArrangeAction::NewWindow{..} => to::row("windows.new"),
        ArrangeAction::SetGroups(_) => to::row("windows.groups"),
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_layout_action: LayoutAction {
        LayoutAction::SetDesktop{..} => to::row("layout.desktop"),
        LayoutAction::Forget(_) => to::row("layout.forget"),
        LayoutAction::RestoreNow => to::row("layout.restore"),
        LayoutAction::SaveNow => to::row("layout.save"),
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_host_request: HostRequest {
        HostRequest::UiReady{..} | HostRequest::CommandDetails(_) | HostRequest::LayoutRefresh | HostRequest::ClaudeRefresh => to::no(to::INSIDE),
        HostRequest::UpdateWindowSeen | HostRequest::FleetRefresh | HostRequest::FocusWindow(_) => to::no(to::INSIDE),
        HostRequest::ListPick{..} | HostRequest::PromptAnswer{..} => to::no("the command that asked has its own row"),
        HostRequest::RunAction(_) | HostRequest::Arrange{..} | HostRequest::Layout{..} | HostRequest::SetHostSetting(_) => to::no("its own actions have rows"),
        HostRequest::HideUpdate{..} => to::row("updates.hide"),
        HostRequest::ShowPluginPage(_) | HostRequest::ArrangeDigit(_) | HostRequest::OpenPath(_) => to::no(to::LOOKS),
        HostRequest::RestoreMarks(_) => to::no("takes the mark of the last action back"),
        HostRequest::ClearPaletteUsage => to::row("settings.clear-usage"),
        HostRequest::SetPaletteSpot{..} => to::row("palette.place"),
        HostRequest::SetPluginEnabled{..} => to::row("plugins.turn-on"),
        HostRequest::ResetPlugin(_) => to::row("settings.reset-page"),
        HostRequest::SetShortcuts(_) => to::row("hotkeys.reset-all"),
        HostRequest::CheckForUpdates => to::row("updates.check"),
        HostRequest::CancelUpdate => to::row("updates.cancel"),
        HostRequest::Exit | HostRequest::RenewOldCopy => to::row("commands.high-risk"),
        HostRequest::RunCommand(_) | HostRequest::OpenList(_) => to::At::AnyOf("commands.run"),
        HostRequest::MarkAllSeen(_) => to::At::Commands(&["wincraft.mark-all-seen"]),
        HostRequest::SetSetting{..} => to::At::AnyOf("settings.change"),
        HostRequest::PressButton{..} => to::At::AnyOf("settings.press"),
        HostRequest::UpdateNow | HostRequest::UpdateFromWindow => to::At::Commands(&["wincraft.update"]),
        HostRequest::ChangeHotkeyOf(_) | HostRequest::SetHotkey{..} => to::At::AnyOf("hotkeys.change"),
    }
}
