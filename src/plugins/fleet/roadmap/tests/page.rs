//! The page as it is drawn: nothing leaves its card at any width and text
//! size, and what a click opens.

use std::path::Path;

use egui::{vec2, Pos2, Rect, Ui};

use super::super::read::{Loaded, Texts, FILE, QUEUE};
use super::super::{draw, words, Spot, Stop};
use super::{PLAIN, TRACKS};
use crate::core::clock::now_ms;
use crate::core::config::ThemeChoice;
use crate::core::theme::Tokens;
use crate::core::ui_bridge::{self, Bridge};
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::rows::Look;
use crate::plugins::fleet::tests::screen::{Painted, Screen};
use crate::plugins::fleet::window::{DeckUi, Pick};
use crate::plugins::fleet::{demo, scale, Settings};

pub const HOME: &str = "C:\\code\\weather-api";

/// The page alone, on a sheet of its own size.
pub struct Sheet {
    pub screen: Screen,
    pub state: DeckUi,
    pub percent: u32,
    pub now: u64,
    bridge: Bridge,
}

/// What is read of a roadmap and one goal plan.
pub fn loaded(roadmap: &str, goal: Option<&str>, now: u64) -> Loaded {
    let texts = Texts {
        roadmap,
        version: None,
        goal,
        queue: None,
        log: None,
    };
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);
    Loaded::of(Path::new(HOME), &texts, at)
}

impl Sheet {
    pub fn new(width: f32, percent: u32, mode: ThemeChoice) -> Self {
        let now = now_ms();
        let (mut state, _, _) = demo::picture("parts", now);
        let Some(Pick::Chat(id)) = state.selected.clone() else {
            panic!("the scene picks a chat");
        };
        state.page.chat = Some(id);
        state.page.page = Page::Roadmap;
        Self {
            screen: Screen::sized(mode, vec2(width, 1500.0)),
            state,
            percent,
            now,
            bridge: ui_bridge::create(),
        }
    }

    /// The same page with another roadmap and goal plan.
    pub fn goal(mut self, roadmap: &str, goal: Option<&str>) -> Self {
        let loaded = loaded(roadmap, goal, self.now);
        self.state.page.roadmap.set(HOME, Some(loaded));
        self
    }

    /// The same page with other files.
    pub fn with(mut self, roadmap: &str, queue: Option<&str>, log: Option<&str>) -> Self {
        let texts = Texts {
            roadmap,
            version: None,
            goal: None,
            queue,
            log,
        };
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_millis(self.now);
        let loaded = Loaded::of(Path::new(HOME), &texts, at);
        self.state.page.roadmap.set(HOME, Some(loaded));
        self
    }

    fn run(&mut self, of: impl FnOnce(&mut Screen, &mut dyn FnMut(&mut Ui)) -> Painted) -> Painted {
        let Self {
            screen,
            state,
            percent,
            now,
            bridge,
        } = self;
        let factor = *percent as f32 / 100.0;
        let mut draw = |ui: &mut Ui| {
            let tokens = Tokens::get(ui.ctx());
            let look = Look {
                tokens: &tokens,
                settings: &Settings::default(),
                now: *now,
                clock: None,
                shares: &Default::default(),
                find: &state.find.needle(),
                agents: &Default::default(),
            };
            let whole = ui.max_rect();
            ui.painter().rect_filled(whole, 0.0, tokens.window_bg);
            scale::show(ui, "page", whole, factor, |ui| {
                draw::show(ui, ui.max_rect(), &look, state, &bridge.to_host);
            });
        };
        of(screen, &mut draw)
    }

    pub fn paint(&mut self) -> Painted {
        self.run(|screen, mut draw| screen.settle(&mut draw))
    }

    pub fn frame(&mut self) -> Painted {
        self.run(|screen, mut draw| screen.frame(Vec::new(), &mut draw))
    }

    pub fn click(&mut self, at: Pos2) -> Painted {
        self.run(|screen, mut draw| screen.click(at, &mut draw));
        self.paint()
    }

    /// Where a stop is, in points of the window.
    pub fn place(&self, stop: &Stop) -> Rect {
        let mut spots = self.spots().iter();
        let spot = spots.find(|spot| spot.stop == *stop);
        let rect = spot.unwrap_or_else(|| panic!("{stop:?} is not there")).rect;
        let factor = self.percent as f32 / 100.0;
        Rect::from_min_max(
            (rect.min.to_vec2() * factor).to_pos2(),
            (rect.max.to_vec2() * factor).to_pos2(),
        )
    }

    pub fn spots(&self) -> &[Spot] {
        &self.state.page.roadmap.stops
    }

    fn check(&mut self, what: &str) {
        let painted = self.paint();
        assert_eq!(painted.clashes(), [], "{what}");
        assert!(painted.cut.is_empty(), "{what}: {:?}", painted.cut);
        assert!(painted.smallest >= 12.0, "{what}: {}", painted.smallest);
        let cards = self
            .spots()
            .iter()
            .filter(|spot| matches!(spot.stop, Stop::Stage(..) | Stop::Task(..)));
        let cards: Vec<Rect> = cards.map(|spot| self.place(&spot.stop)).collect();
        assert!(!cards.is_empty(), "{what}");
        for (at, one) in cards.iter().enumerate() {
            assert!(
                one.left() >= 0.0 && one.right() <= self.screen.size.x,
                "{what}"
            );
            for other in &cards[at + 1..] {
                let both = one.intersect(*other);
                assert!(!both.is_positive(), "{what}: {one:?} {other:?}");
            }
        }
        for (text, rect) in &painted.rects {
            if text == words::HERE {
                continue;
            }
            if let Some(card) = cards.iter().find(|card| card.contains(rect.center())) {
                let room = card.expand(0.5);
                assert!(
                    room.contains_rect(*rect),
                    "{what}: {text:?} leaves its card"
                );
            }
        }
    }
}

/// A roadmap of one track with many stages, long words among them.
pub fn many() -> String {
    let mut text = String::from("# Roadmap\n\n");
    let names = [
        "Small steps",
        "Donaudampfschifffahrtsgesellschaft",
        "A name that goes on for much longer than any card is wide, and then some",
        "Maps",
        "\u{41f}\u{430}\u{43d}\u{435}\u{43b}\u{44c} \u{441}\u{43f}\u{43e}\u{441}\u{442}\u{435}\u{440}\u{435}\u{436}\u{435}\u{43d}\u{43d}\u{44f}",
    ];
    for at in 0..24 {
        let status = match at {
            0..14 => "done, 2026-11-20",
            14 => "current",
            15 => "built; a check is open: by hand",
            16 | 17 => "planned",
            _ => "draft",
        };
        let name = names[at % names.len()];
        text.push_str(&format!("## Stage {at}: {name}\nStatus: {status}\n"));
        text.push_str("Goal: Everybody finds what they look for without a question to anybody else, also at night and on a slow line.\nDone when:\n");
        for point in 0..(at % 14) {
            let tick = if at < 14 || point < 2 { "[x]" } else { "[ ]" };
            text.push_str(&format!("- {tick} Point {point} holds on every screen\n"));
        }
        text.push('\n');
    }
    text
}

const LONG_QUEUE: &str = "## Queue\n\n### Q1201. Donaudampfschifffahrtsgesellschaftskapit\u{e4}n and everything that goes with the name, also on a very narrow page\n\
    - Stage: PL12 'Long'\n- Size: M\n- State: ready\n\n### Q3. Short\n- State: held by a session with a really long name that nobody can read since 2026-12-01 10:00\n\n\
    ### Q4. Odd\n- State: who knows\n";

#[test]
fn nothing_leaves_its_card_at_any_width_and_text_size() {
    for width in [420.0, 700.0, 950.0, 1400.0] {
        for percent in [100, 150] {
            let sheet = || Sheet::new(width, percent, ThemeChoice::Dark);
            let what = format!("{width} at {percent}%");
            sheet().check(&what);
            sheet().with(&many(), Some(LONG_QUEUE), None).check(&what);
            sheet().with(TRACKS, None, None).check(&what);
        }
    }
}

#[test]
fn the_page_says_what_the_files_say() {
    let mut sheet = Sheet::new(950.0, 100, ThemeChoice::Dark);
    let painted = sheet.paint();
    for words in [
        "Version 4 \u{b7} changed today at",
        "The forecast is on every phone",
        "75%",
        "9 of 12",
        "3 of 6 stages done",
        "1 of 4 stages done",
        "Done 5/5",
        "2 of 4 points",
        "Next \u{b7} 3 points",
        "Next \u{b7} 4 points",
        "Stage W4: Forecast on the phone",
        "waits for you: task 2",
        "Q14Larger letters for the week",
        "Stage W4 \u{b7} small",
        "Weather app \u{b7} 40 min",
        "yesterday",
        "3 days ago",
    ] {
        assert!(painted.has(words), "{words:?}: {:?}", painted.texts);
    }
    assert_eq!(
        painted.texts.iter().filter(|t| *t == words::HERE).count(),
        2
    );
    assert_eq!(
        painted.texts.iter().filter(|t| *t == words::LATER).count(),
        2
    );
}

#[test]
fn a_missing_part_is_left_out_and_an_odd_one_has_a_sentence() {
    let sheet = || Sheet::new(950.0, 100, ThemeChoice::Dark);
    let painted = sheet().with(TRACKS, None, None).paint();
    assert!(!painted.has(words::GOAL) && !painted.has(words::LANES[0]));
    assert!(
        painted.has(words::LANES[2]),
        "the user's own tasks are there"
    );
    let changed = ["Changed today", "Changed 20 Dec"];
    assert!(changed.iter().any(|words| painted.has(words)));
    let mut odd = sheet().with(
        "# Nothing\n",
        Some("a letter"),
        Some("## Q1. A\n- Taken: now\n"),
    );
    let painted = odd.paint();
    let sentences = [words::NO_STAGES, words::NO_QUEUE, words::NO_LOG];
    for sentence in sentences {
        let sentence = crate::core::app::app().list_words(sentence);
        assert!(painted.has(&sentence), "{sentence}: {:?}", painted.texts);
    }
    let button = odd.place(&Stop::Unread(1)).center();
    odd.click(button);
    assert_eq!(odd.state.page.opened, [(Path::new(HOME).join(QUEUE), 1)]);
    let strange = sheet().with(PLAIN, Some(LONG_QUEUE), None).paint();
    assert!(strange.has("the state of 1 task in the queue."));
}

#[test]
fn a_click_opens_what_it_is_on() {
    let mut sheet = Sheet::new(1000.0, 115, ThemeChoice::Dark);
    let painted = sheet.paint();
    assert!(painted.has(words::YOU_ARE));
    let at = |sheet: &Sheet, stop: Stop| sheet.place(&stop).center();
    let place = at(&sheet, Stop::Stage(1, "A3".into()));
    let painted = sheet.click(place);
    assert!(painted.has("Stage A3: Risky steps ask you") && painted.has(words::YOU_PICKED));
    assert!(painted.has("No answer in a day means no"));
    let place = at(&sheet, Stop::File);
    sheet.click(place);
    let place = at(&sheet, Stop::Task(0, 0));
    sheet.click(place);
    let place = at(&sheet, Stop::Board);
    sheet.click(place);
    let home = Path::new(HOME);
    let opened = &sheet.state.page.opened;
    assert_eq!(opened[0], (home.join(FILE), 1));
    assert_eq!(opened[1].0, home.join(QUEUE));
    assert!(opened[1].1 > 1, "at the task's line");
    let links = &sheet.state.page.roadmap.links;
    assert_eq!(*links, ["https://claude.ai/artifact/0000demo0000"]);
    let place = at(&sheet, Stop::Stage(0, "W4".into()));
    sheet.click(place);
    let place = at(&sheet, Stop::Point(2, 2));
    sheet.click(place);
    assert_eq!(sheet.state.page.page, Page::Tasks);
    let open = sheet.state.page.walk.open.get(home).copied();
    assert_eq!(open, Some(2), "the task is open on the page Tasks");
}

#[test]
fn no_board_no_button() {
    let mut sheet = Sheet::new(700.0, 100, ThemeChoice::Light).with(TRACKS, None, None);
    let painted = sheet.paint();
    assert!(!painted.has(words::BOARD) && painted.has(words::FILE));
}

#[test]
fn a_long_list_ends_with_the_number_of_the_rest() {
    let queue: String = (1..=9)
        .map(|at| format!("### Q{at}. Task {at}\n- State: ready\n"))
        .collect();
    let queue = format!("## Queue\n{queue}");
    let mut sheet = Sheet::new(950.0, 100, ThemeChoice::Dark).with(PLAIN, Some(&queue), None);
    let painted = sheet.paint();
    assert!(painted.has("Q4Task 4") && !painted.has("Q5Task 5") && painted.has("5 more"));
    let place = sheet.place(&Stop::More(0)).center();
    sheet.click(place);
    assert_eq!(sheet.state.page.opened, [(Path::new(HOME).join(QUEUE), 10)]);
}
