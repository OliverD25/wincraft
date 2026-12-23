//! How long one Fleet frame takes with a full list. Ignored: run by
//! hand with `cargo test --release frame_cost -- --ignored --nocapture`.

use super::deck::Deck;
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::{demo, Settings};

/// The same list of 130 chats alone and beside the page of a picked chat.
#[test]
#[ignore]
fn frame_cost_in_two_parts() {
    let now = crate::core::clock::now_ms();
    for right_part in [false, true] {
        let (state, engine, _) = demo::picture("parts", now);
        let mut deck = Deck::new(Vec::new(), Settings::default());
        deck.now = now;
        deck.state = state;
        let some = deck.state.chats.clone();
        for copy in 1..11 {
            let more = some.iter().cloned().map(|mut chat| {
                chat.id = format!("{}{copy}", chat.id.key()).into();
                chat
            });
            deck.state.chats.extend(more);
        }
        deck.state.page.engine = Some(engine);
        deck.settings.right_part = right_part;
        deck.screen = Screen::sized(ThemeChoice::Dark, egui::vec2(1463.0, 1598.0));
        deck.settle();
        let n = 300;
        let began = std::time::Instant::now();
        for _ in 0..n {
            deck.frame(Vec::new());
        }
        let ms = began.elapsed().as_secs_f64() * 1000.0 / f64::from(n);
        let chats = deck.state.chats.len();
        println!("FRAME COST: {ms:.3} ms, {chats} chats, right part: {right_part}");
    }
}

#[test]
#[ignore]
fn frame_cost() {
    let folders = [r"E:\a\Alpha", r"E:\b\Beta", r"E:\c\Gamma", r"E:\d\Delta"];
    let chats: Vec<Chat> = (0..40)
        .map(|i| {
            let mut c = chat(&format!("c{i}"), Some(folders[i % 4]), i as u64 + 1);
            c.mark = if i % 3 == 0 {
                Mark::Working
            } else {
                Mark::DoneNotSeen
            };
            c.window = Some((1000 + i as isize).into());
            c.text = Some(format!("Reading the files of part {i}, then the tests"));
            c.branch = Some("main".into());
            c
        })
        .collect();
    let mut deck = Deck::new(chats, Settings::default());
    deck.settle();
    let n = 300;
    let began = std::time::Instant::now();
    for _ in 0..n {
        deck.frame(Vec::new());
    }
    let ms = began.elapsed().as_secs_f64() * 1000.0 / f64::from(n);
    println!("FRAME COST: {ms:.3} ms per frame");
}

/// A task of 200 steps, open on the Tasks page. The time of a frame is the
/// middle one of 600, so other work on the PC changes it little.
#[test]
#[ignore]
fn frame_cost_of_a_long_task() {
    for percent in [100, 200] {
        let mut deck = super::mark_text::long_task(200, percent);
        for marked in [false, true] {
            if marked {
                super::mark_text::mark_all(&mut deck);
            }
            let mut frames: Vec<f64> = (0..600)
                .map(|_| {
                    let began = std::time::Instant::now();
                    deck.frame(Vec::new());
                    began.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            frames.sort_by(f64::total_cmp);
            let ms = frames[300];
            println!("FRAME COST: {ms:.3} ms, 200 steps, {percent}%, marked: {marked}");
        }
    }
}

/// A list of 200 chats in four groups, in a window as tall as a monitor
/// and in one that shows every row. The middle one of 600 frames.
#[test]
#[ignore]
fn frame_cost_of_200_chats() {
    let folders = [r"E:\a\Alpha", r"E:\b\Beta", r"E:\c\Gamma", r"E:\d\Delta"];
    let chats: Vec<Chat> = (0..200)
        .map(|i| {
            let mut c = chat(&format!("c{i}"), Some(folders[i % 4]), i as u64 + 1);
            c.mark = [Mark::Working, Mark::DoneNotSeen, Mark::Idle(Age::Fresh)][i % 3];
            c.window = Some((1000 + i as isize).into());
            c.text = Some(format!("Reading the files of part {i}, then the tests"));
            c.jobs = i % 5;
            c
        })
        .collect();
    for (rows, settings) in [
        ("two lines", Settings::default()),
        (
            "one line",
            Settings {
                one_line: true,
                ..Settings::default()
            },
        ),
        (
            "only names",
            Settings {
                text: false,
                ..Settings::default()
            },
        ),
    ] {
        for height in [1598.0, 7200.0] {
            let mut deck = Deck::new(chats.clone(), settings.clone());
            deck.screen = Screen::sized(ThemeChoice::Dark, egui::vec2(456.0, height));
            deck.settle();
            let mut frames: Vec<f64> = (0..600)
                .map(|_| {
                    let began = std::time::Instant::now();
                    deck.frame(Vec::new());
                    began.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            frames.sort_by(f64::total_cmp);
            println!("FRAME COST: {:.3} ms, {rows}, {height} high", frames[300]);
        }
    }
}

/// 200 chats of the list with 60 sub-sessions that are not in it, three
/// under every tenth chat: a frame, and building the lines. The middle one
/// of 600.
#[test]
#[ignore]
fn frame_cost_with_sub_sessions() {
    let middle = |mut times: Vec<f64>| {
        times.sort_by(f64::total_cmp);
        times[times.len() / 2]
    };
    let folders = [r"E:\a\Alpha", r"E:\b\Beta", r"E:\c\Gamma", r"E:\d\Delta"];
    let mut chats: Vec<Chat> = (0..200)
        .map(|i| {
            let mut c = chat(&format!("c{i}"), Some(folders[i % 4]), i as u64 + 1);
            c.mark = [Mark::Working, Mark::DoneNotSeen, Mark::Idle(Age::Fresh)][i % 3];
            c.window = Some((1000 + i as isize).into());
            c.text = Some(format!("Reading the files of part {i}, then the tests"));
            c
        })
        .collect();
    chats.extend((0..60).map(|i| {
        let mut c = fork(&format!("s{i}"), &format!("c{}", i / 3 * 10), 300);
        c.since = Some(NOW - i as u64 * DAY_MS / 8);
        c.text = Some(format!("Last: The answer of part {i}"));
        c
    }));
    let settings = Settings {
        only_open: true,
        ..Settings::default()
    };
    for height in [1598.0, 7600.0] {
        let mut deck = Deck::new(chats.clone(), settings.clone());
        deck.screen = Screen::sized(ThemeChoice::Dark, egui::vec2(456.0, height));
        deck.settle();
        let frames = (0..600).map(|_| {
            let began = std::time::Instant::now();
            deck.frame(Vec::new());
            began.elapsed().as_secs_f64() * 1000.0
        });
        let ms = middle(frames.collect());
        println!("FRAME COST: {ms:.3} ms, 60 sub-sessions, {height} high");
    }
    let view = View {
        only_open: true,
        saved: arrange(&Saved::default(), &chats, NOW, DAY_MS),
        ..View::default()
    };
    let built = (0..600).map(|_| {
        let began = std::time::Instant::now();
        let lines = lines(&chats, &Archived::new(), &view, NOW);
        assert!(lines.len() > 200);
        began.elapsed().as_secs_f64() * 1_000_000.0
    });
    println!("LINES: {:.0} us", middle(built.collect()));
}
