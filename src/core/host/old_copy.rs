//! The notices about an old copy, and about a Fleet that was taken away:
//! WinCraft tells them for Fleet, because an old Fleet file cannot say it
//! itself, and for WinCraft. They stay until the user closes them, unlike a
//! tray balloon, which Windows may never show (2026-12-29). The rules are in
//! `core::old_copy::watch`; the red strip is `ui::old_strip`.

use std::collections::VecDeque;

use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::*;
use crate::core::app::App;
use crate::core::clock;
use crate::core::notice::listen::{Heard, Listener};
use crate::core::notice::{Glyph, Message, Notice};
use crate::core::old_copy::renew::{self, Plan};
use crate::core::old_copy::watch::{self, Facts, Fix, Found, Known, Old, Running};
use crate::core::old_copy::{self, Mine};

/// The post id of the notice's mouse.
pub(super) const POST_ID: usize = 0x5743_0101;
pub(crate) static LISTEN_CLASS: Name = Name::new(|app| app.class("OldCopyListen"));
pub(crate) static NOTICE_CLASS: Name = Name::new(|app| app.class("OldCopyNotice"));

/// One notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// The installed Fleet went away.
    Gone(&'static str),
    /// An old Fleet runs.
    Old(&'static str, Old),
    /// This copy is old.
    Mine(Mine),
}

impl Told {
    pub(super) fn message(&self) -> Message {
        let (title, body, button) = match self {
            Told::Gone(name) => (
                format!("{name} was removed from this PC"),
                "Its file is gone from its folder. Windows Security may have removed it: \
                 see Protection history."
                    .to_string(),
                "Install",
            ),
            Told::Old(name, old) => (
                format!("You are using an old {name}: {}", old.running.version),
                match (old.running.installed, old.running.folder.as_str()) {
                    (true, _) | (_, "") => format!("Your last version was {}.", old.newest),
                    (false, folder) => format!(
                        "Your last version was {}. This copy runs from {folder}.",
                        old.newest
                    ),
                },
                match old.fix {
                    Fix::Install => old_copy::INSTALL_NEWEST,
                    Fix::OpenInstalled => old_copy::OPEN_INSTALLED,
                },
            ),
            Told::Mine(mine) => (mine.title(), mine.used(), mine.button()),
        };
        Message::new(app().name, Glyph::Warning, title)
            .body(&body)
            .with_button(button)
    }
}

#[derive(Default)]
pub(super) struct OldCopies {
    /// None until the file was read.
    known: Option<Known>,
    /// The process of the old Fleet the user was told of.
    told: u32,
    /// The process whose exe was read last, and what it said.
    running: Option<Running>,
    /// The one on screen first, then those that wait for it to go.
    queue: VecDeque<Told>,
    notice: Option<Notice>,
    listener: Option<Listener>,
    /// `--press-old-copy`: a test copy does at once what the button does.
    pub(super) press: bool,
}

/// The app this one watches: Fleet, for WinCraft.
fn watched() -> Option<&'static App> {
    crate::core::other_update::other()
}

fn known_path(data: &std::path::Path) -> PathBuf {
    data.join(format!("{}.json", instance::name("fleet_known")))
}

#[cfg(test)]
thread_local! {
    /// What a look finds, in a unit test. Without it nothing is looked at.
    pub(super) static FACTS: RefCell<Option<Facts>> = const { RefCell::new(None) };
}

#[cfg(test)]
fn facts(_: &App, _: Option<&Running>) -> Option<Facts> {
    FACTS.with_borrow(Clone::clone)
}

#[cfg(not(test))]
fn facts(other: &App, last: Option<&Running>) -> Option<Facts> {
    let exe = install::exe_of(other);
    let present = exe.is_file();
    Some(Facts {
        present,
        installed: present.then(|| version(&exe.to_string_lossy())).flatten(),
        running: running(other, &exe, last),
        record: old_copy::read(&crate::core::other_app::data_dir(other)),
    })
}

#[cfg(not(test))]
fn version(exe: &str) -> Option<String> {
    crate::core::version_info::string(exe, "FileVersion")
}

#[cfg(not(test))]
fn running(other: &App, installed: &std::path::Path, last: Option<&Running>) -> Option<Running> {
    use crate::core::{other_app, windows_list};
    let process = other_app::pid_of(other_app::host_window(other));
    if process == 0 {
        return None;
    }
    // Its exe may be renamed meanwhile, by its own update.
    if let Some(last) = last.filter(|last| last.process == process) {
        return Some(last.clone());
    }
    let exe = windows_list::exe_path(process);
    let path = std::path::Path::new(&exe);
    Some(Running {
        process,
        version: version(&exe)?,
        folder: watch::folder_of(path),
        installed: install::same_path(path, installed),
    })
}

impl Host {
    /// Looks at the installed Fleet and at the one that runs.
    pub(super) fn look_for_old_copies(&mut self) {
        let Some(other) = watched() else { return };
        let Some(facts) = facts(other, self.old_copies.running.as_ref()) else {
            return;
        };
        let path = known_path(&self.plugins.data);
        let known = self.old_copies.known.get_or_insert_with(|| {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default()
        });
        let before = known.clone();
        let found = known.look(&facts, clock::now_ms() / 1000);
        if *known != before {
            let text = serde_json::to_string(known).unwrap_or_default();
            if let Err(err) = config::write_atomic(&path, &text) {
                log::warn!(
                    "old copy: could not note the installed {}: {err}",
                    other.name
                );
            }
        }
        self.old_copies.running = facts.running.clone();
        self.old_copies_found(other.name, found, facts.present);
    }

    fn old_copies_found(&mut self, name: &'static str, found: Found, present: bool) {
        if found.look_again && !self.hwnd.is_null() {
            let wait = watch::GONE_AFTER_SECS as u32 * 1000 + 500;
            unsafe { SetTimer(self.hwnd, GONE_TIMER, wait, None) };
        }
        // What was put right needs no notice any more.
        let old_runs = found.old.is_some();
        self.keep_told(|told| match told {
            Told::Gone(_) => !present,
            Told::Old(..) => old_runs,
            Told::Mine(_) => true,
        });
        if found.gone {
            log::warn!("old copy: {name} is gone from its folder");
            self.tell_old(Told::Gone(name));
        }
        match found.old {
            Some(old) if self.old_copies.told != old.running.process => {
                self.old_copies.told = old.running.process;
                log::warn!(
                    "old copy: {name} {} runs from {}, and {} was here before",
                    old.running.version,
                    old.running.folder,
                    old.newest
                );
                self.keep_told(|told| !matches!(told, Told::Old(..)));
                self.tell_old(Told::Old(name, old));
            }
            Some(_) => {}
            None => self.old_copies.told = 0,
        }
    }

    pub(super) fn gone_timer(&mut self) {
        unsafe { KillTimer(self.hwnd, GONE_TIMER) };
        self.look_at_the_other_update();
    }

    /// At the start: WinCraft itself is old. Fleet's own window says it.
    pub(super) fn tell_of_this_copy(&mut self, renew_failed: bool) {
        if renew_failed {
            self.update_notice(&renew::failed_words(), BalloonClick::About);
        }
        if app().only_plugin().is_none() {
            if let Some(mine) = old_copy::mine() {
                self.tell_old(Told::Mine(mine));
            }
        } else if self.old_copies.press && old_copy::mine().is_some() {
            self.renew_this_copy();
        }
    }

    fn tell_old(&mut self, told: Told) {
        // A test copy never puts a notice on the user's screen.
        if instance::is_test() {
            log::info!(
                "old copy: test instance, the notice \"{}\" is skipped",
                told.message().text
            );
            if self.old_copies.press {
                self.old_copies.queue.push_back(told);
                self.told_closed(true);
            }
            return;
        }
        self.old_copies.queue.push_back(told);
        self.show_told();
    }

    /// Drops the notices `keep` does not want; the next one shows.
    fn keep_told(&mut self, keep: impl Fn(&Told) -> bool) {
        let first = self.old_copies.queue.front().cloned();
        self.old_copies.queue.retain(keep);
        if self.old_copies.queue.front() != first.as_ref() {
            self.old_copies.notice = None;
            self.show_told();
        }
    }

    fn show_told(&mut self) {
        if cfg!(test) || self.old_copies.notice.is_some() {
            return;
        }
        let Some(told) = self.old_copies.queue.front() else {
            return;
        };
        if self.old_copies.listener.is_none() {
            match Listener::new(&instance::name(&LISTEN_CLASS), POST_ID) {
                Ok(listener) => self.old_copies.listener = Some(listener),
                Err(reason) => log::warn!("old copy: the notice cannot hear the mouse: {reason}"),
            }
        }
        let Some(target) = self.old_copies.listener.as_ref().map(Listener::hwnd) else {
            return;
        };
        let class = instance::name(&NOTICE_CLASS);
        self.old_copies.notice = Notice::show(&told.message(), &class, target);
    }

    /// The mouse on the notice: a click anywhere closes it, and one on its
    /// button also does what it says.
    pub(super) fn old_copy_heard(&mut self) {
        let heard = self.old_copies.listener.as_ref().map(Listener::take);
        for what in heard.unwrap_or_default() {
            let Heard::Click(x, y) = what else { continue };
            let Some(notice) = self.old_copies.notice.take() else {
                continue;
            };
            let on_button = notice.on_button(x, y);
            drop(notice);
            self.told_closed(on_button);
        }
    }

    pub(super) fn told_closed(&mut self, on_button: bool) {
        let told = self.old_copies.queue.pop_front();
        if on_button {
            // One install answers what the others would ask too.
            self.old_copies
                .queue
                .retain(|told| matches!(told, Told::Mine(_)));
            match told {
                Some(Told::Gone(_)) => self.open_or_install_fleet(),
                Some(Told::Old(_, old)) => self.replace_old_fleet(old.fix),
                Some(Told::Mine(_)) => self.renew_this_copy(),
                None => {}
            }
        }
        self.show_told();
    }

    fn replace_old_fleet(&mut self, fix: Fix) {
        let (tx, hwnd) = (self.updates.tx.clone(), self.hwnd as isize);
        let said = other_install::replace_old(fix, move |result| {
            if tx.send(UpdateEvent::OtherInstalled(result)).is_ok() {
                unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
            }
        });
        if let Some(text) = said {
            self.update_notice(&text, BalloonClick::Nothing);
        }
    }

    /// The button of the red strip, or of the notice about this copy.
    pub(super) fn renew_this_copy(&mut self) {
        if self.updates.busy || self.all.on() {
            log::info!("old copy: an update is already running");
            return;
        }
        let (tx, hwnd) = (self.updates.tx.clone(), self.hwnd as isize);
        let said = renew::begin(move |result| {
            if tx.send(UpdateEvent::Renewed(result)).is_ok() {
                unsafe { PostMessageW(hwnd as HWND, WM_APP_UPDATE, 0, 0) };
            }
        });
        if let Some(text) = said {
            self.update_notice(&text, BalloonClick::Nothing);
        }
    }

    pub(super) fn renewed(&mut self, result: Result<Plan, String>) {
        match result {
            Ok(plan) => {
                renew::at_exit(plan);
                self.shutdown();
            }
            Err(reason) => self.update_notice(&reason, BalloonClick::Nothing),
        }
    }
}

#[cfg(test)]
pub(super) fn queued(host: &Host) -> Vec<Told> {
    host.old_copies.queue.iter().cloned().collect()
}

#[cfg(test)]
pub(super) fn words(told: &Told) -> (String, String, &'static str) {
    let message = told.message();
    (
        message.text,
        message.body.unwrap_or_default(),
        message.button.unwrap_or_default(),
    )
}
