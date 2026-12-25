//! "Update all" and the notice for both apps in the host, with a made-up
//! Fleet and a made-up GitHub. No thread, no network, no real folder.

use super::*;
use crate::core::host::update_all::{Event, Tell, World};
use crate::core::other_update::Newer;
use crate::core::update_all::{End, Seen};

/// What the host did, and what it finds.
#[derive(Default)]
pub(super) struct Made {
    fleet: Seen,
    did: Vec<String>,
    /// The WinCraft that runs, for Fleet.
    pub(super) wincraft: Option<String>,
    not_allowed: bool,
}

#[derive(Clone, Default)]
pub(super) struct Fake(pub(super) Rc<RefCell<Made>>);

impl Fake {
    pub(super) fn did(&self) -> Vec<String> {
        std::mem::take(&mut self.0.borrow_mut().did)
    }

    fn note(&self, what: &str) {
        self.0.borrow_mut().did.push(what.to_string());
    }

    fn fleet_is(&self, version: &str, process: u32) {
        self.0.borrow_mut().fleet = Seen {
            version: Some(version.to_string()),
            process,
            old_exe: false,
        };
    }
}

impl World for Fake {
    fn allowed(&self) -> bool {
        !self.0.borrow().not_allowed
    }

    fn other(&self, known: &[(String, u64)]) -> Option<OtherUpdate> {
        let installed = self.0.borrow().fleet.version.clone()?;
        let new = known
            .iter()
            .find(|(tag, _)| github::is_newer(tag, &installed));
        Some(OtherUpdate {
            name: "Fleet",
            newer: new.map(|(tag, _)| Newer {
                tag: tag.clone(),
                ..Newer::default()
            }),
            installed,
        })
    }

    fn fleet(&self) -> Seen {
        self.0.borrow().fleet.clone()
    }

    fn look_up(&self, _by_api: [bool; 2], _tell: Tell) -> bool {
        self.note("look up both");
        true
    }

    fn look_up_fleet(&self, _by_api: bool, _tell: Tell) -> bool {
        self.note("look up Fleet");
        true
    }

    fn stage(&self, release: Release, _tell: Tell) -> bool {
        self.note(&format!("download Fleet {}", release.tag));
        true
    }

    fn ask_fleet(&self) -> Result<(), String> {
        self.note("ask Fleet");
        Ok(())
    }

    fn close_fleet(&self) {
        self.note("close Fleet");
    }

    fn tidy(&self) {}

    fn updates_own(&self) -> bool {
        self.note("update WinCraft");
        false
    }

    fn wincraft(&self) -> Option<String> {
        self.0.borrow().wincraft.clone()
    }

    fn tell_wincraft(&self) -> bool {
        self.note("tell WinCraft");
        true
    }

    fn wincraft_says_it(&self) -> bool {
        false
    }
}

fn said() -> Vec<String> {
    update_all::SAID.with_borrow_mut(std::mem::take)
}

struct Test {
    host: Host,
    ui: Receiver<UiCommand>,
    fake: Fake,
    data: Scratch,
    _keys: FakeKeys,
}

/// A host whose Fleet is 0.17.0 and runs as `process`.
fn started(name: &str, process: u32) -> Test {
    let data = Scratch::new(name);
    let (log, keys) = (diary(), FakeKeys::default());
    let plugin = fake("fake_a", "Fake A", "Win+Alt+F1", &log);
    let (mut host, ui) = test_host(vec![plugin], &keys, &data);
    let fake = Fake::default();
    fake.fleet_is("0.17.0", process);
    host.all.world = Box::new(fake.clone());
    host.look_at_the_other_update();
    said();
    Test {
        host,
        ui,
        fake,
        data,
        _keys: keys,
    }
}

fn looked(own: &str, fleet: &str) -> Event {
    let found = |tag: &str| (!tag.is_empty()).then(|| release(tag));
    Event::Looked {
        own: update::Asked {
            result: Ok(update::classify(found(own), app().version)),
            limited: None,
        },
        fleet: github::Lookup {
            result: Ok(found(fleet)),
            limited: None,
        },
    }
}

fn job_file(test: &Test) -> PathBuf {
    test.data.0.join("update-all.json")
}

impl Test {
    fn update_all(&mut self) {
        self.host
            .run_command(CommandId::Host(HostCommand::UpdateAll));
    }
}

#[test]
fn both_new_fleet_goes_first_and_the_new_wincraft_says_the_end() {
    let mut test = started("all-both", 5);
    test.update_all();
    assert_eq!(test.fake.did(), ["look up both"]);
    // Everything else asked for now waits.
    test.update_all();
    for command in [HostCommand::UpdateWinCraft, HostCommand::UpdateFleet] {
        test.host.run_command(CommandId::Host(command));
    }
    test.host.handle_request(HostRequest::UpdateNow);
    test.host.check_for_updates(true);
    assert!(!test.host.updates.checking && !test.host.updates.busy);
    assert_eq!(test.fake.did(), [""; 0]);

    test.host.all_event(looked("v99.0.0", "v0.18.0"));
    assert_eq!(test.fake.did(), ["download Fleet v0.18.0"]);
    test.host.all_event(Event::Progress(Some(42)));
    test.host.all_event(Event::Staged(Ok(())));
    assert_eq!(test.fake.did(), ["ask Fleet"]);
    test.host.all_tick();
    assert!(!job_file(&test).exists());
    test.fake.fleet_is("0.18.0", 6);
    test.host.all_tick();
    assert_eq!(test.fake.did(), ["update WinCraft"], "after Fleet");
    assert!(job_file(&test).exists(), "written before WinCraft restarts");
    assert_eq!(said(), [""; 0], "nothing is said yet");

    // The new WinCraft.
    let mut next = started("all-both-next", 6);
    next.fake.fleet_is("0.18.0", 6);
    std::fs::copy(job_file(&test), job_file(&next)).unwrap();
    let flags = StartupFlags {
        updated_from: Some("0.35.2".to_string()),
        ..StartupFlags::default()
    };
    assert!(next.host.all_after_a_start(&flags));
    next.host.all_tick();
    let words = format!("Updated: WinCraft {}, Fleet 0.18.0", app().version);
    assert_eq!(said(), [words]);
    assert!(!job_file(&next).exists());
    assert_eq!(next.fake.did(), [""; 0], "a Fleet that ran stays");
    next.host.all_tick();
    assert_eq!(said(), [""; 0], "once");
}

#[test]
fn a_wincraft_that_went_back_says_that_fleet_is_updated() {
    let mut test = started("all-back", 0);
    test.update_all();
    test.host.all_event(looked("v99.0.0", "v0.18.0"));
    test.host.all_event(Event::Staged(Ok(())));
    test.fake.fleet_is("0.18.0", 6);
    test.host.all_tick();
    test.fake.did();

    let mut old = started("all-back-next", 6);
    old.fake.fleet_is("0.18.0", 6);
    std::fs::copy(job_file(&test), job_file(&old)).unwrap();
    let flags = StartupFlags {
        update_failed: Some("v99.0.0".to_string()),
        ..StartupFlags::default()
    };
    assert!(old.host.all_after_a_start(&flags));
    old.host.all_tick();
    let words = format!(
        "Fleet is updated to 0.18.0. WinCraft could not be updated: 99.0.0 did not start properly, so {} is back.",
        app().version
    );
    assert_eq!(said(), [words]);
    assert_eq!(old.fake.did(), ["close Fleet"], "it did not run before");
}

#[test]
fn a_file_of_a_run_that_is_over_goes_without_a_word() {
    let mut test = started("all-old-file", 5);
    std::fs::write(job_file(&test), r#"{"started": 1}"#).unwrap();
    let updated = StartupFlags {
        updated_from: Some("0.35.2".to_string()),
        ..StartupFlags::default()
    };
    assert!(!test.host.all_after_a_start(&updated));
    assert!(!job_file(&test).exists());
    std::fs::write(job_file(&test), "broken").unwrap();
    assert!(!test.host.all_after_a_start(&StartupFlags::default()));
    assert!(!job_file(&test).exists() && !test.host.all.on());
    assert_eq!(said(), [""; 0]);
}

#[test]
fn only_fleet_new_ends_in_the_same_wincraft() {
    let mut test = started("all-fleet", 0);
    test.update_all();
    test.host.all_event(looked("", "v0.18.0"));
    test.host.all_event(Event::Staged(Ok(())));
    test.fake.fleet_is("0.18.0", 6);
    assert_eq!(
        test.fake.did()[1..],
        ["download Fleet v0.18.0", "ask Fleet"]
    );
    test.host.all_tick();
    assert_eq!(said(), ["Updated: Fleet 0.18.0. WinCraft is up to date."]);
    assert_eq!(test.fake.did(), ["close Fleet"], "and no WinCraft update");
    assert!(!test.host.all.on() && !job_file(&test).exists());
}

#[test]
fn nothing_new_says_so_and_a_failed_download_of_fleet_goes_on() {
    let mut test = started("all-none", 5);
    test.update_all();
    test.host.all_event(looked("", "v0.17.0"));
    let words = format!(
        "WinCraft and Fleet are up to date ({} and 0.17.0)",
        app().version
    );
    assert_eq!(said(), [words]);
    assert_eq!(test.fake.did(), ["look up both"]);

    test.update_all();
    test.host.all_event(looked("v99.0.0", "v0.18.0"));
    let err = "the download does not match its checksum (expected a, got b)";
    test.host.all_event(Event::Staged(Err(err.to_string())));
    assert_eq!(test.fake.did()[2..], ["update WinCraft"]);
    // WinCraft's own download fails too: one notice, no restart.
    test.host
        .update_failed("The download stopped. Is the PC online?".to_string());
    assert_eq!(
        said(),
        ["Fleet could not be updated: the download did not match its checksum, so it was deleted. WinCraft could not be updated: the download stopped. Is the PC online?"]
    );
    assert!(!job_file(&test).exists() && !test.host.all.on());
    assert_eq!(test.fake.did(), [""; 0], "Fleet was never started");
}

#[test]
fn cancel_in_about_ends_the_run_with_the_truth_about_fleet() {
    let mut test = started("all-cancel", 5);
    test.update_all();
    test.host.all_event(looked("v99.0.0", "v0.18.0"));
    test.host.all_event(Event::Staged(Ok(())));
    test.fake.fleet_is("0.18.0", 6);
    test.host.all_tick();
    test.host.updates.busy = true;
    test.host.updates.cancel.store(true, Ordering::Relaxed);
    test.host.downloaded(Err(update::CANCELLED.to_string()));
    assert_eq!(
        said(),
        ["Fleet is updated to 0.18.0. The update of WinCraft was cancelled."]
    );
    assert!(!test.host.all.on());
}

#[test]
fn update_all_is_listed_only_while_both_can_be_updated() {
    let mut test = started("all-listed", 5);
    let listed = |test: &mut Test| {
        test.host.publish();
        let last = snapshots(&test.ui).pop().unwrap();
        let id = CommandId::Host(HostCommand::UpdateAll);
        last.commands.into_iter().find(|entry| entry.id == id)
    };
    let entry = listed(&mut test).unwrap();
    assert!(entry.label == "Update all" && entry.quiet && entry.badge.is_none());
    test.host.updates.newer = Some(release("v99.0.0"));
    test.host.config.updates.announced_other = "v0.18.0".to_string();
    test.host.look_at_the_other_update();
    let entry = listed(&mut test).unwrap();
    assert_eq!(entry.badge.as_deref(), Some("2 available"));
    assert_eq!(
        entry.subtitle.as_deref(),
        Some("Installs WinCraft 99.0.0 and Fleet 0.18.0 now")
    );
    test.host.updates.blocked = Some("a development build".to_string());
    assert!(listed(&mut test).is_none());
    test.host.updates.blocked = None;
    test.fake.0.borrow_mut().fleet = Seen::default();
    test.host.look_at_the_other_update();
    assert!(listed(&mut test).is_none(), "no Fleet on this PC");
    test.update_all();
    assert_eq!(said(), ["Fleet is not installed on this PC"]);
    assert_eq!(test.fake.did(), [""; 0]);
}

#[test]
fn a_dry_run_says_what_would_be_updated_and_does_nothing() {
    let mut test = started("all-dry", 5);
    test.host.updates.newer = Some(release("v99.0.0"));
    test.host.config.updates.announced_other = "v0.18.0".to_string();
    test.host.look_at_the_other_update();
    let ask = |test: &mut Test, dry_run| {
        let request = crate::core::agent_door::Request {
            action: "cmd.run".to_string(),
            target: "wincraft.update-all".to_string(),
            dry_run,
            ..Default::default()
        };
        agent::dispatch(&mut test.host, &request).reply
    };
    let reply = ask(&mut test, true);
    assert_eq!(reply["ok"], true, "{reply}");
    let changes = reply["changes"].as_array().unwrap();
    let versions: Vec<_> = changes[1..]
        .iter()
        .map(|one| (one["id"].as_str(), one["from"].as_str(), one["to"].as_str()))
        .collect();
    assert_eq!(
        versions,
        [
            (Some("fleet"), Some("0.17.0"), Some("0.18.0")),
            (Some("wincraft"), Some(app().version), Some("99.0.0")),
        ]
    );
    assert_eq!(test.fake.did(), [""; 0]);
    assert!(!test.host.all.on());
    ask(&mut test, false);
    assert_eq!(test.fake.did(), ["look up both"]);

    test.fake.0.borrow_mut().fleet = Seen::default();
    test.host.look_at_the_other_update();
    let reply = ask(&mut test, true);
    assert_eq!(
        reply["error"]["message"],
        "Fleet is not installed on this PC"
    );
}

#[test]
fn a_test_copy_without_made_up_releases_does_nothing() {
    let mut test = started("all-test-copy", 5);
    test.fake.0.borrow_mut().not_allowed = true;
    test.update_all();
    assert_eq!(test.fake.did(), [""; 0]);
    assert!(!test.host.all.on());
}

const BOTH: &str = "WinCraft 99.0.0 and Fleet 0.18.0 are available. Click here to update both.";

#[test]
fn wincrafts_own_news_asks_once_for_fleets_and_says_both() {
    let mut test = started("news-own", 5);
    test.fake.fleet_is("0.17.1", 5);
    test.host.checked(Ok(Checked::Newer(release("v99.0.0"))));
    assert_eq!(test.fake.did(), ["look up Fleet"]);
    assert_eq!(said(), [""; 0], "it waits for the answer");
    // Fleet finds the same at this moment.
    test.host.fleet_has_news();
    let answer = || github::Lookup {
        result: Ok(Some(release("v0.18.0"))),
        limited: None,
    };
    test.host.all_event(Event::FleetNewest(answer()));
    assert_eq!(said(), [BOTH]);
    assert_eq!(test.host.balloon_click, BalloonClick::UpdateAll);
    assert_eq!(
        Config::load_in(&test.data.0).updates.announced_other,
        "v0.18.0",
        "kept across restarts"
    );
    // The pinned row knows both too.
    assert!(test.host.other_update.as_ref().unwrap().newer.is_some());

    // Neither says it again.
    test.host.config.updates.last_check = update::now_secs();
    test.host.fleet_has_news();
    test.host.checked(Ok(Checked::Newer(release("v99.0.0"))));
    assert_eq!(said(), [""; 0]);
}

#[test]
fn fleets_news_is_said_by_wincraft() {
    let mut test = started("news-fleet", 5);
    test.fake.fleet_is("0.17.1", 5);
    test.host.config.updates.last_check = update::now_secs();
    test.host.all.news.found("v0.18.0", 1);
    test.host.fleet_has_news();
    assert_eq!(said(), ["Fleet 0.18.0 is available. Click here to update."]);
    assert_eq!(test.host.balloon_click, BalloonClick::UpdateFleet);
    assert_eq!(test.fake.did(), [""; 0], "nobody asked GitHub");

    // WinCraft's own check is under way: its answer comes first.
    test.host.all.news.found("v0.19.0", 2);
    test.host.updates.checking = true;
    test.host.fleet_has_news();
    assert_eq!(said(), [""; 0]);
    test.host.checked(Ok(Checked::Newer(release("v99.0.0"))));
    assert_eq!(
        said(),
        ["WinCraft 99.0.0 and Fleet 0.19.0 are available. Click here to update both."]
    );
    assert_eq!(test.fake.did(), [""; 0], "Fleet just read GitHub");
}

#[test]
fn without_a_fleet_wincrafts_notice_is_as_it_was() {
    let mut test = started("news-alone", 0);
    test.fake.0.borrow_mut().fleet = Seen::default();
    test.host.checked(Ok(Checked::Newer(release("v99.0.0"))));
    assert_eq!(
        said(),
        ["WinCraft 99.0.0 is available. Click here to update."]
    );
    assert_eq!(test.host.balloon_click, BalloonClick::Update);
    assert_eq!(test.fake.did(), [""; 0]);
}

#[test]
fn a_check_from_before_the_run_does_not_end_it() {
    let mut test = started("all-late-check", 5);
    test.host.updates.checking = true;
    test.update_all();
    test.host
        .checked(Err(CheckError::Offline("no".to_string())));
    test.host.checked(Ok(Checked::Newer(release("v99.0.0"))));
    assert!(test.host.all.on() && test.host.updates.panel);
    assert_eq!(said(), [""; 0]);
    assert!(
        !test.host.own_part_ended(End::Cancelled),
        "not its turn yet"
    );
}
