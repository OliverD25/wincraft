//! The rows of the host's own Settings pages, which declare no fields the
//! way plugins do. One table per page, in the order the page draws them.
//! `tests.rs` checks every label and anchor here against the page's source,
//! and every `RowText::new("...")` on a page against this table, so a row
//! added to a page without a line here fails the tests.

use super::{Entry, Kind, Place};
use crate::core::app::{app, App};
use crate::core::ui_bridge::Page;

pub struct HostRow {
    pub page: Page,
    /// The heading the row sits under; empty for none.
    pub section: &'static str,
    /// The row's `id_salt` on its page; empty for the whole page.
    pub anchor: &'static str,
    /// The agent door's name for it; empty makes "wincraft.<anchor>".
    pub key: &'static str,
    pub kind: Kind,
    pub label: &'static str,
    pub help: &'static str,
}

impl HostRow {
    /// Whether `app` draws this row.
    pub fn is_in(&self, app: &App) -> bool {
        let of_the_palette = self.section == SEARCH
            || ["palette-hotkey", "show-tips", "show-tips-again"].contains(&self.anchor);
        let of_many_tools = self.anchor == "main-monitor";
        has_page(app, self.page)
            && (app.has_palette || !of_the_palette)
            && (app.only_plugin().is_none() || !of_many_tools)
    }

    pub fn entry(&self) -> Entry {
        let page = page_label(self.page);
        let key = if self.key.is_empty() {
            app().key(&app().words(self.anchor))
        } else {
            app().words(self.key).into_owned()
        };
        Entry {
            key,
            kind: self.kind,
            label: app().words(self.label).into_owned(),
            help: match self.anchor {
                "agent-door" => app().either(self.help, AGENT_DOOR_ALONE),
                _ => app().words(self.help),
            }
            .into_owned(),
            owner: String::new(),
            section: self.section.to_string(),
            place: Place::Page(self.page),
            anchor: self.anchor.to_string(),
            also: String::new(),
            at: if self.section.is_empty() {
                page.to_string()
            } else {
                format!("{page} \u{203a} {}", self.section)
            },
        }
    }
}

const AGENT_DOOR_ALONE: &str =
    "Agents and AI chats can change WinCraft's settings and hotkeys with the wincraft command.";

/// Whether the side menu of `app` has this page. The Plugins page is there
/// in every app: where one plugin is the whole app it is that plugin's
/// page, under the plugin's own `page_name`.
pub fn has_page(app: &App, page: Page) -> bool {
    match page {
        Page::Store => app.has_store,
        Page::Bookmarks => app.has_palette,
        Page::Layout => app.has_plugin("layout_keeper"),
        Page::General | Page::Themes | Page::Plugins | Page::Shortcuts | Page::About => true,
    }
}

/// The page's name in the side menu; a test in `ui::settings` checks it
/// against the menu.
fn page_label(page: Page) -> &'static str {
    match page {
        Page::General => "General",
        Page::Themes => "Themes",
        Page::Plugins => "Plugins",
        Page::Shortcuts => "Hotkeys",
        Page::Layout => "Layout",
        Page::Bookmarks => "Bookmarks",
        Page::Store => "Plugin Store",
        Page::About => "About",
    }
}

const fn row(
    page: Page,
    section: &'static str,
    anchor: &'static str,
    key: &'static str,
    kind: Kind,
    label: &'static str,
    help: &'static str,
) -> HostRow {
    HostRow {
        page,
        section,
        anchor,
        key,
        kind,
        label,
        help,
    }
}

const SEARCH: &str = "Palette search";

use Kind::{Hotkey, Row, Setting};
use Page::{About, Bookmarks, General, Layout, Store, Themes};

pub const HOST_ROWS: &[HostRow] = &[
    // general.rs and path_row.rs
    row(General, "", "autostart", "wincraft.start_with_windows", Setting,
        "Start with Windows",
        "Launch when you sign in, with a logon task in Task Scheduler."),
    row(General, "", "palette-hotkey", "wincraft.palette", Hotkey,
        "Palette hotkey",
        "The keys that open the palette."),
    row(General, "", "main-monitor", "wincraft.open_on_main_monitor", Setting,
        "Open on the main monitor",
        "The palette, Settings, Quick access and WinCraft's other windows open on the main monitor of Windows, wherever the mouse is."),
    row(General, "", "agent-door", "wincraft.agent_door", Setting,
        "Let agents change WinCraft",
        "Agents and AI chats can change WinCraft's settings, hotkeys and plugins with the wincraft command."),
    row(General, "", "wincraft-on-path", "", Row,
        "wincraft command on PATH",
        "So agents and terminals can run the wincraft command."),
    row(General, "", "show-tips", "wincraft.show_tips", Setting,
        "Show tips",
        "Short hints in the palette and on empty pages that explain a feature."),
    row(General, "", "show-tips-again", "wincraft.show_tips_again", Setting,
        "Tips seen",
        "Brings back tips you dismissed or have already seen."),
    row(General, "", "config-file", "", Row,
        "Config file",
        "Opens config.json, where WinCraft keeps its settings."),
    row(General, "", "log-file", "", Row,
        "Log file",
        "Opens the log WinCraft writes."),
    row(General, "", "detailed-log", "wincraft.detailed_log", Setting,
        "Detailed log",
        "Records everything WinCraft does, to find a bug."),
    row(General, SEARCH, "terminal-shell", "wincraft.terminal_shell", Setting,
        "Terminal shell",
        "What commands typed after > run in."),
    row(General, SEARCH, "terminal-custom", "wincraft.terminal_custom", Setting,
        "Custom command",
        "Shown when Terminal shell is Custom: the command line it runs."),
    row(General, SEARCH, "web-url", "wincraft.web_url", Setting,
        "Web search address",
        "What Search the web opens. {query} is where the words go."),
    row(General, SEARCH, "ask-ai-site", "wincraft.ask_ai_site", Setting,
        "Ask AI site",
        "Ask AI and the ? prefix open this website with your question."),
    row(General, SEARCH, "ask-ai-custom", "wincraft.ask_ai_custom", Setting,
        "Custom AI address",
        "Shown when Ask AI site is Custom: {query} is where the question goes."),
    row(General, SEARCH, "everything", "wincraft.file_search", Setting,
        "File search: Everything, then Windows index",
        "Finds files and folders on every disk while you type."),
    row(General, SEARCH, "file-search-fallback", "wincraft.file_search_fallback", Setting,
        "Use the Windows index when Everything is not running",
        "Slower than Everything, and it only finds what Windows Search has indexed."),
    row(General, SEARCH, "terminal-history", "wincraft.terminal_history", Setting,
        "Remember terminal history",
        "Keeps the last 100 commands run from the palette."),
    row(General, SEARCH, "rank-by-use", "wincraft.rank_by_use", Setting,
        "Learn from my picks",
        "Results you pick often move up."),
    row(General, SEARCH, "usage-history", "", Row,
        "Usage history",
        "Forgets which results you picked."),
    // themes.rs
    row(Themes, "", "theme", "wincraft.theme", Setting,
        "Theme",
        "How WinCraft looks. Point at a theme to try it."),
    row(Themes, "", "mode", "wincraft.mode", Setting,
        "Mode",
        "Light or dark. System follows the Windows app mode."),
    // layout.rs, bookmarks.rs and store.rs have no settings rows
    row(Layout, "", "", "wincraft.page.layout", Kind::Page,
        "Layout",
        "Where each saved window comes back to after a restart."),
    row(Bookmarks, "", "", "wincraft.page.bookmarks", Kind::Page,
        "Bookmarks",
        "Short phrases that open a folder, a file or a web address from the palette."),
    row(Store, "", "", "wincraft.page.store", Kind::Page,
        "Plugin Store",
        "Find and add more plugins."),
    // about.rs
    row(About, "", "version", "", Row,
        "Version",
        "The WinCraft version you run."),
    row(About, "", "check-daily", "wincraft.check_updates", Setting,
        "Check for updates automatically",
        "Asks GitHub every hour and tells you. Nothing installs until you click Update now."),
    row(About, "", "download-ahead", "wincraft.download_updates_ahead", Setting,
        "Download updates ahead",
        "Downloads and checks a new version in the background."),
    row(About, "", "links", "", Row,
        "Links",
        "The repository and the issues on GitHub."),
    row(About, "", "fonts", "", Row,
        "Fonts",
        "The fonts WinCraft uses."),
    row(About, "", "updates", "", Row,
        "Updates",
        "Whether a newer version is out, and Update now."),
];
