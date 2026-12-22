//! Which app this exe is: its name, and every name Windows, a file or
//! another program knows it by. The exe's `main` gives `run` one `App`, which
//! is set before anything else; the rest of the code asks `app()`.
//!
//! There are two (`apps.rs`): WinCraft, and Fleet, the deck as an app of its
//! own. So a name in shared code comes from here and is never written out.
//! `core::outside_names` holds WinCraft's names by hand and fails when one
//! changes.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{LazyLock, Mutex, OnceLock};

pub struct App {
    /// What the user reads: window titles, notices, the logon task and the
    /// Start menu shortcut.
    pub name: &'static str,
    /// What the user reads as the name of the chat list: the app's own name
    /// where the list is the whole app. "Fleet" is only that app; the same
    /// list inside WinCraft has a name of its own, so nobody takes one for
    /// the other.
    pub list_name: &'static str,
    /// The word a script types and files start with, in small letters.
    pub id: &'static str,
    pub version: &'static str,
    /// The day the exe was built, as "2026-12-31".
    pub build_date: &'static str,
    pub exe: &'static str,
    /// What every window class of the app starts with.
    pub class_prefix: &'static str,
    /// The folder in `%LOCALAPPDATA%` for settings and logs.
    pub data_folder: &'static str,
    /// The folder in `%LOCALAPPDATA%\Programs` the exe is installed in.
    pub install_folder: &'static str,
    /// What every environment variable of the app starts with.
    pub env_prefix: &'static str,
    /// The GitHub repository the releases come from, as "owner/name". Two
    /// apps never share one: each reads its newest release, so the release
    /// of one would be offered as an update to the other.
    pub update_repo: &'static str,
    /// Whether a release may be marked as a pre-release on GitHub. GitHub
    /// never calls one of those "latest", so the updater of such an app
    /// asks for the list of releases and takes the highest version itself.
    pub pre_releases: bool,
    /// What an agent reads first, in `describe`: what the app is and how
    /// its commands answer.
    pub about: &'static str,
    /// The line Windows shows under the Start menu shortcut.
    pub shortcut_note: &'static str,
    /// The page About opens under "Repository".
    pub site: &'static str,
    /// The page About opens under "Issues".
    pub help: &'static str,
    /// The icon of the app's windows: 64 x 64 pixels in RGBA. The icons of
    /// the exe and the tray are resources, see build.rs.
    pub window_icon: &'static [u8],
    /// The same icon as an .ico file, with every size.
    pub icon_file: &'static [u8],
    /// The command palette: its hotkey, its tray entry and its bookmarks.
    pub has_palette: bool,
    /// The Plugin Store page.
    pub has_store: bool,
    /// The ids of the plugins the app has; None for every plugin there is.
    pub plugins: Option<&'static [&'static str]>,
}

impl App {
    pub fn class(&self, part: &str) -> String {
        format!("{}{part}", self.class_prefix)
    }

    /// A mutex or an event of this Windows session.
    pub fn local(&self, part: &str) -> String {
        format!(r"Local\{}.{part}", self.name)
    }

    /// A file of the app: "log" gives "wincraft.log".
    pub fn file(&self, part: &str) -> String {
        format!("{}.{part}", self.id)
    }

    /// The public name of something the app itself owns, as an agent types
    /// it: "theme" gives "wincraft.theme". Also a key in config.json.
    pub fn key(&self, part: &str) -> String {
        format!("{}.{part}", self.id)
    }

    pub fn env(&self, part: &str) -> String {
        format!("{}_{part}", self.env_prefix)
    }

    /// An address under the release repository's page.
    pub fn repo_page(&self, part: &str) -> String {
        format!("https://github.com/{}/{part}", self.update_repo)
    }

    /// A text of our own written for WinCraft, with this app's name in it:
    /// "WinCraft" and "wincraft" are swapped for `name` and `id`. A text
    /// that also holds something of the user's (a file, a window) is put
    /// together with `name` instead, so their words are never changed.
    pub fn words<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if self.name == WORDS_NAME && self.id == WORDS_ID {
            return Cow::Borrowed(text);
        }
        Cow::Owned(
            text.replace(WORDS_NAME, self.name)
                .replace(WORDS_ID, self.id),
        )
    }

    /// A text of the chat list, written with "Fleet" for the list and
    /// "WinCraft" for the app it runs in, in this app's own names. A text
    /// about the Fleet app itself never goes through here.
    pub fn list_words(&self, text: &str) -> String {
        let text = self.words(text);
        if self.list_name == LIST_WORD {
            return text.into_owned();
        }
        let whose = format!("{LIST_WORD}'s");
        let own = if self.list_name.ends_with('s') {
            format!("{}'", self.list_name)
        } else {
            format!("{}'s", self.list_name)
        };
        text.replace(&whose, &own)
            .replace(LIST_WORD, self.list_name)
    }

    /// `list_words` for a label that a plugin hands to the host. Each text
    /// is made once and kept.
    pub fn list_label(&self, text: &'static str) -> &'static str {
        type Made = HashMap<(&'static str, &'static str), &'static str>;
        static MADE: LazyLock<Mutex<Made>> = LazyLock::new(Mutex::default);
        if !text.contains(LIST_WORD) || self.list_name == LIST_WORD {
            return text;
        }
        let mut made = MADE.lock().unwrap_or_else(|broken| broken.into_inner());
        made.entry((self.id, text))
            .or_insert_with(|| self.list_words(text).leak())
    }

    /// The plugin that is the whole app: Fleet is the deck and nothing
    /// else, so the deck's window, tray icon and settings page are the
    /// app's own. None for an app that holds many tools.
    pub fn only_plugin(&self) -> Option<&'static str> {
        match self.plugins {
            Some([id]) => Some(id),
            _ => None,
        }
    }

    /// The title of a tool's window: "WinCraft · Shortcut manager", and only
    /// the tool's name where that starts with the app's.
    pub fn title(&self, tool: &str) -> String {
        if tool.starts_with(self.name) {
            tool.to_string()
        } else {
            format!("{} \u{b7} {tool}", self.name)
        }
    }

    /// One of two texts of our own: `many` for an app with plugins, `one`
    /// for an app that is a single tool and never speaks of plugins.
    pub fn either<'a>(&self, many: &'a str, one: &'a str) -> Cow<'a, str> {
        self.words(if self.only_plugin().is_some() {
            one
        } else {
            many
        })
    }

    pub fn has_plugin(&self, id: &str) -> bool {
        self.plugins.is_none_or(|ids| ids.contains(&id))
    }

    /// What the app calls itself in a web request.
    pub fn user_agent(&self) -> String {
        format!("{}/{}", self.name, self.version)
    }
}

/// The names our own texts are written with.
const WORDS_NAME: &str = "WinCraft";
const WORDS_ID: &str = "wincraft";
/// The list's name in those texts.
const LIST_WORD: &str = "Fleet";

static APP: OnceLock<&'static App> = OnceLock::new();

/// Says which app this is, once; a second call changes nothing and is an
/// error.
pub fn set(app: &'static App) -> Result<(), String> {
    set_in(&APP, app)
}

fn set_in(cell: &OnceLock<&'static App>, app: &'static App) -> Result<(), String> {
    cell.set(app)
        .map_err(|_| format!("the app is already set, {} came second", app.name))
}

/// The app this exe is. A test needs no `set`: it is WinCraft there, or
/// the app of `tests::as_app`.
pub fn app() -> &'static App {
    #[cfg(test)]
    return tests::pretended()
        .or(APP.get().copied())
        .unwrap_or(&crate::WINCRAFT);
    #[cfg(not(test))]
    APP.get().expect("run sets the app before anything else")
}

/// A name made from the app's value the first time it is asked for, and
/// kept, so a hot path such as finding a window makes no new text.
pub struct Name {
    make: fn(&App) -> String,
    made: OnceLock<String>,
}

impl Name {
    pub const fn new(make: fn(&App) -> String) -> Self {
        Self {
            make,
            made: OnceLock::new(),
        }
    }
}

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        // The kept name is WinCraft's, for every other test.
        #[cfg(test)]
        if let Some(app) = tests::pretended() {
            return (self.make)(app).leak();
        }
        self.made.get_or_init(|| (self.make)(app()))
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        self
    }
}

impl std::fmt::Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self)
    }
}

#[cfg(test)]
pub(crate) mod tests;
