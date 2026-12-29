//! The button of an old copy's red strip: "Install the newest", or "Open the
//! installed one" when that is newer than the copy that runs. Only that
//! click starts it. The new version is downloaded and checked while the old
//! copy still runs. Then the old copy closes, and its process runs the new
//! version's `--install`, as `irm … | iex` on the app's page does.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::core::app::app;
use crate::core::other_install;
use crate::core::update::{self, Checked};
use crate::core::{config, install, logging};
use crate::store::github;

/// The old copy starts again with this flag when the new one could not be
/// installed, and says so.
pub const FAILED_FLAG: &str = "--renew-failed";

/// What the process does after the app closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Starts the installed copy, which is newer.
    OpenInstalled,
    /// Runs the installer of this downloaded version.
    Install(PathBuf),
}

static PENDING: Mutex<Option<Plan>> = Mutex::new(None);

/// Set by the host right before it closes.
pub fn at_exit(plan: Plan) {
    if let Ok(mut pending) = PENDING.lock() {
        *pending = Some(plan);
    }
}

pub fn take() -> Option<Plan> {
    PENDING.lock().ok().and_then(|mut pending| pending.take())
}

fn dir() -> PathBuf {
    config::data_dir().join("renew")
}

/// Starts it. The text is for the user to read now; `ready` hears, maybe
/// from a thread of its own, that the app can close, or why not.
pub fn begin(ready: impl FnOnce(Result<Plan, String>) + Send + 'static) -> Option<String> {
    let mine = super::mine()?;
    if other_install::held_back(app()) {
        log::info!("test instance: \"{}\" skipped", mine.button());
        return None;
    }
    if mine.installed_is_newer {
        ready(Ok(Plan::OpenInstalled));
        return None;
    }
    if let Some(package) = update::current_package() {
        return Some(other_install::inside_a_package(app(), &package));
    }
    if !other_install::claim() {
        return None;
    }
    let started = std::thread::Builder::new()
        .name("renew".into())
        .spawn(move || {
            let result = download(&dir());
            other_install::release();
            ready(result.map(Plan::Install));
        });
    if let Err(err) = started {
        other_install::release();
        log::warn!("old copy: could not start the download: {err}");
        return Some(other_install::not_downloaded(app()));
    }
    None
}

fn download(dir: &Path) -> Result<PathBuf, String> {
    let failed = |err: String| {
        log::warn!("old copy: the newest version was not downloaded: {err}");
        other_install::not_downloaded(app())
    };
    let found = update::check(app().version, true).result;
    let release = match found.map_err(|err| failed(err.to_string()))? {
        Checked::Newer(release) => release,
        Checked::NoRelease | Checked::UpToDate(_) => {
            return Err(format!(
                "There is no newer {} to download now. Try again later.",
                app().name
            ))
        }
    };
    log::info!("old copy: downloads {}", release.tag);
    std::fs::create_dir_all(dir).map_err(|err| failed(err.to_string()))?;
    update::download_as(
        &release,
        dir,
        app().exe,
        &update::Web,
        github::releases_override().is_some(),
        &mut |_, _| true,
    )
    .map(|(exe, _)| exe)
    .map_err(failed)
}

/// Runs in the old process after its host stopped and its single-instance
/// mutex was freed. The exit code is 0 when a newer version runs.
pub fn run(plan: &Plan) -> i32 {
    logging::reopen_appending();
    let result = run_with(plan, &mut other_install::run_installer, &mut |exe, args| {
        install::start_detached(exe, args)
            .map(drop)
            .map_err(|err| err.to_string())
    });
    if result == 0 && matches!(plan, Plan::Install(_)) && app().only_plugin().is_some() {
        other_install::show_when_it_runs(app());
    }
    result
}

/// Starts an exe with these arguments.
type Start<'a> = dyn FnMut(&Path, &[String]) -> Result<(), String> + 'a;

fn run_with(
    plan: &Plan,
    run_installer: &mut dyn FnMut(&Path) -> Result<i32, String>,
    start: &mut Start<'_>,
) -> i32 {
    let result = match plan {
        Plan::OpenInstalled => start(&install::exe(), &other_install::open_args()),
        Plan::Install(exe) => run_installer(exe).and_then(|code| {
            if code == install::DONE {
                Ok(())
            } else {
                Err(format!("the installer ended with {code}"))
            }
        }),
    };
    if let Plan::Install(exe) = plan {
        if let Some(Err(err)) = exe.parent().map(std::fs::remove_dir_all) {
            log::info!("{} was not deleted: {err}", exe.display());
        }
    }
    let Err(err) = result else {
        log::info!("old copy: the newer version took over");
        return 0;
    };
    log::warn!("old copy: the newer version was not started: {err}");
    // Better the old copy than none.
    let again = std::env::current_exe()
        .map_err(|err| err.to_string())
        .and_then(|own| start(&own, &[FAILED_FLAG.to_string()]));
    if let Err(err) = again {
        log::error!("old copy: it did not start again: {err}");
    }
    1
}

/// What the old copy says after `FAILED_FLAG`.
pub fn failed_words() -> String {
    format!(
        "The newer {name} could not be started, so the old one runs again. \
         Get {name} from {}.",
        other_install::site(app()),
        name = app().name
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ran(plan: &Plan, code: Result<i32, String>) -> (i32, Vec<String>) {
        let mut started = Vec::new();
        let result = run_with(plan, &mut |_| code.clone(), &mut |_, args| {
            started.extend_from_slice(args);
            Ok(())
        });
        (result, started)
    }

    #[test]
    fn the_old_copy_comes_back_only_when_the_newer_one_does_not_run() {
        let plan = Plan::Install(PathBuf::from("no-such-folder/fleet.exe"));
        assert_eq!(ran(&plan, Ok(install::DONE)), (0, vec![]));
        for bad in [Ok(install::FAILED), Err("blocked".to_string())] {
            assert_eq!(ran(&plan, bad), (1, vec![FAILED_FLAG.to_string()]));
        }
        let open = ran(&Plan::OpenInstalled, Ok(9));
        assert_eq!(open, (0, vec![other_install::OPEN_FLAG.to_string()]));
    }

    #[test]
    fn a_test_copy_downloads_nothing() {
        super::super::tests::as_old(false, || {
            assert_eq!(begin(|_| panic!("nothing starts")), None);
        });
        assert_eq!(begin(|_| panic!("not an old copy")), None);
    }
}
