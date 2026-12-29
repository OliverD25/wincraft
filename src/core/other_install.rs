//! "Open the Fleet app" and "Install the Fleet app" in WinCraft: the way
//! from its chat list to the app that is the same list alone. Nothing here
//! runs without that click. An installed Fleet is started. A missing one is
//! downloaded from its releases, checked against the release's checksum,
//! and installed by its own `--install`, as `irm … | iex` on its page does.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::core::app::{app, App};
use crate::core::old_copy::watch::Fix;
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

/// Only the fake release page of a script may answer a test copy; without one
/// it downloads, closes and starts nothing.
pub fn held_back(of: &App) -> bool {
    cfg!(test) || (instance::is_test() && github::releases_override_of(of).is_none())
}

/// A test copy starts the other one in the tray: no window of it may come
/// over the user's work.
pub fn open_args() -> Vec<String> {
    if instance::is_test() {
        return Vec::new();
    }
    vec![OPEN_FLAG.to_string()]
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
    if held_back(other) {
        log::info!("test instance: opening {} skipped", other.name);
        return None;
    }
    if is_installed(other) {
        return open(other).err();
    }
    install_now(other, ended)
}

/// Puts the newest Fleet in the place of an old one that runs: its installer
/// closes the old one. `Fix::OpenInstalled` closes the old one and opens
/// the installed copy. The texts are as for `start`.
pub fn replace_old(
    fix: Fix,
    ended: impl FnOnce(Result<(), String>) + Send + 'static,
) -> Option<String> {
    let other = other()?;
    if held_back(other) {
        log::info!("test instance: replacing the old {} skipped", other.name);
        return None;
    }
    if fix == Fix::Install {
        return install_now(other, ended);
    }
    let started = std::thread::Builder::new()
        .name("other-open".into())
        .spawn(move || ended(close_old(other).and_then(|()| open(other))));
    started.err().map(|err| {
        log::warn!("could not open {}: {err}", other.name);
        not_started(other.name)
    })
}

/// The installed copy's own `--quit` closes whichever copy runs.
fn close_old(other: &App) -> Result<(), String> {
    let still_running = || {
        format!(
            "The old {name} did not close. Close it, then open {name} from the Start menu.",
            name = other.name
        )
    };
    install::start_detached(&install::exe_of(other), &["--quit".to_string()])
        .and_then(|mut child| child.wait())
        .map_err(|err| {
            log::warn!("the old {} was not closed: {err}", other.name);
            still_running()
        })?;
    if other_app::runs(other) {
        return Err(still_running());
    }
    Ok(())
}

/// Takes the one place there is for a download; false while another has it.
pub fn claim() -> bool {
    !INSTALLING.swap(true, Ordering::SeqCst)
}

pub fn release() {
    INSTALLING.store(false, Ordering::SeqCst);
}

pub fn inside_a_package(of: &App, package: &str) -> String {
    format!(
        "{app} runs inside {package}, so it cannot install {name}. \
         Get {name} from {}.",
        site(of),
        app = app().name,
        name = of.name
    )
}

fn install_now(
    other: &'static App,
    ended: impl FnOnce(Result<(), String>) + Send + 'static,
) -> Option<String> {
    if let Some(package) = update::current_package() {
        return Some(inside_a_package(other, &package));
    }
    if !claim() {
        return Some(format!("{} is being installed already.", other.name));
    }
    let started = std::thread::Builder::new()
        .name("other-install".into())
        .spawn(move || {
            let dir = config::data_dir().join("other-app");
            let result = install_from(other, &update::Web, &dir, &mut run_installer);
            release();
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
            release();
            log::warn!("could not start the install of {}: {err}", other.name);
            Some(not_downloaded(other))
        }
    }
}

fn open(other: &App) -> Result<(), String> {
    log::info!("opens {}", other.name);
    install::start_detached(&install::exe_of(other), &open_args())
        .map(drop)
        .map_err(|err| {
            log::warn!("{} did not start: {err}", other.name);
            not_started(other.name)
        })
}

/// The installer starts the app, in the tray when it was on this PC before.
pub fn show_when_it_runs(other: &App) {
    if instance::is_test() {
        log::info!("test instance: the window of {} stays closed", other.name);
        return;
    }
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
    let fake = github::releases_override_of(other);
    let local_fake = fake.is_some();
    let releases = fake.unwrap_or_else(|| {
        format!(
            "https://api.github.com/repos/{}/releases?per_page=10",
            other.update_repo
        )
    });
    let release = github::parse_newest(&web.text(&releases)?)?.ok_or("nothing is published yet")?;
    log::info!("downloads {} {}", other.name, release.tag);
    std::fs::create_dir_all(dir)
        .map_err(|err| format!("cannot create {}: {err}", dir.display()))?;
    update::download_of(
        other,
        &release,
        dir,
        other.exe,
        web,
        local_fake,
        &mut |_, _| true,
    )
    .map(|(exe, _)| exe)
}

pub fn run_installer(exe: &Path) -> Result<i32, String> {
    let ended = install::start_detached(exe, &["--install".to_string()])
        .and_then(|mut child| child.wait())
        .map_err(|err| err.to_string())?;
    Ok(ended.code().unwrap_or(install::FAILED))
}

pub fn site(other: &App) -> &'static str {
    other
        .site
        .trim_start_matches("https://")
        .trim_end_matches('/')
}

pub fn not_downloaded(other: &App) -> String {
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
