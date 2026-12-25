use super::*;
use crate::core::app::app;
use crate::core::update_news;
use crate::core::update_notice::Stage;
use crate::store::release_lookup::{self, CheckError};

pub(super) enum UpdateEvent {
    Checked(update::Asked),
    /// Percent downloaded, when the server said how much there is.
    Progress(Option<u8>),
    Downloaded(Result<std::path::PathBuf, String>),
    /// The release notes of the installed version, fetched after an update.
    InstalledNotes(String),
    /// A download ahead of this release tag ended.
    Staged(String, Result<(), String>),
    /// The download is complete; its checksum is being checked.
    Verifying,
    /// The install of the other app ended; the error is for the user.
    OtherInstalled(Result<(), String>),
    /// "Update all", or the notice for both apps.
    All(super::update_all::Event),
}

/// The download's network, telling the host when the file is complete and
/// the checksum check begins.
struct Announced<'a> {
    web: &'a dyn update::Fetch,
    complete: &'a dyn Fn(),
}

impl update::Fetch for Announced<'_> {
    fn text(&self, url: &str) -> Result<String, String> {
        self.web.text(url)
    }

    fn to_file(
        &self,
        url: &str,
        dest: &std::path::Path,
        progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
    ) -> Result<(), String> {
        let result = self.web.to_file(url, dest, progress);
        if result.is_ok() {
            (self.complete)();
        }
        result
    }
}

pub(super) struct Updates {
    pub(super) checking: bool,
    /// The check running now was asked for in About, so its failure is
    /// shown; an automatic check stays silent when offline.
    pub(super) manual: bool,
    /// When the last check started, in unix seconds; 0 before the first.
    pub(super) last_try: u64,
    pub(super) status: UpdateStatus,
    pub(super) newer: Option<Release>,
    /// Downloading or swapping; a second Update now waits for it.
    pub(super) busy: bool,
    /// A download ahead runs on its own thread.
    pub(super) staging: bool,
    /// The release tag downloaded ahead and kept, when there is one.
    pub(super) staged: Option<String>,
    /// Where a download ahead is kept: the installed copy's own folder, set
    /// at start only in a copy that can update itself. None in every other
    /// copy and in the tests, so they never touch a real install folder.
    pub(super) stage_dir: Option<std::path::PathBuf>,
    /// About's Cancel was clicked: the download stops and its file is deleted.
    pub(super) cancel: Arc<AtomicBool>,
    /// Why this copy cannot update itself, worked out once at start.
    pub(super) blocked: Option<String>,
    /// `--show-update-available`: the views show the sample release as if
    /// this copy could install it, so the palette pins its row. `blocked`
    /// still stops every real update.
    pub(super) scene_unblocked: bool,
    /// `--show-update-progress`: the update panel shows in a test instance.
    pub(super) scene_panel: bool,
    /// What went wrong with the update a rollback came back from.
    pub(super) failed: Option<String>,
    /// The version that started this one and waits to hear it is healthy.
    pub(super) healthy_pending: Option<String>,
    /// Update as soon as the check finds a newer release: About's Update
    /// now, the palette's "Update WinCraft" or a test scene's `--update-now`.
    pub(super) auto_update: bool,
    /// The palette's "Update WinCraft" started this check, so its answer is
    /// said in a notice whatever it is.
    pub(super) report: bool,
    /// What About shows under "What's new": the notes of this version.
    pub(super) installed_notes: Option<String>,
    /// Where the user started the update that is under way, for the next
    /// start to open again. None for the tray menu and for unattended ones.
    pub(super) reopen: Option<update::Reopen>,
    /// The user started the update under way, so its panel shows each step.
    pub(super) panel: bool,
    /// GitHub's API requests in the last hour, kept to six.
    pub(super) api_budget: update_timing::ApiBudget,
    /// GitHub's API said it is limiting requests: until then, in unix
    /// seconds, checks ask the releases page instead.
    pub(super) api_paused_until: u64,
    /// The releases page did not answer either: automatic checks wait
    /// until then.
    pub(super) checks_paused_until: u64,
    pub(super) tx: Sender<UpdateEvent>,
    pub(super) rx: Receiver<UpdateEvent>,
}

impl Default for Updates {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            checking: false,
            manual: false,
            last_try: 0,
            status: UpdateStatus::Idle,
            newer: None,
            busy: false,
            staging: false,
            staged: None,
            stage_dir: None,
            cancel: Arc::new(AtomicBool::new(false)),
            blocked: None,
            scene_unblocked: false,
            scene_panel: false,
            failed: None,
            healthy_pending: None,
            auto_update: false,
            report: false,
            installed_notes: None,
            reopen: None,
            panel: false,
            api_budget: update_timing::ApiBudget::default(),
            api_paused_until: 0,
            checks_paused_until: 0,
            tx,
            rx,
        }
    }
}

/// What the host does after an update check, decided by `Updates::checked`.
#[derive(Debug, Default, PartialEq)]
pub(super) struct AfterCheck {
    /// GitHub answered; the config remembers when, and what it said.
    pub(super) answered: bool,
    /// The balloon that says a newer version is there, once per new tag.
    pub(super) notice: Option<String>,
    /// That balloon is about this new tag, and not an answer to the user.
    pub(super) announces: Option<String>,
    /// A click on that balloon installs it.
    pub(super) click_updates: bool,
    /// Read this version's notes again: the newest release is this one.
    pub(super) reload_notes: bool,
    /// Install the newer version now: Update now started this check.
    pub(super) update_now: bool,
}

impl Updates {
    pub(super) fn checked(
        &mut self,
        result: Result<Checked, CheckError>,
        config: &mut UpdateConfig,
        now: u64,
    ) -> AfterCheck {
        self.checking = false;
        let manual = std::mem::take(&mut self.manual);
        let auto_update = std::mem::take(&mut self.auto_update);
        let report = std::mem::take(&mut self.report);
        let mut after = AfterCheck::default();
        let checked = match result {
            Ok(checked) => checked,
            Err(err) => {
                log::info!("update check failed: {err}");
                if let CheckError::Limited { wait } = &err {
                    let until = now + wait.unwrap_or(60 * 60);
                    self.api_paused_until = self.api_paused_until.max(until);
                    self.checks_paused_until = self.checks_paused_until.max(until);
                    log::info!(
                        "automatic update checks wait {} minutes for GitHub's limit",
                        release_lookup::minutes(Some(self.checks_paused_until - now))
                    );
                }
                let text = self.failure_text(&err, now);
                if manual {
                    self.status = match &err {
                        CheckError::Offline(_) => UpdateStatus::Offline,
                        _ => UpdateStatus::CheckFailed(text.clone()),
                    };
                }
                if report {
                    after.notice = Some(text);
                }
                return after;
            }
        };
        after.answered = true;
        config.last_check = now;
        match checked {
            Checked::NoRelease => {
                log::info!("update check: no release is published yet");
                self.status = UpdateStatus::NoRelease;
                self.newer = None;
                if report {
                    after.notice = Some(
                        app()
                            .words("No WinCraft release is published yet")
                            .into_owned(),
                    );
                }
            }
            Checked::UpToDate(tag) => {
                log::info!("update check: {tag} is the newest release, nothing to update");
                self.status = UpdateStatus::UpToDate;
                self.newer = None;
                // The check keeps the notes when the newest release is this one.
                after.reload_notes = true;
                config.latest = tag;
                if report {
                    after.notice = Some(format!(
                        "{app} is up to date ({})",
                        app().version,
                        app = app().name
                    ));
                }
            }
            Checked::Newer(release) => {
                log::info!("update check: {} is available", release.tag);
                self.status = UpdateStatus::Idle;
                if config.latest != release.tag {
                    after.click_updates = self.blocked.is_none();
                    after.notice = Some(update_news::one(
                        app().name,
                        &release.tag,
                        after.click_updates,
                    ));
                    after.announces = Some(release.tag.clone());
                    config.latest = release.tag.clone();
                }
                if report && auto_update {
                    after.click_updates = false;
                    after.announces = None;
                    after.notice = Some(format!(
                        "Updating {app} to {}. It restarts when the new version is in place.",
                        release.tag.trim_start_matches(['v', 'V']),
                        app = app().name
                    ));
                }
                self.newer = Some(release);
                after.update_now = auto_update;
            }
        }
        after
    }

    /// What the user reads when a check failed: the true reason, in plain
    /// words.
    pub(super) fn failure_text(&self, err: &CheckError, now: u64) -> String {
        match err {
            CheckError::Limited { .. } => format!(
                "GitHub is limiting update checks for now. {app} tries again in {} minutes.",
                release_lookup::minutes(Some(self.checks_paused_until.saturating_sub(now))),
                app = app().name
            ),
            CheckError::Offline(_) => app()
                .words("WinCraft could not reach GitHub. Is the PC online?")
                .into_owned(),
            CheckError::Other(reason) => {
                format!(
                    "{app} could not check for updates: {reason}",
                    app = app().name
                )
            }
        }
    }

    /// The API said it is limiting requests: checks ask the releases page
    /// until it lifts.
    pub(super) fn learn_limit(&mut self, limited: Option<Option<u64>>, now: u64) {
        if let Some(wait) = limited {
            let until = now + wait.unwrap_or(60 * 60);
            self.api_paused_until = self.api_paused_until.max(until);
            log::info!(
                "GitHub's API is paused for {app} for {} minutes; checks ask the releases page",
                release_lookup::minutes(Some(until - now)),
                app = app().name
            );
        }
    }

    /// How a check asks GitHub now: Some(true) through the API, Some(false)
    /// through the releases page only, None not at all. The API is skipped
    /// while GitHub limits it and once the hour's budget is spent; an
    /// automatic check then waits, one the user asked for asks the page.
    pub(super) fn ask_by(&mut self, asked_by_user: bool, now: u64) -> Option<bool> {
        if !asked_by_user && now < self.checks_paused_until {
            return None;
        }
        if now < self.api_paused_until {
            return Some(false);
        }
        if self.api_budget.allows(now, asked_by_user) {
            return Some(true);
        }
        asked_by_user.then_some(false)
    }

    /// The version waiting to hear that this one is healthy, taken so it
    /// hears once, and whether the old version's files go afterwards: not
    /// when quitting, nor from a copy that cannot update itself.
    pub(super) fn healthy_report(&mut self, quitting: bool) -> Option<(String, bool)> {
        let from = self.healthy_pending.take()?;
        Some((from, !quitting && self.blocked.is_none()))
    }
}

/// The tag to install without asking GitHub, when one newer than
/// `current` is known: the newest of the last check's, the one downloaded
/// ahead and the one GitHub named before. None means a check comes first.
pub(super) fn known_tag(
    newer: Option<&str>,
    staged: Option<&str>,
    latest: &str,
    current: &str,
) -> Option<String> {
    [newer, staged, Some(latest)]
        .into_iter()
        .flatten()
        .filter(|tag| github::is_newer(tag, current))
        .reduce(|best, tag| {
            if github::is_newer(tag, best) {
                tag
            } else {
                best
            }
        })
        .map(str::to_string)
}

impl Host {
    pub(super) fn update_view(&self) -> UpdateView {
        let tag = self
            .updates
            .newer
            .as_ref()
            .map(|release| release.tag.as_str());
        UpdateView {
            check_daily: self.config.updates.check_daily,
            download_ahead: self.config.updates.download_ahead,
            downloaded: tag.is_some() && self.updates.staged.as_deref() == tag,
            hidden: tag.is_some_and(|tag| {
                super::view::update_hidden(tag, &self.config.updates.hidden_version)
            }),
            status: self.updates.status.clone(),
            last_check: self.config.updates.last_check,
            available: self.updates.newer.as_ref().map(|release| NewRelease {
                tag: release.tag.clone(),
                notes: release.notes.clone(),
                page: release.page.clone(),
            }),
            blocked: self
                .updates
                .blocked
                .clone()
                .filter(|_| !self.updates.scene_unblocked),
            failed: self.updates.failed.clone(),
            installed_notes: self.updates.installed_notes.clone(),
        }
    }

    /// What this start means for updates: whether this copy may update
    /// itself, whether an update started it, whether a rollback did.
    pub(super) fn start_updates(&mut self, flags: &StartupFlags) {
        let exe = std::env::current_exe().unwrap_or_default();
        self.updates.blocked = update::blocked(&exe, update::current_package().as_deref());
        if let Some(reason) = &self.updates.blocked {
            log::info!("updates: {reason}");
        }
        let mut by_all = self.all_after_a_start(flags);
        let by_update = flags.updated_from.is_some() || flags.update_failed.is_some();
        if by_update && !by_all && self.all.world.wincraft_says_it() {
            log::info!("update notice: left to WinCraft, which runs Update all");
            by_all = true;
        }
        if let Some(from) = &flags.updated_from {
            log::info!(
                "started by the update from {from}; it hears that this version is healthy in {} seconds",
                update::HEALTHY_AFTER.as_secs()
            );
            self.updates.healthy_pending = Some(from.clone());
            if !by_all {
                if instance::is_test() {
                    log::info!("update notice: Updated to {}", app().version);
                } else {
                    self.show_updated_notice();
                }
            }
            self.fetch_installed_notes();
            unsafe {
                SetTimer(
                    self.hwnd,
                    HEALTHY_TIMER,
                    update::HEALTHY_AFTER.as_millis() as u32,
                    None,
                )
            };
        } else if self.updates.blocked.is_none() {
            update::remove_leftovers_soon(install::dir());
        }
        if self.updates.blocked.is_none() {
            let dir = install::dir();
            if self.config.updates.download_ahead {
                update_stage::tidy(&dir, app().version);
            } else {
                update_stage::remove(&dir);
            }
            self.updates.staged = update_stage::staged_tag(&dir);
            self.updates.stage_dir = Some(dir);
        }
        if let Some(to) = &flags.update_failed {
            let text = format!("Update to {to} failed, kept {}", app().version);
            log::warn!("{text}; the log above says why");
            self.updates.failed = Some(text.clone());
            if !by_all {
                self.update_notice(&text, BalloonClick::About);
            }
        }
        if flags.scene.update_notice {
            self.show_updated_notice();
        }
        if flags.scene.update_progress {
            self.updates.newer = Some(Release {
                tag: "v9.9.9".to_string(),
                notes: "A sample release: nothing is downloaded.".to_string(),
                page: github::repo_url().to_string(),
                assets: Vec::new(),
            });
            self.updates.busy = true;
            self.updates.status = UpdateStatus::Downloading(Some(42));
            self.updates.panel = true;
            self.updates.scene_panel = true;
            self.progress(Stage::Downloading {
                version: "9.9.9".to_string(),
                percent: Some(42),
            });
            self.publish();
        }
        if flags.scene.update_available {
            self.updates.newer = Some(Release {
                tag: "v9.9.9".to_string(),
                notes: "- A sample release note
- Another sample line

Nothing is downloaded."
                    .to_string(),
                page: github::repo_url().to_string(),
                assets: Vec::new(),
            });
            self.updates.scene_unblocked = true;
            self.publish();
        }
        if flags.scene.update_now {
            self.updates.auto_update = true;
            self.check_for_updates(true);
        }
        if flags.update {
            self.update_asked(None);
        }
    }

    /// The version that started this one waits for this; a clean quit
    /// before the timer counts too, since nothing crashed.
    pub(super) fn report_healthy(&mut self, quitting: bool) {
        unsafe { KillTimer(self.hwnd, HEALTHY_TIMER) };
        let Some((from, tidy)) = self.updates.healthy_report(quitting) else {
            return;
        };
        if update::report_healthy() {
            log::info!("told {from} that this version is healthy");
        } else {
            log::info!(
                "no {app} {from} was waiting to hear that this version is healthy",
                app = app().name
            );
        }
        if tidy {
            update::remove_leftovers_soon(install::dir());
        }
    }

    /// The palette's "Update WinCraft", or a start with `--update`: choosing
    /// it is the consent. It checks now and installs a newer release at once,
    /// by the same path as About's Update now; any other answer is said in a
    /// notice. `reopen` is where the user was.
    pub(super) fn update_asked(&mut self, reopen: Option<update::Reopen>) {
        if self.updates.busy || self.all.on() {
            log::info!(
                "update {app}: an update is already running",
                app = app().name
            );
            return;
        }
        if let Some(reason) = self.updates.blocked.clone() {
            let text = format!(
                "This {app} cannot update itself: {reason}",
                app = app().name
            );
            self.update_notice(&text, BalloonClick::About);
            return;
        }
        self.updates.reopen = reopen;
        if self.known_release().is_some() {
            self.update_now();
            return;
        }
        self.updates.auto_update = true;
        self.updates.report = true;
        self.updates.panel = true;
        self.progress(Stage::Checking);
        self.check_for_updates(true);
    }

    /// "Update Fleet": Fleet does it itself.
    pub(super) fn update_fleet_asked(&mut self) {
        if self.all.on() {
            log::info!("update Fleet: Update all is already running");
            return;
        }
        if let Err(reason) = crate::core::other_update::start() {
            self.update_notice(&reason, BalloonClick::Nothing);
        }
    }

    /// The release downloaded ahead, as the folder has it now: "Update all"
    /// of WinCraft puts one there for Fleet.
    fn staged_now(&self) -> Option<String> {
        match &self.updates.stage_dir {
            Some(dir) => update_stage::staged_tag(dir),
            None => self.updates.staged.clone(),
        }
    }

    /// The newest release this WinCraft already knows of, so an update can
    /// start without asking GitHub: from the last check, downloaded ahead,
    /// or named by GitHub before.
    pub(super) fn known_release(&self) -> Option<Release> {
        let newer = self.updates.newer.as_ref();
        let tag = known_tag(
            newer.map(|release| release.tag.as_str()),
            self.staged_now().as_deref(),
            &self.config.updates.latest,
            app().version,
        );
        if let Some(release) =
            newer.filter(|release| tag.as_ref().is_none_or(|tag| *tag == release.tag))
        {
            return Some(release.clone());
        }
        let tag = tag?;
        let page = release_lookup::page_url()?;
        let notes = release_lookup::kept_notes(&tag);
        Some(release_lookup::release_from_tag(
            &tag,
            &page,
            notes.as_deref(),
        ))
    }

    /// Downloads on its own thread; the swap and the restart follow in
    /// `downloaded`.
    pub(super) fn update_now(&mut self) {
        if self.updates.busy || self.all.holds_updates() {
            log::info!("an update is already running");
            return;
        }
        if let Some(reason) = self.updates.blocked.clone() {
            self.update_notice(&reason, BalloonClick::About);
            return;
        }
        let Some(release) = self.known_release() else {
            self.updates.auto_update = true;
            self.updates.panel = true;
            self.progress(Stage::Checking);
            self.check_for_updates(true);
            return;
        };
        self.updates.staged = self.staged_now();
        if self.updates.newer.as_ref() != Some(&release) {
            log::info!(
                "{} is already known, so the update starts without asking GitHub",
                release.tag
            );
            self.updates.newer = Some(release.clone());
        }
        log::info!("downloading {}", release.tag);
        let version = update_notice::plain_version(&release.tag);
        let ahead = self.updates.staged.as_deref() == Some(release.tag.as_str());
        self.updates.panel = true;
        self.progress(if ahead {
            Stage::UsingStaged { version }
        } else {
            Stage::Downloading {
                version,
                percent: None,
            }
        });
        self.updates.busy = true;
        self.updates.staged = None;
        self.updates.cancel.store(false, Ordering::Relaxed);
        self.updates.status = UpdateStatus::Downloading(None);
        self.publish();
        let cancel = Arc::clone(&self.updates.cancel);
        let tx = self.updates.tx.clone();
        let hwnd = self.hwnd as isize;
        let dir = install::dir();
        let local_fake = github::releases_override().is_some();
        let started = std::thread::Builder::new()
            .name("wincraft-update-download".to_string())
            .spawn(move || {
                let post = |event: UpdateEvent| {
                    if tx.send(event).is_ok() {
                        unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
                    }
                };
                let mut shown = None;
                let mut progress = |done: u64, total: Option<u64>| {
                    if cancel.load(Ordering::Relaxed) {
                        return false;
                    }
                    let percent = total
                        .filter(|total| *total > 0)
                        .map(|total| (done.saturating_mul(100) / total).min(100) as u8);
                    if shown != Some(percent) {
                        shown = Some(percent);
                        post(UpdateEvent::Progress(percent));
                    }
                    true
                };
                // Downloaded ahead: seconds instead of the whole download.
                if let Some(path) = update_stage::take(&dir, &release.tag) {
                    log::info!("{} was downloaded ahead and still matches", release.tag);
                    post(UpdateEvent::Downloaded(Ok(path)));
                    return;
                }
                let complete = || post(UpdateEvent::Verifying);
                let web = Announced {
                    web: &update::Web,
                    complete: &complete,
                };
                let result = update::download(&release, &dir, &web, local_fake, &mut progress);
                post(UpdateEvent::Downloaded(result));
            });
        if let Err(err) = started {
            log::warn!("could not start the download: {err}");
            self.updates.busy = false;
            self.updates.status =
                UpdateStatus::Error(format!("Could not start the download: {err}"));
            self.update_failed("The download could not start.".to_string());
        }
    }

    pub(super) fn downloaded(&mut self, result: Result<std::path::PathBuf, String>) {
        let tag = self
            .updates
            .newer
            .as_ref()
            .map(|release| release.tag.clone())
            .unwrap_or_default();
        // A click on Cancel that came too late to stop the download still
        // stops the update: the file is deleted and the old version stays.
        if self.updates.cancel.swap(false, Ordering::Relaxed) {
            if let Ok(path) = &result {
                let _ = std::fs::remove_file(path);
            }
            log::info!("the download of {tag} was cancelled; the old version stays");
            self.updates.busy = false;
            self.updates.reopen = None;
            self.updates.status = UpdateStatus::Idle;
            self.end_progress();
            self.own_part_ended(crate::core::update_all::End::Cancelled);
            return;
        }
        if let Err(err) = result {
            log::warn!("the update to {tag} was not installed: {err}");
            self.updates.busy = false;
            self.updates.reopen = None;
            self.update_failed(update_notice::plain_reason(&err));
            self.updates.status = UpdateStatus::Error(err);
            return;
        }
        log::info!("{tag} is downloaded and matches its checksum");
        if let Some(release) = &self.updates.newer {
            release_notes::store(&release.tag, &release.notes);
        }
        self.updates.status = UpdateStatus::Installing;
        self.progress(Stage::Restarting {
            version: update_notice::plain_version(&tag),
        });
        self.publish();
        let dir = install::dir();
        if let Err(err) = update::swap_in(&dir, &mut update::Disk) {
            log::error!("could not put {tag} in place: {err}");
            self.updates.busy = false;
            self.updates.reopen = None;
            self.update_failed(update_notice::plain_reason(
                "could not put the new version in place",
            ));
            self.updates.status =
                UpdateStatus::Error(format!("Could not put the new version in place: {err}"));
            return;
        }
        if let Some(stage) = &self.updates.stage_dir {
            update_stage::remove(stage);
        }
        log::info!(
            "{tag} is in place; {app} closes and starts it",
            app = app().name
        );
        update::hand_over_at_exit(Handover {
            dir,
            from: app().version.to_string(),
            to: tag,
            reopen: self.updates.reopen.take(),
            window: self.only_slot().and_then(|slot| slot.plugin.shown_now()),
        });
        // "Restarting WinCraft…" stays until the new version starts.
        unsafe { KillTimer(self.hwnd, NOTICE_TIMER) };
        if let Some(panel) = self.update_notice.take() {
            panel.keep_after_exit();
        }
        self.shutdown();
    }

    /// On its own thread: GitHub can take seconds to answer, or never.
    pub(super) fn check_for_updates(&mut self, manual: bool) {
        if self.updates.busy || self.all.holds_updates() {
            return;
        }
        if manual {
            self.updates.manual = true;
            self.updates.status = UpdateStatus::Checking;
            self.publish();
        }
        if self.updates.checking {
            return;
        }
        let now = update::now_secs();
        let asked_by_user = self.updates.manual;
        let Some(use_api) = self.updates.ask_by(asked_by_user, now) else {
            log::info!(
                "update check skipped: GitHub's limit, or the {} automatic API requests an hour are spent",
                update_timing::AUTOMATIC_API_CALLS
            );
            return;
        };
        if use_api {
            self.updates.api_budget.spend(now);
        }
        self.updates.checking = true;
        self.updates.last_try = now;
        let tx = self.updates.tx.clone();
        let hwnd = self.hwnd as isize;
        let started = std::thread::Builder::new()
            .name("wincraft-update-check".to_string())
            .spawn(move || {
                let asked = update::check(app().version, use_api);
                if tx.send(UpdateEvent::Checked(asked)).is_ok() {
                    unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
                }
            });
        if let Err(err) = started {
            log::warn!("could not start the update check: {err}");
            self.updates.checking = false;
        }
    }

    /// What the other app's own check found, for "Update Fleet".
    pub(super) fn look_at_the_other_update(&mut self) {
        let now = self.all.world.other(&self.known_of_fleet());
        if now != self.other_update {
            self.other_update = now;
            self.publish();
        }
    }

    pub(super) fn open_or_install_fleet(&mut self) {
        let (tx, hwnd) = (self.updates.tx.clone(), self.hwnd as isize);
        let said = other_install::start(move |result| {
            if tx.send(UpdateEvent::OtherInstalled(result)).is_ok() {
                unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
            }
        });
        if let Some(text) = said {
            self.update_notice(&text, BalloonClick::Nothing);
        }
    }

    /// The hourly timer: asks GitHub each time it comes round.
    pub(super) fn timed_check(&mut self) {
        self.look_at_the_other_update();
        unsafe { SetTimer(self.hwnd, UPDATE_TIMER, CHECK_TIMER_MS, None) };
        self.automatic_check(update_timing::Trigger::Timer);
    }

    /// The PC woke from sleep: a check follows once the network is back.
    pub(super) fn woke(&mut self) {
        if update::automatic_checks_allowed() {
            let delay = update_timing::WAKE_DELAY.as_millis() as u32;
            unsafe { SetTimer(self.hwnd, WAKE_TIMER, delay, None) };
        }
    }

    pub(super) fn wake_check(&mut self) {
        unsafe { KillTimer(self.hwnd, WAKE_TIMER) };
        self.automatic_check(update_timing::Trigger::Wake);
    }

    /// A check nobody clicked for, when the rules in `update_timing` say it
    /// is due. A test instance asks only a fake releases API.
    pub(super) fn automatic_check(&mut self, trigger: update_timing::Trigger) {
        if !update::automatic_checks_allowed() {
            return;
        }
        let last = self.updates.last_try.max(self.config.updates.last_check);
        let due = update_timing::due(
            trigger,
            update::now_secs(),
            last,
            self.config.updates.check_daily,
            self.updates.checking || self.updates.busy || self.all.on(),
        );
        if due {
            log::info!("update check ({trigger:?})");
            self.check_for_updates(false);
        }
    }

    /// The panel that says the update worked. A click opens About.
    pub(super) fn show_updated_notice(&mut self) {
        let version = app().version;
        log::info!("update notice: Updated to {version}");
        self.close_update_notice();
        match UpdateNotice::show(version, self.hwnd, WM_APP_NOTICE_CLICK) {
            Ok(notice) => {
                self.update_notice = Some(notice);
                unsafe { SetTimer(self.hwnd, NOTICE_TIMER, update_notice::TICK_MS, None) };
            }
            Err(err) => log::warn!("could not show the update notice: {err}"),
        }
    }

    pub(super) fn notice_tick(&mut self) {
        let showing = self.update_notice.as_mut().is_some_and(UpdateNotice::tick);
        if !showing {
            self.close_update_notice();
        }
    }

    pub(super) fn close_update_notice(&mut self) {
        unsafe { KillTimer(self.hwnd, NOTICE_TIMER) };
        if let Some(mut notice) = self.update_notice.take() {
            notice.close();
        }
    }

    /// The notes of the version that just started, for About: from the file
    /// the update kept, else from GitHub on a thread of its own.
    pub(super) fn fetch_installed_notes(&mut self) {
        let version = app().version;
        self.updates.installed_notes = release_notes::load(version);
        if self.updates.installed_notes.is_some() || !update::automatic_checks_allowed() {
            return;
        }
        let now = update::now_secs();
        if self.updates.ask_by(false, now) != Some(true) {
            log::info!("the release notes of v{version} wait: GitHub's API is not asked now");
            return;
        }
        self.updates.api_budget.spend(now);
        let tx = self.updates.tx.clone();
        let hwnd = self.hwnd as isize;
        let started = std::thread::Builder::new()
            .name("wincraft-release-notes".to_string())
            .spawn(
                move || match github::release_by_tag(&format!("v{version}")) {
                    Ok(Some(release)) => {
                        release_notes::store(&release.tag, &release.notes);
                        if !release.notes.trim().is_empty()
                            && tx.send(UpdateEvent::InstalledNotes(release.notes)).is_ok()
                        {
                            unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
                        }
                    }
                    Ok(None) => log::info!("no release notes are published for v{version}"),
                    Err(err) => {
                        log::info!("the release notes of v{version} could not be fetched: {err}")
                    }
                },
            );
        if let Err(err) = started {
            log::warn!("could not start the release notes fetch: {err}");
        }
    }

    /// The update panel moves to `stage`. Only for an update the user
    /// started; a test instance and the tests only log it, except in a
    /// screenshot scene.
    pub(super) fn progress(&mut self, stage: Stage) {
        if !self.updates.panel {
            return;
        }
        let running = self.update_notice.as_ref().filter(|panel| panel.running());
        let new_step = !running.is_some_and(|panel| panel.at(&stage));
        if new_step {
            log::info!(
                "update panel: {}",
                update_notice::stage_content(&stage, 0).lines.join(" / ")
            );
        }
        if self.hwnd.is_null() || (instance::is_test() && !self.updates.scene_panel) {
            return;
        }
        if let Some(panel) = self.update_notice.as_mut().filter(|panel| panel.running()) {
            panel.set_stage(stage);
            return;
        }
        self.close_update_notice();
        match UpdateNotice::show_stage(stage, self.hwnd, WM_APP_NOTICE_CLICK) {
            Ok(panel) => {
                self.update_notice = Some(panel);
                unsafe { SetTimer(self.hwnd, NOTICE_TIMER, update_notice::TICK_MS, None) };
            }
            Err(err) => log::warn!("could not show the update panel: {err}"),
        }
    }

    /// The update stopped: the panel says why and that this version stays,
    /// then fades.
    pub(super) fn update_failed(&mut self, reason: String) {
        if self.own_part_failed(&reason) {
            return;
        }
        self.progress(Stage::Failed {
            reason,
            kept: app().version.to_string(),
        });
        self.updates.panel = false;
    }

    /// The update ended without a failure to show: the panel goes.
    pub(super) fn end_progress(&mut self) {
        if std::mem::take(&mut self.updates.panel)
            && self
                .update_notice
                .as_ref()
                .is_some_and(UpdateNotice::running)
        {
            self.close_update_notice();
        }
    }

    /// A balloon about updates. A test instance only logs it: a fake
    /// release must never put a notice on the user's screen.
    pub(super) fn update_notice(&mut self, text: &str, click: BalloonClick) {
        log::info!("update notice: {text}");
        #[cfg(test)]
        super::update_all::SAID.with_borrow_mut(|said| said.push(text.to_string()));
        if !instance::is_test() {
            self.balloon_click = click;
            self.balloon(app().name, text);
        }
    }

    pub(super) fn update_events(&mut self) {
        while let Ok(event) = self.updates.rx.try_recv() {
            match event {
                UpdateEvent::Checked(asked) => {
                    self.updates.learn_limit(asked.limited, update::now_secs());
                    self.checked(asked.result);
                }
                UpdateEvent::Progress(percent) => {
                    if self.updates.busy {
                        self.updates.status = UpdateStatus::Downloading(percent);
                        if let Some(release) = &self.updates.newer {
                            let version = update_notice::plain_version(&release.tag);
                            self.progress(Stage::Downloading { version, percent });
                        }
                    }
                }
                UpdateEvent::Verifying => {
                    if self.updates.busy {
                        self.updates.status = UpdateStatus::Downloading(Some(100));
                        if let Some(release) = &self.updates.newer {
                            let version = update_notice::plain_version(&release.tag);
                            self.progress(Stage::Verifying { version });
                        }
                    }
                }
                UpdateEvent::Downloaded(result) => self.downloaded(result),
                UpdateEvent::All(event) => self.all_event(event),
                UpdateEvent::InstalledNotes(notes) => self.updates.installed_notes = Some(notes),
                UpdateEvent::Staged(tag, result) => self.staged(tag, result),
                UpdateEvent::OtherInstalled(result) => {
                    self.look_at_the_other_update();
                    if let Err(reason) = result {
                        self.update_notice(&reason, BalloonClick::Nothing);
                    }
                }
            }
        }
        self.publish();
    }

    pub(super) fn checked(&mut self, result: Result<Checked, CheckError>) {
        let now = update::now_secs();
        let failed = result.as_ref().err().cloned();
        let mut after = self.updates.checked(result, &mut self.config.updates, now);
        if self.all.on() {
            // A check from before "Update all", which asked GitHub itself.
            after.notice = None;
            after.update_now = false;
        } else if self.updates.panel && !after.update_now {
            match failed {
                // The panel says it; a balloon too would say it twice.
                Some(err) => {
                    after.notice = None;
                    let reason = self.updates.failure_text(&err, now);
                    self.update_failed(reason);
                }
                None => self.end_progress(),
            }
        } else if self.updates.panel {
            // The panel shows the download from here.
            after.notice = None;
        }
        if after.reload_notes {
            self.updates.installed_notes = release_notes::load(app().version);
        }
        let shared = after.notice.is_some()
            && !after.update_now
            && after
                .announces
                .as_deref()
                .is_some_and(|tag| self.shares_news(tag));
        if let Some(text) = after.notice.filter(|_| !shared) {
            let click = if after.click_updates {
                BalloonClick::Update
            } else {
                BalloonClick::About
            };
            self.update_notice(&text, click);
        }
        if !after.update_now && !self.updates.busy {
            self.updates.reopen = None;
        }
        if after.update_now {
            self.update_now();
        } else if self.updates.newer.is_some() {
            self.stage_ahead();
        }
        if after.answered {
            self.save_config();
        }
        self.news_after_a_check();
    }

    /// Downloads the newer release ahead, on its own thread, when About's
    /// "Download updates ahead" is on. Never on a metered connection, never
    /// in a test instance without a fake releases API, and never installed
    /// from here: Update now still waits for the user.
    pub(super) fn stage_ahead(&mut self) {
        if self.all.on() {
            return;
        }
        let (Some(release), Some(dir)) =
            (self.updates.newer.clone(), self.updates.stage_dir.clone())
        else {
            return;
        };
        let wanted = update_stage::wanted(
            self.config.updates.download_ahead,
            self.updates.blocked.is_none() && update::automatic_checks_allowed(),
            self.updates.busy || self.updates.staging,
            self.updates.staged.as_deref(),
            &release.tag,
        );
        if !wanted {
            return;
        }
        self.updates.staging = true;
        let tx = self.updates.tx.clone();
        let hwnd = self.hwnd as isize;
        let local_fake = github::releases_override().is_some();
        let started = std::thread::Builder::new()
            .name("wincraft-update-ahead".to_string())
            .spawn(move || {
                let result = if update_stage::metered_now() {
                    Err("the connection is metered".to_string())
                } else {
                    update_stage::stage(&release, &dir, &update::Web, local_fake)
                };
                if tx.send(UpdateEvent::Staged(release.tag, result)).is_ok() {
                    unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
                }
            });
        if let Err(err) = started {
            log::warn!("could not start the download ahead: {err}");
            self.updates.staging = false;
        }
    }

    pub(super) fn staged(&mut self, tag: String, result: Result<(), String>) {
        self.updates.staging = false;
        match result {
            Ok(()) => {
                log::info!("{tag} is downloaded ahead and matches its checksum");
                self.updates.staged = Some(tag);
            }
            Err(err) => {
                log::info!("{tag} was not downloaded ahead: {err}");
                self.updates.staged = None;
            }
        }
    }

    /// About's "Download updates ahead". Off deletes what was kept, so the
    /// setting leaves nothing behind (Principle 3).
    pub(super) fn set_download_ahead(&mut self, on: bool) {
        self.config.updates.download_ahead = on;
        log::info!("download updates ahead: {on}");
        if on {
            self.stage_ahead();
        } else if let Some(dir) = &self.updates.stage_dir {
            update_stage::remove(dir);
            self.updates.staged = None;
        }
    }

    /// Ctrl+Del on the palette's "Update ready" row. Typing "Update
    /// WinCraft" still finds the update with its badge.
    pub(super) fn hide_update(&mut self, command: HostCommand, tag: String) {
        log::info!("the palette hides the update to {tag} until a newer one");
        if command == HostCommand::UpdateFleet {
            self.config.updates.hidden_other = tag;
        } else {
            self.config.updates.hidden_version = tag;
        }
        self.save_config();
        self.publish();
    }
}
