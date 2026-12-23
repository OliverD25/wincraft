//! The deck in WinCraft while Fleet runs, with a made-up plugin that has
//! the deck's id. No other app is ever looked for in a test.

use super::*;

fn deck(diary: &Diary) -> FakePlugin {
    fake("fleet", "Fleet", "Win+Alt+F1", diary)
}

#[test]
fn a_plugin_steps_back_frees_its_keys_and_keeps_its_switch() {
    let data = Scratch::new("step-back");
    let (log, keyboard) = (diary(), FakeKeys::default());
    let other = fake("fake_b", "Fake B", "Win+Alt+F2", &log);
    let mut set = plugin_set(vec![deck(&log), other], &keyboard, &data);
    set.enable(0);
    set.enable(1);
    read(&log);

    assert!(set.set_stepped_back(0, SteppedBack::OtherRuns));
    assert!(!set.set_stepped_back(0, SteppedBack::OtherRuns), "once");
    assert_eq!(read(&log), ["teardown fleet"]);
    assert_eq!(keyboard.held(), ["Win+Alt+F2"], "only its own keys go");
    assert!(!set.is_on("fleet"));
    assert!(set.is_switched_on(0));
    assert!(data.saved("fleet").enabled, "the switch stays on");

    // Nothing starts it while Fleet runs.
    set.enable(0);
    set.set_hotkey("fleet", "go", "Win+Alt+F3");
    assert!(read(&log).is_empty());
    assert_eq!(keyboard.held(), ["Win+Alt+F2"]);

    assert!(set.set_stepped_back(0, SteppedBack::No));
    assert!(!set.set_stepped_back(0, SteppedBack::No), "once");
    assert_eq!(read(&log), ["init fleet level 1"]);
    assert!(keyboard.held().contains(&"Win+Alt+F3".to_string()));
}

#[test]
fn the_switch_of_a_plugin_that_stepped_back_works_and_counts_later() {
    let data = Scratch::new("step-back-switch");
    let (log, keyboard) = (diary(), FakeKeys::default());
    let mut set = plugin_set(vec![deck(&log)], &keyboard, &data);
    // Fleet ran before WinCraft: the plugin never starts.
    assert!(set.set_stepped_back(0, SteppedBack::OtherRuns));
    for index in set.wanted() {
        set.enable(index);
    }
    assert!(read(&log).is_empty() && set.is_switched_on(0));

    set.disable(0);
    assert!(!set.is_switched_on(0));
    assert!(!data.saved("fleet").enabled);
    assert!(set.set_stepped_back(0, SteppedBack::No));
    assert!(read(&log).is_empty(), "it is off, so it stays off");

    set.set_stepped_back(0, SteppedBack::OtherRuns);
    set.enable(0);
    assert!(data.saved("fleet").enabled);
    assert!(set.reset("fleet"));
    assert!(set.is_switched_on(0), "a reset leaves the switch");
    set.set_stepped_back(0, SteppedBack::No);
    assert_eq!(read(&log), ["init fleet level 1"]);
}

#[test]
fn its_page_says_who_runs_it_and_the_switch_shows_on() {
    let data = Scratch::new("step-back-page");
    let (log, keyboard) = (diary(), FakeKeys::default());
    let (mut host, _ui) = test_host(vec![deck(&log)], &keyboard, &data);
    host.config.chat_list_in_wincraft = true;
    host.plugins.set_stepped_back(0, SteppedBack::OtherRuns);
    let info = host.snapshot().plugins.remove(0);
    assert!(info.switched_on() && !info.enabled);
    assert_eq!(
        info.status.as_deref(),
        Some("Fleet runs the chat list now. Quit Fleet to use it here.")
    );
    let turn = |host: &Host| {
        let commands = host.commands();
        let found = commands
            .iter()
            .find(|entry| entry.id == CommandId::Host(HostCommand::TogglePlugin(0)));
        found.map(|entry| entry.label.clone())
    };
    assert_eq!(turn(&host).as_deref(), Some("Turn Fleet off"));

    host.handle_request(HostRequest::SetPluginEnabled {
        id: "fleet".to_string(),
        enabled: false,
    });
    let info = host.snapshot().plugins.remove(0);
    assert!(!info.switched_on());
    assert_eq!(info.status, None, "an off plugin has nothing to say");
    assert_eq!(turn(&host).as_deref(), Some("Turn Fleet on"));
}

#[test]
fn keys_the_other_app_still_held_are_taken_later_without_a_word() {
    let data = Scratch::new("step-back-keys");
    let (log, keyboard) = (diary(), FakeKeys::default());
    let mut set = plugin_set(vec![deck(&log)], &keyboard, &data);
    keyboard.0.borrow_mut().taken_by_others = vec![keys("Win+Alt+F1")];
    set.taken_quietly = true;
    set.enable(0);
    assert!(keyboard.held().is_empty() && set.warnings.is_empty());
    assert!(!set.try_keys_again(false));
    assert!(set.warnings.is_empty());

    keyboard.0.borrow_mut().taken_by_others.clear();
    assert!(set.try_keys_again(false));
    assert_eq!(keyboard.held(), ["Win+Alt+F1"]);
    assert!(set.warnings.is_empty());

    // Another program holds them: the user hears of it after the last try.
    set.stop(0);
    keyboard.0.borrow_mut().taken_by_others = vec![keys("Win+Alt+F1")];
    set.taken_quietly = true;
    set.enable(0);
    assert!(!set.try_keys_again(true));
    assert_eq!(set.warnings, ["Win+Alt+F1 is used by another app"]);
}
