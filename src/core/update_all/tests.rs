use super::*;

const NOW: u64 = 1_800_000_000;

fn seen(version: &str, process: u32) -> Seen {
    Seen {
        version: Some(version.to_string()),
        process,
        old_exe: false,
    }
}

fn newer(version: &str) -> Newest {
    Newest::Newer(version.to_string())
}

/// A run with Fleet 0.17.0 as process 5 (0 for not running).
fn run(process: u32) -> Run {
    Run::new(NOW, "0.35.2", &seen("0.17.0", process))
}

/// The same after Fleet 0.18.0 was found, downloaded and asked for.
fn installing(own: Newest, process: u32) -> Run {
    let mut run = run(process);
    assert_eq!(run.looked(own, newer("0.18.0"), None), Act::Stage);
    assert_eq!(run.staged(Ok(())), Act::AskFleet);
    let act = run.asked(Ok(()), &seen("0.17.0", process), NOW);
    assert_eq!(act, Act::Nothing);
    assert!(run.looks_at_fleet() && !run.own_turn());
    run
}

fn updated(version: &str) -> End {
    End::Updated(version.to_string())
}

fn up_to_date(version: &str) -> End {
    End::UpToDate(version.to_string())
}

fn failed(reason: &str) -> End {
    End::Failed(reason.to_string())
}

#[test]
fn with_both_new_fleet_is_done_before_wincraft_begins() {
    let mut run = installing(newer("0.36.0"), 5);
    let mut swapping = seen("0.17.0", 5);
    assert_eq!(run.tick(&swapping, NOW + 1), Act::Nothing);
    swapping.version = None;
    assert_eq!(run.tick(&swapping, NOW + 2), Act::Nothing, "no exe now");
    // The new exe is in place and the old process still closes.
    assert_eq!(run.tick(&seen("0.18.0", 5), NOW + 3), Act::Nothing);
    assert_eq!(run.tick(&seen("0.18.0", 0), NOW + 4), Act::Nothing);
    assert!(!run.own_turn());
    assert_eq!(run.tick(&seen("0.18.0", 6), NOW + 5), Act::UpdateOwn);
    assert!(run.own_turn());
    let fleet = &run.job.fleet;
    assert_eq!((fleet.state, fleet.up), (FleetState::InPlace, NOW + 5));
    assert!(fleet.ran && fleet.asked && !run.job.closes_fleet());
    assert_eq!(run.job.wincraft.to, "0.36.0");
}

#[test]
fn an_app_with_nothing_new_is_not_touched() {
    let up = Newest::UpToDate;
    // Only WinCraft: Fleet is never asked.
    let mut own_only = run(5);
    let act = own_only.looked(newer("0.36.0"), up.clone(), None);
    assert_eq!(act, Act::UpdateOwn);
    assert!(!own_only.job.fleet.asked);
    // Only Fleet: WinCraft does not restart.
    let mut fleet_only = installing(up.clone(), 5);
    let act = fleet_only.tick(&seen("0.18.0", 6), NOW + 9);
    assert_eq!(act, Act::End(up_to_date("0.35.2")));
    // Nothing at all.
    let mut none = run(5);
    let act = none.looked(up.clone(), up, None);
    assert_eq!(act, Act::End(up_to_date("0.35.2")));
}

#[test]
fn a_fleet_that_fails_does_not_stop_wincraft() {
    // The download.
    let mut run = run(5);
    run.looked(newer("0.36.0"), newer("0.18.0"), None);
    let reason = "the download did not match its checksum, so it was deleted.";
    assert_eq!(run.staged(Err(reason.to_string())), Act::UpdateOwn);
    assert_eq!(run.job.fleet.reason, reason);
    assert!(!run.job.fleet.asked);

    // Its exe does not start.
    let mut run = self::run(0);
    run.looked(newer("0.36.0"), newer("0.18.0"), None);
    run.staged(Ok(()));
    let act = run.asked(Err("no".to_string()), &seen("0.17.0", 0), NOW);
    assert_eq!(act, Act::UpdateOwn);
    assert!(!run.job.closes_fleet(), "it was not started");

    // It does nothing for a minute and a half.
    let mut run = installing(newer("0.36.0"), 5);
    let last = NOW + INSTALLS_WITHIN;
    assert_eq!(run.tick(&seen("0.17.0", 5), last - 1), Act::Nothing);
    assert_eq!(run.tick(&seen("0.17.0", 5), last), Act::UpdateOwn);
    assert_eq!(run.job.fleet.reason, "it did not install 0.18.0 in time.");

    // Its new version crashes and the old one is back.
    let mut run = installing(newer("0.36.0"), 5);
    run.tick(&seen("0.18.0", 0), NOW + 5);
    assert_eq!(run.tick(&seen("0.17.0", 0), NOW + 6), Act::UpdateOwn);
    assert_eq!(
        run.job.fleet.reason,
        "0.18.0 did not start properly, so 0.17.0 is back."
    );

    // Too old to be asked while it does not run: nothing is downloaded.
    let mut run = self::run(0);
    let act = run.looked(
        newer("0.36.0"),
        newer("0.18.0"),
        Some("too old.".to_string()),
    );
    assert_eq!(act, Act::UpdateOwn);
    assert_eq!(run.job.fleet.reason, "too old.");
}

#[test]
fn a_new_fleet_that_hangs_is_judged_at_the_end() {
    let mut run = installing(newer("0.36.0"), 5);
    let hangs = Seen {
        old_exe: true,
        ..seen("0.18.0", 0)
    };
    assert_eq!(run.tick(&hangs, NOW + 5), Act::Nothing);
    assert_eq!(run.tick(&hangs, NOW + INSTALLS_WITHIN), Act::UpdateOwn);
    let mut ending = Ending::new(run.job, updated("0.36.0"), NOW + 100);
    assert_eq!(ending.fleet(&hangs, NOW + 101), None);
    assert_eq!(
        ending.fleet(&seen("0.17.0", 7), NOW + 102),
        Some(failed("0.18.0 did not start properly, so 0.17.0 is back."))
    );
}

#[test]
fn github_out_of_reach_changes_nothing() {
    let mut run = run(5);
    let offline = Newest::Failed("GitHub could not be reached. Is the PC online?".to_string());
    let Act::End(own) = run.looked(offline.clone(), offline, None) else {
        panic!("nothing can be installed");
    };
    let mut ending = Ending::new(run.job, own, NOW);
    let fleet = ending.fleet(&seen("0.17.0", 5), NOW).unwrap();
    assert_eq!(
        end_words(&ending.own, &fleet),
        "WinCraft and Fleet could not be updated: GitHub could not be reached. Is the PC online?"
    );
}

#[test]
fn a_fleet_that_did_not_run_closes_again() {
    let mut run = installing(Newest::UpToDate, 0);
    // Started for its update, then again as the new version.
    run.tick(&seen("0.17.0", 8), NOW + 1);
    assert_eq!(run.tick(&seen("0.18.0", 8), NOW + 2), Act::Nothing);
    assert_ne!(run.tick(&seen("0.18.0", 9), NOW + 3), Act::Nothing);
    assert!(run.job.closes_fleet());
}

#[test]
fn the_notice_waits_until_fleet_cannot_go_back() {
    let mut job = installing(newer("0.36.0"), 5).job;
    job.fleet.state = FleetState::InPlace;
    job.fleet.up = NOW;
    let new = Seen {
        old_exe: true,
        ..seen("0.18.0", 6)
    };
    let mut ending = Ending::new(job, updated("0.36.0"), NOW + 10);
    assert_eq!(ending.fleet(&new, NOW + 11), None);
    // Tidied up: it is healthy.
    let tidy = seen("0.18.1", 6);
    let end = ending.fleet(&tidy, NOW + 12);
    assert_eq!(end, Some(updated("0.18.1")), "the real version");
    // Its old file is locked, but it runs long enough.
    assert_eq!(ending.fleet(&new, NOW + SETTLES_AFTER - 1), None);
    let end = ending.fleet(&new, NOW + SETTLES_AFTER);
    assert_eq!(end, Some(updated("0.18.0")));
    // The user quit it meanwhile, or its exe went: not for ever.
    let quit = Seen { process: 0, ..new };
    assert_eq!(ending.fleet(&quit, NOW + 60), None);
    let last = NOW + 10 + ENDS_WITHIN;
    assert_eq!(ending.fleet(&quit, last), Some(updated("0.18.0")));
    let gone = Seen::default();
    assert_eq!(ending.fleet(&gone, NOW + 60), None);
    let end = ending.fleet(&gone, last);
    assert_eq!(end, Some(failed("its program file is gone.")));
}

#[test]
fn only_the_start_that_the_run_made_ends_it() {
    let job = |started| {
        Some(Job {
            started,
            ..installing(newer("0.36.0"), 5).job
        })
    };
    let after = |job, started, version| Ending::after_a_start(job, started, version, NOW);
    let new = after(job(NOW - 20), Started::Updated, "0.36.1").unwrap();
    assert_eq!(new.own, updated("0.36.1"), "the version that runs");
    let back = after(job(NOW - 80), Started::WentBack("v0.36.0"), "0.35.2").unwrap();
    assert_eq!(
        back.own,
        failed("0.36.0 did not start properly, so 0.35.2 is back.")
    );
    assert_eq!(after(job(NOW - 20), Started::Plain, "0.35.2"), None);
    assert_eq!(after(job(NOW - 901), Started::Updated, "0.36.0"), None);
    assert_eq!(after(job(NOW + 901), Started::Updated, "0.36.0"), None);
    assert_eq!(after(None, Started::Updated, "0.36.0"), None);
}

#[test]
fn a_job_file_of_another_version_is_read_and_a_broken_one_is_none() {
    let dir = std::env::temp_dir().join(format!("wincraft-job-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("update-all.json");
    assert_eq!(Job::load(&path), None);
    let job = installing(newer("0.36.0"), 5).job;
    job.save(&path).unwrap();
    assert_eq!(Job::load(&path), Some(job));
    let other = r#"{"started": 7, "later": [1], "fleet": {"from": "0.17.0", "state": "in_place"}}"#;
    std::fs::write(&path, other).unwrap();
    let read = Job::load(&path).unwrap();
    assert_eq!((read.started, read.fleet.state), (7, FleetState::InPlace));
    assert!(!read.closes_fleet(), "nothing says that it was started");
    std::fs::write(&path, "{\"started\": ").unwrap();
    assert_eq!(Job::load(&path), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_end_notice_says_what_became_of_each_app() {
    let (own, fleet) = (updated("0.36.0"), updated("0.18.0"));
    let (own_same, fleet_same) = (up_to_date("0.35.2"), up_to_date("0.17.0"));
    let no_sum = failed("the download did not match its checksum, so it was deleted.");
    let back = failed("0.36.0 did not start properly, so 0.35.2 is back.");
    for (own, fleet, words) in [
        (&own, &fleet, "Updated: WinCraft 0.36.0, Fleet 0.18.0"),
        (&own, &fleet_same, "Updated: WinCraft 0.36.0. Fleet is up to date."),
        (&own_same, &fleet, "Updated: Fleet 0.18.0. WinCraft is up to date."),
        (
            &own_same,
            &fleet_same,
            "WinCraft and Fleet are up to date (0.35.2 and 0.17.0)",
        ),
        (
            &own,
            &no_sum,
            "WinCraft is updated to 0.36.0. Fleet could not be updated: the download did not match its checksum, so it was deleted.",
        ),
        (
            &back,
            &fleet,
            "Fleet is updated to 0.18.0. WinCraft could not be updated: 0.36.0 did not start properly, so 0.35.2 is back.",
        ),
        (
            &End::Cancelled,
            &fleet,
            "Fleet is updated to 0.18.0. The update of WinCraft was cancelled.",
        ),
        (
            &no_sum,
            &no_sum,
            "WinCraft and Fleet could not be updated: the download did not match its checksum, so it was deleted.",
        ),
        (
            &back,
            &no_sum,
            "Fleet could not be updated: the download did not match its checksum, so it was deleted. WinCraft could not be updated: 0.36.0 did not start properly, so 0.35.2 is back.",
        ),
    ] {
        assert_eq!(end_words(own, fleet), words);
        assert!(words.len() < 255, "a tray notice takes 255 letters");
    }
}

#[test]
fn a_reason_of_the_panel_goes_on_a_sentence() {
    assert_eq!(
        in_sentence("The download stopped."),
        "the download stopped."
    );
    assert_eq!(in_sentence("This release has no"), "this release has no");
    assert_eq!(in_sentence("GitHub did not"), "GitHub did not");
}
