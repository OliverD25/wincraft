//! More chats in one view: the list of the design's section 31, with its
//! invented names, is as high as the drawing says, and the two buttons that
//! share a line and the servers work by mouse and keys.

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{vec2, Key};

use super::deck::Deck;
use super::draw_rows::line_of;
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::rows::{self, ROW, ROW_TWO};
use crate::plugins::fleet::servers::{self, jobs::Job, server_pick, Runner};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{sections, Settings};

struct Fake;

impl Runner for Fake {
    fn run(&self, host: &str, _script: &str) -> Result<String, String> {
        if host.ends_with("gone") {
            return Err("no route to host".into());
        }
        Ok("NOW 100\nCPU 34\nMEM 1000 390\nSAME a b 1 2\nDONE\n".to_string())
    }
}

/// A chat of the drawing: its name, its time in minutes, its text and
/// whether it is a fork of the one above.
type Drawn = (&'static str, u64, &'static str, bool);

const HOUR: u64 = 60;
const DAY: u64 = 24 * HOUR;

const GROUPS: [(&str, &[Drawn]); 4] = [
    (
        "Favorites",
        &[
            (
                "Garden shop",
                4,
                "The photo page passed its review. Merging it now.",
                false,
            ),
            (
                "Garden shop design",
                13 * HOUR,
                "The new icons are on the page.",
                true,
            ),
            ("Law library", 8, "Running the tests", false),
            (
                "News desk",
                6 * HOUR,
                "Runs on server 2: news agents",
                false,
            ),
            (
                "City news site",
                3 * HOUR,
                "The privacy page is corrected.",
                true,
            ),
            ("Power alerts", 5 * HOUR, "The night run is done.", false),
            ("Job search", 7 * HOUR, "The salary check is set.", false),
            ("Review reader", DAY, "", false),
            (
                "Workshop app",
                12 * HOUR,
                "Your answer about fabric prices is saved.",
                false,
            ),
            (
                "Workshop design",
                13 * HOUR,
                "Nothing needs a correction.",
                true,
            ),
        ],
    ),
    (
        "New ideas",
        &[
            ("3D room planner", DAY, "Both labels are checked.", false),
            ("Family tree", 6 * HOUR, "", false),
            ("Quest game", DAY, "The reader works.", false),
            ("Document helper", DAY, "Runs 6 jobs on server 1", false),
            (
                "Talking pictures",
                DAY,
                "The board has no new cards.",
                false,
            ),
            ("Clone plan", DAY, "", false),
            (
                "Sewing patterns",
                21,
                "Which of the two sizes is right?",
                false,
            ),
        ],
    ),
    (
        "Other",
        &[
            ("Tray tools", 2 * HOUR, "The new version is out.", false),
            (
                "Tray tools design",
                2 * HOUR,
                "Section 30 is up to date.",
                true,
            ),
        ],
    ),
    (
        "Service",
        &[
            (
                "My website",
                17 * HOUR,
                "The page and its demo are live.",
                false,
            ),
            ("Settings and skills", 16 * HOUR, "No new cards.", false),
            ("Home servers", DAY, "Runs 2 jobs on server 1", false),
            (
                "PC setup",
                7 * HOUR,
                "That message is from my restart.",
                false,
            ),
            (
                "Template library",
                4 * HOUR,
                "The change is in the library.",
                false,
            ),
        ],
    ),
];

fn mark(name: &str) -> Mark {
    match name {
        "Garden shop" | "Law library" => Mark::Working,
        "News desk" | "Document helper" | "Home servers" => Mark::ServerJob(true),
        "Sewing patterns" => Mark::AsksYou,
        _ => Mark::Idle(Age::Fresh),
    }
}

fn chats() -> Vec<Chat> {
    let mut all: Vec<Chat> = Vec::new();
    let mut parent = String::new();
    for (group, chats) in GROUPS {
        for (name, minutes, words, is_fork) in chats {
            let at = all.len();
            let id = format!("d{at:03}");
            let folder = format!(r"E:\work\{group}");
            all.push(Chat {
                title: name.to_string(),
                mark: mark(name),
                since: Some(NOW - minutes * MIN),
                text: (!words.is_empty()).then(|| words.to_string()),
                window: Some((1000 + at as isize).into()),
                parent: is_fork.then(|| parent.as_str().into()),
                branch: None,
                ..chat(&id, Some(&folder), at as u64 + 1)
            });
            if !is_fork {
                parent = id;
            }
        }
    }
    for at in 0..2 {
        all.push(Chat {
            window: Some((2000 + at).into()),
            ..cold(&format!("cold{at}"), Some(r"E:\work\Other"), 100)
        });
    }
    all.extend((0..118).map(|at| chat(&format!("away{at}"), Some(r"E:\work\Other"), 200)));
    all
}

fn jobs(server: &str, count: usize) -> impl Iterator<Item = Job> + '_ {
    (0..count).map(move |at| Job {
        server: server.into(),
        name: format!("job {at}"),
        ..Job::default()
    })
}

/// The drawing's list in a window of `width`, with the servers `names`.
pub(super) fn drawn(names: &[&str], one_line: bool, width: f32) -> Deck {
    let settings = Settings {
        only_open: true,
        one_line,
        ..Settings::default()
    };
    let mut deck = Deck::new(chats(), settings);
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 1200.0));
    deck.state.servers = servers::Deck::with_runner(Arc::new(Fake));
    let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    deck.state.servers.tick(&names, Arc::new(|| {}));
    let start = Instant::now();
    while deck
        .state
        .servers
        .views()
        .iter()
        .any(|(_, view)| view.checked.is_none())
    {
        assert!(start.elapsed() < Duration::from_secs(5), "the fake answers");
        std::thread::sleep(Duration::from_millis(20));
    }
    let counts = [9, 3, 2];
    let all = names.iter().zip(counts);
    deck.state.servers.jobs = all.flat_map(|(name, count)| jobs(name, count)).collect();
    deck.settle();
    deck
}

pub(super) const THREE: [&str; 3] = ["server 1", "server 2", "server 3"];

/// Where the list ends: the lower edge of the servers' line.
fn end(painted: &Painted) -> f32 {
    painted.at("server 1 \u{b7}").y + sections::END_LINE / 2.0
}

#[test]
fn the_drawings_list_is_as_high_as_the_drawing_says() {
    for (one_line, wanted) in [(false, 1020.0), (true, 732.0)] {
        let mut deck = drawn(&THREE, one_line, 820.0);
        let painted = deck.settle();
        assert!(deck.state.parts.one_bar);
        let chats = deck.lines();
        let chats = chats.iter().filter(|line| matches!(line, Line::Chat(_)));
        assert_eq!(chats.count(), 24);
        for words in ["Cold chats 2", "Add a chat\u{2026} 118", "9 jobs"] {
            assert!(painted.has(words), "{words}: {:?}", painted.texts);
        }
        assert!(painted.has("server 2 \u{b7} 3") && painted.has("server 3 \u{b7} 2"));
        let high = end(&painted);
        println!("LIST HEIGHT: {high}, one line: {one_line}");
        assert!((high - wanted).abs() <= 12.0, "{high} and not {wanted}");
        assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    }
}

#[test]
fn every_status_gives_a_row_the_same_height() {
    let marks = [
        Mark::NeedsApproval,
        Mark::AsksYou,
        Mark::Working,
        Mark::WaitsOnServer,
        Mark::ServerJob(true),
        Mark::ServerJob(false),
        Mark::DoneNotSeen,
        Mark::Idle(Age::Fresh),
    ];
    for (one_line, wanted) in [(false, ROW_TWO), (true, ROW)] {
        let settings = Settings {
            one_line,
            ..Settings::default()
        };
        for mark in marks {
            for text in [None, Some("Reading the files".to_string())] {
                let mut line = line_of(chat("a", None, 1));
                (line.chat.mark, line.chat.text) = (mark, text);
                let line = Line::Chat(Box::new(line));
                assert_eq!(rows::height(&line, false, settings.two_lines()), wanted);
            }
        }
    }
}

#[test]
fn cold_chats_and_add_a_chat_are_two_buttons_on_one_line() {
    let mut deck = drawn(&THREE, false, 820.0);
    let painted = deck.settle();
    let (cold, add) = (
        painted.at("Cold chats 2"),
        painted.at("Add a chat\u{2026} 118"),
    );
    assert_eq!(cold.y, add.y, "one line");
    assert!(cold.x < add.x);
    assert!(deck.rest(cold, 15).has("2 chats \u{b7}"), "the ages");
    assert!(deck.rest(add, 15).has("118 not shown"), "the full words");

    let opened = deck.click(add);
    assert!(deck.state.add_open && !deck.state.saved.cold_open);
    assert!(deck.settle().has("Chat away0"), "{:?}", opened.texts);
    let line = deck.settle().at("Add a chat\u{2026} 118");
    deck.click(line);
    assert!(!deck.state.add_open);

    deck.click(cold);
    assert!(deck.state.saved.cold_open && !deck.state.add_open);
    let painted = deck.settle();
    let own = painted.at("Add a chat\u{2026} (118 not shown)");
    let last = painted.at("Chat cold1").y.max(painted.at("Chat cold0").y);
    assert!(own.y > last, "its own line under the cold chats");
    deck.click(painted.at("Cold chats 2"));
    assert!(!deck.state.saved.cold_open);
}

#[test]
fn the_arrow_keys_stop_at_both_buttons_and_at_every_server() {
    let mut deck = drawn(&THREE, false, 820.0);
    deck.key(Key::End);
    let picks = [
        server_pick("server 3"),
        server_pick("server 2"),
        server_pick("server 1"),
        Pick::Add,
        Pick::Cold,
    ];
    for pick in &picks {
        assert_eq!(deck.state.selected.as_ref(), Some(pick));
        deck.key(Key::ArrowUp);
    }
    for pick in picks.iter().rev() {
        deck.key(Key::ArrowDown);
        assert_eq!(deck.state.selected.as_ref(), Some(pick));
    }
    deck.state.selected = Some(Pick::Add);
    deck.key(Key::Enter);
    assert!(deck.state.add_open);
    deck.key(Key::Enter);
    deck.key(Key::ArrowUp);
    deck.key(Key::Enter);
    assert!(deck.state.saved.cold_open);
}

#[test]
fn the_servers_go_on_in_a_second_line_where_one_has_no_room() {
    let mut deck = drawn(&THREE, false, 230.0);
    let painted = deck.settle();
    let (first, last) = (painted.at("server 1 \u{b7}"), painted.at("server 3"));
    assert_eq!(last.y, first.y + sections::END_LINE);
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
}

#[test]
fn a_server_that_does_not_answer_is_grey_and_says_so() {
    let mut deck = drawn(&["server 1", "gone"], false, 820.0);
    let painted = deck.settle();
    assert!(painted.has("gone \u{b7} offline"), "{:?}", painted.texts);
    let at = painted.at("gone");
    assert!(deck.rest(at, 15).has("offline"));
    deck.click(at);
    assert_eq!(
        deck.state.news.tab,
        crate::plugins::fleet::news::Tab::Servers
    );
}

#[test]
fn a_servers_details_are_in_its_hover_panel() {
    let mut deck = drawn(&THREE, false, 820.0);
    let at = deck.settle().at("server 1 \u{b7}");
    let painted = deck.rest(at, 15);
    assert!(painted.has("9 jobs from"), "{:?}", painted.texts);
}
