//! The host's steps of "Update all": `core::update_all` says what comes
//! next, this file does it. Nothing here waits on the host's thread: GitHub
//! and the download have a thread of their own, and a timer looks at Fleet
//! while there is something to look at.

use super::update_news::FleetNews;
use super::*;
use crate::core::app::App;
use crate::core::update_all::{end_words, in_sentence, Act, End, Ending, Job, Newest, Run};
use crate::core::update_all::{Seen, Started};
use crate::core::update_notice::Stage;
use crate::core::{other_app, other_update, quit, version_info};
use crate::store::release_lookup::{self, CheckError};

/// How often the timer looks at Fleet during a run.
const LOOK_EVERY_MS: u32 = 1_000;

/// What the threads of a run tell the host.
pub(super) enum Event {
    Looked {
        own: update::Asked,
        fleet: github::Lookup,
    },
    /// Percent of Fleet's download, when the server said how much there is.
    Progress(Option<u8>),
    Staged(Result<(), String>),
    /// Fleet's newest release, for the notice about both apps.
    FleetNewest(github::Lookup),
}

pub(super) type Tell = Box<dyn Fn(Event) + Send>;

/// What a run and the notice for both apps touch outside this process; a
/// test has a made-up one.
pub(super) trait World {
    /// Whether GitHub may be asked at all: a test instance needs the
    /// made-up release pages of both apps.
    fn allowed(&self) -> bool;
    /// The installed Fleet with what is known of its newest version.
    fn other(&self, known: &[(String, u64)]) -> Option<OtherUpdate>;
    fn fleet(&self) -> Seen;
    /// Asks GitHub for both newest releases, each through its API or not.
    /// False, here and below, when its thread did not start.
    fn look_up(&self, by_api: [bool; 2], tell: Tell) -> bool;
    fn look_up_fleet(&self, by_api: bool, tell: Tell) -> bool;
    /// Downloads Fleet's release into its folder, for its own update.
    fn stage(&self, release: Release, tell: Tell) -> bool;
    fn ask_fleet(&self) -> Result<(), String>;
    /// Closes the Fleet that was started for its update, unless the user
    /// opened its window meanwhile.
    fn close_fleet(&self);
    /// Deletes what a stopped download left in Fleet's folder.
    fn tidy(&self);
    /// False in a test: then only the steps up to WinCraft's own update run.
    fn updates_own(&self) -> bool;
    /// The version of the WinCraft that runs now, for Fleet.
    fn wincraft(&self) -> Option<String>;
    /// Fleet tells WinCraft to say its news; false when that did not work.
    fn tell_wincraft(&self) -> bool;
    /// Whether WinCraft's "Update all" runs and says how it ended.
    fn wincraft_says_it(&self) -> bool;
}

struct Real;

impl Real {
    fn on_a_thread(name: &str, work: impl FnOnce() + Send + 'static) -> bool {
        let thread = std::thread::Builder::new().name(name.to_string());
        thread
            .spawn(work)
            .inspect_err(|err| log::error!("could not start the thread {name}: {err}"))
            .is_ok()
    }
}

fn fleet_app() -> Option<&'static App> {
    other_update::other()
}

fn fleet_dir(fleet: &App) -> PathBuf {
    let exe = install::exe_of(fleet);
    exe.parent().map(PathBuf::from).unwrap_or_default()
}

fn ask_newest(use_api: bool) -> github::Lookup {
    match fleet_app() {
        Some(fleet) => github::latest_release_of(fleet, use_api),
        None => github::Lookup {
            result: Ok(None),
            limited: None,
        },
    }
}

impl World for Real {
    fn allowed(&self) -> bool {
        !cfg!(test)
            && update::automatic_checks_allowed()
            && (!instance::is_test()
                || fleet_app().and_then(github::releases_override_of).is_some())
    }

    fn other(&self, known: &[(String, u64)]) -> Option<OtherUpdate> {
        other_update::read(known)
    }

    fn fleet(&self) -> Seen {
        let Some(fleet) = fleet_app().filter(|_| !cfg!(test)) else {
            return Seen::default();
        };
        let exe = install::exe_of(fleet);
        Seen {
            version: version_info::string(&exe.to_string_lossy(), "FileVersion"),
            process: other_app::pid_of(other_app::host_window(fleet)),
            old_exe: exe.with_file_name(fleet.file("old.exe")).exists(),
        }
    }

    fn look_up(&self, by_api: [bool; 2], tell: Tell) -> bool {
        Self::on_a_thread("wincraft-update-all-check", move || {
            let own = update::check(app().version, by_api[0]);
            let fleet = ask_newest(by_api[1]);
            tell(Event::Looked { own, fleet });
        })
    }

    fn look_up_fleet(&self, by_api: bool, tell: Tell) -> bool {
        Self::on_a_thread("wincraft-fleet-check", move || {
            tell(Event::FleetNewest(ask_newest(by_api)));
        })
    }

    fn stage(&self, release: Release, tell: Tell) -> bool {
        let Some(fleet) = fleet_app() else {
            return false;
        };
        Self::on_a_thread("wincraft-fleet-download", move || {
            let dir = fleet_dir(fleet);
            if update_stage::staged_tag_of(&dir, fleet).as_deref() == Some(&release.tag) {
                log::info!("{} {} is downloaded already", fleet.name, release.tag);
                tell(Event::Staged(Ok(())));
                return;
            }
            let local_fake = github::releases_override_of(fleet).is_some();
            let mut shown = None;
            let mut progress = |done: u64, total: Option<u64>| {
                let percent = total
                    .filter(|total| *total > 0)
                    .map(|total| (done.saturating_mul(100) / total).min(100) as u8);
                if shown != Some(percent) {
                    shown = Some(percent);
                    tell(Event::Progress(percent));
                }
                true
            };
            let result = update_stage::stage_for(
                fleet,
                &release,
                &dir,
                &update::Web,
                local_fake,
                &mut progress,
            );
            tell(Event::Staged(result));
        })
    }

    fn ask_fleet(&self) -> Result<(), String> {
        other_update::start()
    }

    fn close_fleet(&self) {
        let Some(fleet) = fleet_app() else { return };
        if other_app::shows_a_window(fleet) {
            log::info!("update all: Fleet has a window open now, so it stays");
        } else {
            quit::ask(fleet);
        }
    }

    fn tidy(&self) {
        if let Some(fleet) = fleet_app() {
            update_stage::tidy_for(fleet, &fleet_dir(fleet));
        }
    }

    fn updates_own(&self) -> bool {
        true
    }

    fn wincraft(&self) -> Option<String> {
        update_news::wincraft_app().and_then(other_app::running_version)
    }

    fn tell_wincraft(&self) -> bool {
        update_news::wincraft_app().is_some_and(step_back::tell_news)
    }

    fn wincraft_says_it(&self) -> bool {
        update_news::wincraft_app().is_some_and(step_back::update_all_says_it)
    }
}

#[cfg(test)]
thread_local! {
    /// The texts of the balloons about updates, in a unit test.
    pub(super) static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// "Update all" and the notice for both apps, in the host.
pub(super) struct All {
    pub(super) world: Box<dyn World>,
    run: Option<Run>,
    ending: Option<Ending>,
    /// Fleet's newer release while a run goes on.
    release: Option<Release>,
    pub(super) news: FleetNews,
}

impl Default for All {
    fn default() -> Self {
        Self {
            world: Box::new(Real),
            run: None,
            ending: None,
            release: None,
            news: FleetNews::default(),
        }
    }
}

impl All {
    /// A run goes on, from Enter to its notice.
    pub(super) fn on(&self) -> bool {
        self.run.is_some() || self.ending.is_some()
    }

    /// WinCraft's own update runs as the last part of a run.
    fn own_turn(&self) -> bool {
        self.run.as_ref().is_some_and(Run::own_turn)
    }

    /// Another update asked for now has to wait for the run.
    pub(super) fn holds_updates(&self) -> bool {
        self.on() && !self.own_turn()
    }
}

/// Windows had no thread left for a check or a download.
const NOT_STARTED: &str = "this PC is too busy now. Try again later.";

/// Why GitHub gave no answer, as the rest of a sentence.
fn no_answer(err: &CheckError) -> String {
    match err {
        CheckError::Offline(_) => "GitHub could not be reached. Is the PC online?".to_string(),
        CheckError::Limited { wait } => format!(
            "GitHub is limiting update checks for now. Try again in {} minutes.",
            release_lookup::minutes(*wait)
        ),
        CheckError::Other(_) => "GitHub did not say what is new. Try again later.".to_string(),
    }
}

impl Host {
    fn job_path(&self) -> PathBuf {
        let name = format!("{}.json", instance::name("update-all"));
        self.plugins.data.join(name)
    }

    /// Why "Update all" cannot run here; it is not in the palette then.
    pub(super) fn update_all_blocked(&self) -> Option<String> {
        if let Some(reason) = &self.updates.blocked {
            return Some(format!("This WinCraft cannot update itself: {reason}"));
        }
        self.other_update
            .is_none()
            .then(|| "Fleet is not installed on this PC".to_string())
    }

    /// What is known to be new now, as an agent's dry run reads it: the
    /// app's id, the version it has and the one it gets, in their order.
    pub(super) fn update_all_plan(&self) -> Vec<(&'static str, String, String)> {
        let plain = update_notice::plain_version;
        let fleet = self.other_update.as_ref().and_then(|other| {
            let new = other.newer.as_ref()?;
            Some(("fleet", other.installed.clone(), plain(&new.tag)))
        });
        let own = self
            .known_release()
            .map(|new| (app().id, app().version.to_string(), plain(&new.tag)));
        fleet.into_iter().chain(own).collect()
    }

    pub(super) fn tell_all(&self) -> Tell {
        let (tx, hwnd) = (self.updates.tx.clone(), self.hwnd as isize);
        Box::new(move |event| {
            if tx.send(UpdateEvent::All(event)).is_ok() {
                unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
            }
        })
    }

    /// The palette's "Update all" and a click on the notice for both apps:
    /// choosing it is the consent for both.
    pub(super) fn update_all_asked(&mut self) {
        if self.all.on() || self.updates.busy {
            log::info!("update all: an update is already running");
            return;
        }
        self.look_at_the_other_update();
        if let Some(reason) = self.update_all_blocked() {
            self.update_notice(&reason, BalloonClick::About);
            return;
        }
        if !self.all.world.allowed() {
            log::info!("test instance: update all skipped");
            return;
        }
        let now = update::now_secs();
        let fleet = self.all.world.fleet();
        log::info!(
            "update all: WinCraft {}, Fleet {}, which {}",
            app().version,
            fleet.version.as_deref().unwrap_or("of no version"),
            if fleet.process != 0 {
                "runs"
            } else {
                "does not run"
            }
        );
        let by_api = [self.api_for_the_user(now), self.api_for_the_user(now)];
        self.all.run = Some(Run::new(now, app().version, &fleet));
        self.updates.reopen = None;
        self.updates.panel = true;
        self.progress(Stage::CheckingBoth { other: "Fleet" });
        self.updates.last_try = now;
        if !self.all.world.look_up(by_api, self.tell_all()) {
            let failed = || Newest::Failed(NOT_STARTED.to_string());
            self.all_goes_on(|run, _, _| run.looked(failed(), failed(), None));
        }
    }

    /// Whether a question the user asked goes through GitHub's API, counted
    /// in the hour's budget.
    fn api_for_the_user(&mut self, now: u64) -> bool {
        let use_api = self.updates.ask_by(true, now) == Some(true);
        if use_api {
            self.updates.api_budget.spend(now);
        }
        use_api
    }

    pub(super) fn all_event(&mut self, event: Event) {
        match event {
            Event::Looked { own, fleet } => self.all_looked(own, fleet),
            Event::Progress(percent) => self.all_progress(percent),
            Event::Staged(result) => {
                let result = result.map_err(|err| {
                    log::warn!("update all: Fleet's download failed: {err}");
                    // The panel's words are about this app.
                    in_sentence(&update_notice::plain_reason(&err)).replace(app().name, "Fleet")
                });
                self.all_goes_on(|run, _, _| run.staged(result));
            }
            Event::FleetNewest(lookup) => self.fleet_newest(lookup),
        }
    }

    fn all_looked(&mut self, own: update::Asked, fleet: github::Lookup) {
        let now = update::now_secs();
        self.updates.learn_limit(own.limited.or(fleet.limited), now);
        let own_newest = match &own.result {
            Ok(Checked::Newer(release)) => {
                Newest::Newer(update_notice::plain_version(&release.tag))
            }
            Ok(_) => Newest::UpToDate,
            Err(err) => Newest::Failed(no_answer(err)),
        };
        // The run says what comes of it, not a notice of the check.
        let _ = self
            .updates
            .checked(own.result, &mut self.config.updates, now);
        let installed = self.all.run.as_ref().map(|run| run.job.fleet.from.clone());
        let installed = installed.unwrap_or_default();
        self.all.release = None;
        let fleet_newest = match fleet.result {
            Ok(Some(release)) if github::is_newer(&release.tag, &installed) => {
                let version = update_notice::plain_version(&release.tag);
                self.all.news.found(&release.tag, now);
                self.all.release = Some(release);
                Newest::Newer(version)
            }
            Ok(_) => Newest::UpToDate,
            Err(err) => Newest::Failed(no_answer(&err)),
        };
        self.look_at_the_other_update();
        self.save_config();
        self.all_goes_on(|run, fleet, _| {
            let cannot = other_update::runs_first(&run.job.fleet.from, fleet.process != 0);
            run.looked(own_newest, fleet_newest, cannot)
        });
    }

    fn all_progress(&mut self, percent: Option<u8>) {
        let Some(run) = &self.all.run else { return };
        self.progress(Stage::DownloadingOther {
            name: "Fleet",
            version: run.job.fleet.to.clone(),
            percent,
        });
    }

    /// Tells the run what happened and does what it says comes next.
    fn all_goes_on(&mut self, step: impl FnOnce(&mut Run, &Seen, u64) -> Act) {
        let (fleet, now) = (self.all.world.fleet(), update::now_secs());
        let Some(run) = self.all.run.as_mut() else {
            return;
        };
        let act = step(run, &fleet, now);
        self.all_does(act);
    }

    fn all_does(&mut self, act: Act) {
        match act {
            Act::Nothing => {}
            Act::Stage => {
                self.all_progress(None);
                let release = self.all.release.clone();
                if !release.is_some_and(|new| self.all.world.stage(new, self.tell_all())) {
                    let failed = Err(NOT_STARTED.to_string());
                    self.all_goes_on(|run, _, _| run.staged(failed));
                }
            }
            Act::AskFleet => {
                // Fleet's own panel shows the rest of its update.
                self.end_progress();
                let asked = self.all.world.ask_fleet();
                self.look_later();
                self.all_goes_on(|run, fleet, now| run.asked(asked, fleet, now));
            }
            Act::UpdateOwn => {
                let Some(run) = &self.all.run else { return };
                let job = Job {
                    started: update::now_secs(),
                    ..run.job.clone()
                };
                if let Err(err) = job.save(&self.job_path()) {
                    log::warn!("update all: its end will not be said: {err}");
                }
                if self.all.world.updates_own() {
                    self.update_now();
                }
            }
            Act::End(own) => self.all_ends(own),
        }
    }

    fn look_later(&self) {
        if !self.hwnd.is_null() {
            unsafe { SetTimer(self.hwnd, ALL_TIMER, LOOK_EVERY_MS, None) };
        }
    }

    /// WinCraft's own update ended without a restart. False when it was not
    /// part of a run.
    pub(super) fn own_part_ended(&mut self, own: End) -> bool {
        if !self.all.own_turn() {
            return false;
        }
        self.all_ends(own);
        true
    }

    /// The same for an update that failed, with the panel's reason.
    pub(super) fn own_part_failed(&mut self, reason: &str) -> bool {
        self.own_part_ended(End::Failed(in_sentence(reason)))
    }

    fn all_ends(&mut self, own: End) {
        self.end_progress();
        if let Some(run) = self.all.run.take() {
            self.forget_job();
            self.all.ending = Some(Ending::new(run.job, own, update::now_secs()));
            self.look_later();
            self.all_tick();
        }
    }

    /// A start of WinCraft: ends the run that restarted it. True when one
    /// did, so the usual notices of an update stay away.
    pub(super) fn all_after_a_start(&mut self, flags: &StartupFlags) -> bool {
        if fleet_app().is_none() {
            return false;
        }
        if self.updates.blocked.is_none() {
            self.all.world.tidy();
        }
        let path = self.job_path();
        if !path.exists() {
            return false;
        }
        let started = match (&flags.updated_from, &flags.update_failed) {
            (Some(_), _) => Started::Updated,
            (None, Some(to)) => Started::WentBack(to),
            (None, None) => Started::Plain,
        };
        let now = update::now_secs();
        self.all.ending = Ending::after_a_start(Job::load(&path), started, app().version, now);
        if self.all.ending.is_none() {
            log::info!("update all: a run that is over left its file; it is deleted");
            self.forget_job();
            return false;
        }
        log::info!("update all: WinCraft's part is over; waits until Fleet stays as it is");
        self.look_later();
        true
    }

    fn forget_job(&self) {
        let path = self.job_path();
        if path.exists() {
            if let Err(err) = std::fs::remove_file(&path) {
                log::warn!("{} was not deleted: {err}", path.display());
            }
        }
    }

    /// The timer of a run.
    pub(super) fn all_tick(&mut self) {
        if self.all.run.as_ref().is_some_and(Run::looks_at_fleet) {
            self.all_goes_on(|run, fleet, now| run.tick(fleet, now));
        }
        let (seen, now) = (self.all.world.fleet(), update::now_secs());
        if let Some(mut ending) = self.all.ending.take() {
            match ending.fleet(&seen, now) {
                Some(fleet) => self.all_said(&ending, &fleet),
                None => self.all.ending = Some(ending),
            }
        }
        if !self.all.on() && !self.hwnd.is_null() {
            unsafe { KillTimer(self.hwnd, ALL_TIMER) };
        }
    }

    /// The run is over: the one notice, and Fleet closes again when it did
    /// not run before.
    fn all_said(&mut self, ending: &Ending, fleet: &End) {
        self.update_notice(&end_words(&ending.own, fleet), BalloonClick::About);
        self.forget_job();
        if ending.job.closes_fleet() {
            log::info!("update all: Fleet did not run before, so it closes again");
            self.all.world.close_fleet();
        }
        self.all.news.handled();
        self.look_at_the_other_update();
        self.publish();
    }
}
