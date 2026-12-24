//! Pictures of the page to look at, and how long a frame of it takes. By
//! hand; `roadmap_pictures` writes to `target/shots/roadmap`.

use std::path::Path;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use super::super::read::{read, Cache};
use super::page::{many, Sheet, HOME};
use super::PLAIN;
use crate::core::app::tests::as_app;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::tests::canvas::Canvas;
use crate::plugins::fleet::tests::pictures::{deck, save};

const FOLDER: &str = "target/shots/roadmap";

fn paint(folder: &str, name: &str, mut sheet: Sheet) {
    sheet.screen.canvas = Some(Canvas::new(1.0));
    as_app(&crate::FLEET, || {
        sheet.paint();
        sheet.screen.canvas.iter_mut().for_each(|c| c.on = true);
        sheet.frame();
    });
    let canvas = sheet.screen.canvas.take().expect("a canvas");
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    std::fs::create_dir_all(&folder).expect("the folder");
    canvas.save(&folder.join(format!("{name}.png")));
}

#[test]
#[ignore]
fn roadmap_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    for (mode, size, percent) in [
        (dark, [1463.0, 1598.0], 115),
        (light, [1463.0, 1598.0], 115),
        (dark, [1463.0, 1600.0], 150),
    ] {
        let mut deck = deck("parts", mode, Some(size));
        deck.settings.page_text = percent;
        deck.state.page.page = Page::Roadmap;
        as_app(&crate::FLEET, || save("roadmap", "window", mode, deck));
    }
    let last = "# Goal plan G2 'The forecast is right for every town'\n> **\u{2705} Finished {day}** \u{b7} **8 of 8 tasks done**\n";
    let before = SystemTime::now() - std::time::Duration::from_secs(3 * 86_400);
    let day = crate::core::clock::local_iso(before)[..10].to_string();
    let last = last.replace("{day}", &day);
    let one = super::now::stages(&["Forecast on the phone"]);
    let three = super::now::stages(&["Forecast on the phone", "Warnings by message", "Maps"]);
    for (name, mode, roadmap, goal) in [
        ("no-goal", light, &one, Some(&last[..])),
        ("several-stages", dark, &three, None),
    ] {
        let mut deck = deck("parts", mode, Some([1463.0, 1598.0]));
        deck.state.page.page = Page::Roadmap;
        let loaded = super::page::loaded(roadmap, goal, deck.now);
        deck.state.page.roadmap.set(HOME, Some(loaded));
        as_app(&crate::FLEET, || save("roadmap", name, mode, deck));
    }
    let mut copied = deck("parts", light, Some([900.0, 900.0]));
    copied.screen.canvas = Some(Canvas::new(1.0));
    copied.settings.page_text = 150;
    copied.state.page.page = Page::Roadmap;
    let loaded = super::page::loaded(&three, Some(&last), copied.now);
    copied.state.page.roadmap.set(HOME, Some(loaded));
    copied.settle();
    copied.state.page.focused = true;
    for key in [egui::Key::Home, egui::Key::ArrowDown, egui::Key::Enter] {
        copied.key(key);
    }
    as_app(&crate::FLEET, || save("roadmap", "copied", light, copied));
    let page = Sheet::new(420.0, 115, dark).goal(&three, Some(&last));
    paint(FOLDER, "page-no-goal-420", page);
    let sheet = |width, percent, mode| Sheet::new(width, percent, mode);
    paint(FOLDER, "page-narrow-420", sheet(420.0, 100, dark));
    let page = sheet(1100.0, 100, light).with(&many(), None, None);
    paint(FOLDER, "page-no-tracks-24-stages", page);
    let page = sheet(1000.0, 100, dark).with(PLAIN, Some("a letter"), None);
    paint(FOLDER, "page-queue-unread", page);
    let page = sheet(1000.0, 100, light).with("# Nothing\n", None, None);
    paint(FOLDER, "page-roadmap-unread", page);
}

/// The pages of real projects, into a private folder: `FLEET_ROADMAPS` as in
/// `real`, `FLEET_SHOTS` a folder outside of the repository.
#[test]
#[ignore]
fn real_roadmap_pictures() {
    let folder = std::env::var("FLEET_SHOTS").expect("FLEET_SHOTS names a folder");
    for (at, home) in super::real::homes().iter().enumerate() {
        let found = read(home, &mut Cache::default(), SystemTime::now());
        let mut sheet = Sheet::new(1088.0, 100, ThemeChoice::Dark);
        sheet.screen.size.y = 2200.0;
        let loaded = found.loaded.and_then(Arc::into_inner);
        sheet.state.page.roadmap.set(HOME, loaded);
        paint(&folder, &format!("real-{at}"), sheet);
    }
}

/// The middle one of 600 frames.
#[test]
#[ignore]
fn frame_cost_of_the_roadmap() {
    let mut pages = vec![
        ("demo", Sheet::new(1088.0, 115, ThemeChoice::Dark)),
        (
            "24 stages",
            Sheet::new(1088.0, 115, ThemeChoice::Dark).with(&many(), None, None),
        ),
    ];
    if std::env::var("FLEET_ROADMAPS").is_ok() {
        for home in super::real::homes() {
            let found = read(&home, &mut Cache::default(), SystemTime::now());
            let mut sheet = Sheet::new(1088.0, 115, ThemeChoice::Dark);
            let loaded = found.loaded.and_then(Arc::into_inner);
            sheet.state.page.roadmap.set(HOME, loaded);
            pages.push(("real", sheet));
        }
    }
    for (name, mut sheet) in pages {
        sheet.paint();
        let mut times: Vec<u128> = (0..600)
            .map(|_| {
                let start = Instant::now();
                sheet.frame();
                start.elapsed().as_micros()
            })
            .collect();
        times.sort_unstable();
        let stops = sheet.spots().len();
        println!("{name}: {} us a frame, {stops} stops", times[300]);
    }
}
