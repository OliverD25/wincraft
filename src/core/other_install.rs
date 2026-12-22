//! "Open the Fleet app" and "Install the Fleet app" in WinCraft: the way
//! from its chat list to the app that is the same list alone. Nothing here
//! runs without that click. An installed Fleet is started. A missing one is
//! downloaded from its releases, checked against the release's checksum,
//! and installed by its own `--install`, as `irm … | iex` on its page does.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::core::app::{app, App};
use crate::core::update::{self, Fetch};
use crate::core::{config, install, instance, other_app};
use crate::store::github;

/// Opens the window at start in the app that is one plugin alone.
pub const OPEN_FLAG: &str = "--open";
/// How long the installed app may take to come up before it is asked to
/// show its window.
const STARTS_WITHIN: Duration = Duration::from_secs(15);

/// What the button does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Open,
    Install,
}

impl Offer {
    pub fn label(self) -> &'static str {
        match self {
            Offer::Open => "Open the Fleet app",
            Offer::Install => "Install the Fleet app",
        }
    }

    /// `list_here`: the app has the list too, which closes for Fleet.
    pub fn hint(self, list_here: bool) -> &'static str {
        match self {
            Offer::Open if !list_here => "Opens Fleet, the app with the chat list.",
            Offer::Install if !list_here => {
                "Downloads Fleet, the app with the chat list, and starts it."
            }
            Offer::Open => {
                "Opens Fleet, the chat list as an app of its own. \
                 The list in WinCraft closes while it runs."
            }
            Offer::Install => {
                "Downloads Fleet, the chat list as an app of its own, and starts it. \
                 The list in WinCraft closes while it runs."
            }
        }
    }
}

/// Fleet, for WinCraft.
fn other() -> Option<&'static App> {
    if app().only_plugin().is_some() {
        return None;
    }
    other_app::others().find(|other| other.only_plugin().is_some())
}

#[cfg(test)]
thread_local! {
    /// Whether Fleet is installed, in a unit test.
    pub(crate) static INSTALLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// How often `start` was asked, in a unit test.
    pub(crate) static STARTED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn is_installed(other: &App) -> bool {
    #[cfg(test)]
    {
        let _ = other;
        INSTALLED.get()
    }
    #[cfg(not(test))]
    install::exe_of(other).is_file()
}

/// None in the Fleet app itself.
pub fn offer() -> Option<Offer> {
    other().map(|other| {
        if is_installed(other) {
            Offer::Open
        } else {
            Offer::Install
        }
    })
}

/// What a key press says while Fleet is not on this PC; None when it is.
pub fn missing() -> Option<String> {
    other()
        .filter(|other| !is_installed(other))
        .map(|other| format!("{} is not installed. Click here to install it.", other.name))
}

static INSTALLING: AtomicBool = AtomicBool::new(false);

pub fn is_installing() -> bool {
    INSTALLING.load(Ordering::SeqCst)
}

/// Does what `offer` says. The text is for the user to read now; `ended`
/// hears from a thread of its own how an install went.
pub fn start(ended: impl FnOnce(Result<(), String>) + Send + 'static) -> Option<String> {
    let other = other()?;
    #[cfg(test)]
    STARTED.set(STARTED.get() + 1);
    if cfg!(test) || instance::is_test() {
        log::info!("test instance: opening {} skipped", other.name);
        return None;
    }
    if is_installed(other) {
        return open(other).err();
    }
    if let Some(package) = update::current_package() {
        return Some(format!(
            "{app} runs inside {package}, so it cannot install {name}. \
             Get {name} from {}.",
            site(other),
            app = app().name,
            name = other.name
        ));
    }
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Some(format!("{} is being installed already.", other.name));
    }
    let started = std::thread::Builder::new()
        .name("other-install".into())
        .spawn(move || {
            let dir = config::data_dir().join("other-app");
            let result = install_from(other, &update::Web, &dir, &mut run_installer);
            INSTALLING.store(false, Ordering::SeqCst);
            if result.is_ok() {
                show_when_it_runs(other);
            }
            ended(result);
        });
    match started {
        Ok(_) => Some(format!(
            "Downloading {name}. It opens by itself when it is ready.",
            name = other.name
        )),
        Err(err) => {
            INSTALLING.store(false, Ordering::SeqCst);
            log::warn!("could not start the install of {}: {err}", other.name);
            Some(not_downloaded(other))
        }
    }
}

fn open(other: &App) -> Result<(), String> {
    log::info!("opens {}", other.name);
    install::start_detached(&install::exe_of(other), &[OPEN_FLAG.to_string()])
        .map(drop)
        .map_err(|err| {
            log::warn!("{} did not start: {err}", other.name);
            not_started(other.name)
        })
}

/// The installer starts the app, in the tray when it was on this PC before.
fn show_when_it_runs(other: &App) {
    let until = Instant::now() + STARTS_WITHIN;
    while !other_app::runs(other) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = open(other);
}

fn install_from(
    other: &App,
    web: &dyn Fetch,
    dir: &Path,
    run: &mut dyn FnMut(&Path) -> Result<i32, String>,
) -> Result<(), String> {
    let result = download(other, web, dir)
        .map_err(|err| {
            log::warn!("{} was not downloaded: {err}", other.name);
            not_downloaded(other)
        })
        .and_then(|exe| {
            let code = run(&exe).map_err(|err| {
                log::warn!("the installer of {} did not start: {err}", other.name);
                not_started(&format!("{}'s installer", other.name))
            })?;
            log::info!("the installer of {} ended with {code}", other.name);
            if code == install::DONE {
                return Ok(());
            }
            Err(format!(
                "{name} could not be installed. Get it from {}.",
                site(other),
                name = other.name
            ))
        });
    if let Err(err) = std::fs::remove_dir_all(dir) {
        log::info!("{} was not deleted: {err}", dir.display());
    }
    result
}

fn download(other: &App, web: &dyn Fetch, dir: &Path) -> Result<PathBuf, String> {
    let releases = format!(
        "https://api.github.com/repos/{}/releases?per_page=10",
        other.update_repo
    );
    let release = github::parse_newest(&web.text(&releases)?)?.ok_or("nothing is published yet")?;
    log::info!("downloads {} {}", other.name, release.tag);
    std::fs::create_dir_all(dir)
        .map_err(|err| format!("cannot create {}: {err}", dir.display()))?;
    update::download_of(other, &release, dir, other.exe, web, false, &mut |_, _| {
        true
    })
    .map(|(exe, _)| exe)
}

fn run_installer(exe: &Path) -> Result<i32, String> {
    let ended = install::start_detached(exe, &["--install".to_string()])
        .and_then(|mut child| child.wait())
        .map_err(|err| err.to_string())?;
    Ok(ended.code().unwrap_or(install::FAILED))
}

fn site(other: &App) -> &'static str {
    other
        .site
        .trim_start_matches("https://")
        .trim_end_matches('/')
}

fn not_downloaded(other: &App) -> String {
    format!(
        "{name} could not be downloaded. Check the internet connection and try again, \
         or get it from {}.",
        site(other),
        name = other.name
    )
}

fn not_started(what: &str) -> String {
    format!(
        "Windows did not start {what}. Windows Security may have stopped it. \
         Look there under Protection history."
    )
}

#[cfg(test)]
mod tests;
