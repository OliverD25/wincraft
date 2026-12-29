//! The notices about an old Fleet and a removed one, with made-up facts.
//! No process is looked for and nothing shows.

use super::*;
use crate::core::app::tests::as_app;
use crate::core::host::old_copy::{queued, words, Told, FACTS};
use crate::core::old_copy::tests::as_old;
use crate::core::old_copy::watch::{Facts, Running};

fn host(data: &Scratch) -> Host {
    let (log, keys) = (diary(), FakeKeys::default());
    let plugin = fake("fake_a", "Fake A", "Win+Alt+F1", &log);
    test_host(vec![plugin], &keys, data).0
}

fn see(host: &mut Host, installed: Option<&str>, running: Option<(&str, &str, u32)>) {
    FACTS.set(Some(Facts {
        present: installed.is_some(),
        installed: installed.map(str::to_string),
        running: running.map(|(version, folder, process)| Running {
            process,
            version: version.to_string(),
            folder: folder.to_string(),
            installed: folder == "Fleet",
        }),
        ..Facts::default()
    }));
    host.look_at_the_other_update();
    FACTS.set(None);
}

#[test]
fn an_old_fleet_from_downloads_is_told_once_for_each_start() {
    let data = Scratch::new("old-copy-fleet");
    let mut host = host(&data);
    see(&mut host, Some("0.23.0"), Some(("0.23.0", "Fleet", 1)));
    assert!(queued(&host).is_empty());

    // WinCraft starts again and still knows the version.
    let mut host = self::host(&data);
    see(&mut host, None, Some(("0.5.0", "Downloads", 2)));
    see(&mut host, None, Some(("0.5.0", "Downloads", 2)));
    let told = queued(&host);
    assert_eq!(told.len(), 1);
    assert_eq!(
        words(&told[0]),
        (
            "You are using an old Fleet: 0.5.0".to_string(),
            "Your last version was 0.23.0. This copy runs from Downloads.".to_string(),
            "Install the newest"
        )
    );
    host.told_closed(false);
    see(&mut host, None, Some(("0.5.0", "Downloads", 2)));
    assert!(queued(&host).is_empty(), "closed");
    see(&mut host, None, None);
    see(&mut host, None, Some(("0.5.0", "Downloads", 3)));
    assert_eq!(queued(&host).len(), 1, "started again");
    // The right one runs: nothing is left to say.
    see(&mut host, Some("0.23.0"), Some(("0.23.0", "Fleet", 4)));
    assert!(queued(&host).is_empty());

    see(&mut host, Some("0.23.0"), Some(("0.5.0", "Downloads", 5)));
    assert_eq!(words(&queued(&host)[0]).2, "Open the installed one");
}

#[test]
fn the_words_of_the_other_notices() {
    assert_eq!(
        words(&Told::Gone("Fleet")),
        (
            "Fleet was removed from this PC".to_string(),
            "Its file is gone from its folder. Windows Security may have removed it: see Protection history.".to_string(),
            "Install"
        )
    );
    let data = Scratch::new("old-copy-mine");
    let mut host = host(&data);
    host.tell_of_this_copy(false);
    assert!(queued(&host).is_empty(), "as new as any");
    as_old(false, || host.tell_of_this_copy(false));
    assert_eq!(
        words(&queued(&host)[0]),
        (
            "This is an old WinCraft: 0.24.2.".to_string(),
            "You used 0.25.0 before.".to_string(),
            "Install the newest"
        )
    );
    // Fleet says it in its own window.
    let data = Scratch::new("old-copy-own-window");
    let mut fleet = self::host(&data);
    as_app(&crate::FLEET, || {
        as_old(false, || fleet.tell_of_this_copy(false));
    });
    assert!(queued(&fleet).is_empty());
}

/// The notice of an old Fleet as a picture, to look at. Run by hand; it goes
/// to `target/shots/old-copy`.
#[test]
#[ignore]
fn old_copy_notice_picture() {
    let data = Scratch::new("old-copy-picture");
    let mut host = host(&data);
    see(&mut host, Some("0.23.0"), None);
    see(&mut host, None, Some(("0.5.0", "Downloads", 2)));
    let tokens = crate::core::theme::Tokens::dark();
    let message = queued(&host)[0].message();
    let (canvas, _) = crate::core::notice::render(&message, 1.75, &tokens);
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/target/shots/old-copy/notice-dark.png"
    );
    let image = canvas.into_image();
    test_canvas::save_card(
        std::path::Path::new(file),
        image.width as usize,
        &image.pixels,
        tokens.window_bg,
    );
}
