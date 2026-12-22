//! What only the window adds to the news: the marks' file, the tray's words
//! and what a closed window keeps.

use deck_engine::view::news::collect::{Item, News};

use super::super::model::Mark;
use super::*;

const NOW: u64 = 1_800_000_000_000;

fn reply(key: &str) -> Item {
    Item {
        key: key.to_string(),
        chat: "local_a".to_string(),
        title: "A chat".to_string(),
        project: None,
        server: None,
        folder: None,
        window: None,
        at: NOW - 60_000,
        text: "Done.".to_string(),
        unseen: true,
        mark: None,
        status: Mark::Unknown,
    }
}

#[test]
fn every_way_to_read_an_item_writes_the_marks_file() {
    let dir = std::env::temp_dir().join(format!("wincraft-news-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("news.json");
    let ways: [fn(&mut NewsUi); 4] = [
        |ui| ui.toggle("r1", NOW),
        |ui| ui.read("r1", NOW),
        |ui| ui.read_chat("local_a", NOW),
        |ui| ui.mark_all(NOW),
    ];
    for read in ways {
        let _ = std::fs::remove_file(&file);
        let mut ui = NewsUi {
            file: Some(file.clone()),
            ..NewsUi::default()
        };
        ui.take(News {
            recent: vec![reply("r1")],
            ..News::default()
        });
        read(&mut ui);
        assert_eq!(ui.count, 0);
        assert!(Marks::load(&file, NOW).has("r1"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_tray_tooltip_adds_the_new_replies() {
    assert_eq!(
        view::tray_tip(true, 2, 4).as_deref(),
        Some("WinCraft \u{2014} 2 chats wait for you, 4 new replies")
    );
    assert_eq!(
        view::tray_tip(true, 0, 1).as_deref(),
        Some("WinCraft \u{2014} 1 new reply")
    );
    assert_eq!(
        view::tray_tip(true, 1, 0).as_deref(),
        Some("WinCraft \u{2014} 1 chat waits for you")
    );
    assert_eq!(view::tray_tip(true, 0, 0), None);
    assert_eq!(view::tray_tip(false, 2, 4), None);
}

#[test]
fn a_closed_window_opens_on_the_chats_again() {
    let mut ui = NewsUi {
        tab: Tab::News,
        ..NewsUi::default()
    };
    ui.only_unseen = true;
    let kept = ui.carry();
    assert_eq!(kept.tab, Tab::Chats);
    assert!(kept.only_unseen);
}
