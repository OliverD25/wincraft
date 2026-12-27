//! The script of a measuring run, on a thread of its own: what is asked of
//! the window, in which order, and the lines with the times. Each step waits
//! for its answer and then a moment more, so the next one meets a window at
//! rest, as a person's key does.

use std::io::Write;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use deck_engine::list::model::Line;
use egui::{pos2, vec2, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase};
use serde_json::json;

use super::meter::{Answer, Effect, Meter};
use super::{ask, go_on_file, own_times, Ask, Plan, SWITCHED};

/// Ctrl as Windows' keyboards have it.
pub const CTRL: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};
const LONGEST: Duration = Duration::from_secs(1);
const LONGEST_WINDOW: Duration = Duration::from_secs(8);
/// A change of a file is seen at the next read, seconds later.
const LONGEST_CHANGE: Duration = Duration::from_secs(15);
const LONGEST_SETTLE: Duration = Duration::from_secs(30);
/// How long a phase waits for the tool to read the memory.
const HOLD: Duration = Duration::from_millis(800);
const REOPENED: usize = 10;
/// As many as the right part can hold: everything after is measured with them.
const TABS: usize = 20;
const KEYS: usize = 50;
const CLICKS: usize = 30;
const WHEELS: usize = 20;
const FRAMES: usize = 15;
const FRAME_GAP: Duration = Duration::from_millis(70);
/// How many files the tool changes in the phase `refresh`.
pub const CHANGES: u32 = 5;
const TYPED: &str = "order price";

/// A key goes down; the keys held with it stay down.
pub fn press(key: Key, modifiers: Modifiers) -> Vec<Event> {
    vec![
        Event::ModifiersChanged(modifiers),
        key_event(key, modifiers, true),
    ]
}

/// The same key and those held with it are let go.
pub fn release(key: Key) -> Vec<Event> {
    vec![
        key_event(key, Modifiers::NONE, false),
        Event::ModifiersChanged(Modifiers::NONE),
    ]
}

fn key_event(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

/// The mouse button at a place goes down or up.
pub fn button(pos: Pos2, pressed: bool) -> Vec<Event> {
    vec![Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }]
}

/// One notch of the mouse wheel, down or up.
pub fn wheel(down: bool) -> Vec<Event> {
    vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, if down { -1.0 } else { 1.0 }),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    }]
}

/// Ten steps one way, ten back: it never comes to the end of the list.
pub fn there(at: usize) -> bool {
    (at / 10).is_multiple_of(2)
}

struct Run<'a> {
    meter: &'a Meter,
    file: Option<std::fs::File>,
    /// Steps done, for a pause that is not always the same.
    steps: u32,
}

/// Runs the plan and ends; the window stays hidden after it.
pub fn run(plan: &Plan, meter: &Meter, ran_ms: f64) {
    let file = std::fs::File::create(&plan.file);
    if let Err(err) = &file {
        log::error!("Fleet: the times cannot be written: {err}");
    }
    let mut run = Run {
        meter,
        file: file.ok(),
        steps: 0,
    };
    run.write(&json!({"name": "start.running", "ms": ran_ms}));
    run.phase("running");
    let (rests_ms, calm) = settle();
    run.write(&json!({"name": "start.settled", "ms": rests_ms, "calm": calm}));
    run.phase("settled");
    std::thread::sleep(HOLD);
    run.open("window.first");
    std::thread::sleep(Duration::from_millis(500));
    if let Some((size, scale)) = meter.window() {
        let wide = (size.x * scale).round();
        let high = (size.y * scale).round();
        run.write(&json!({"fact": "window", "width": wide, "height": high, "scale": scale}));
    }
    run.frames("frame.first");
    if plan.whole {
        run.whole();
    }
    run.phase("used");
    let go_on = go_on_file(&plan.file);
    while !go_on.exists() {
        std::thread::sleep(Duration::from_millis(100));
    }
    ask(Ask::Hide);
    std::thread::sleep(Duration::from_millis(500));
    run.phase("hidden");
}

/// Waits until the app has read what it reads at its start: one and a half
/// seconds with hardly any work. Tells how old the process was when that
/// rest began, and whether it came at all.
fn settle() -> (f64, bool) {
    let began = Instant::now();
    let mut calm = 0;
    let (mut rests_ms, mut before) = own_times();
    while began.elapsed() < LONGEST_SETTLE {
        std::thread::sleep(Duration::from_millis(500));
        let (age_ms, now) = own_times();
        if now - before < 20.0 {
            calm += 1;
        } else {
            calm = 0;
            rests_ms = age_ms;
        }
        before = now;
        if calm == 3 {
            return (rests_ms, true);
        }
    }
    (rests_ms, false)
}

impl Run<'_> {
    fn write(&mut self, line: &serde_json::Value) {
        if let Some(file) = &mut self.file {
            let _ = writeln!(file, "{line}");
        }
    }

    fn phase(&mut self, name: &str) {
        self.write(&json!({"phase": name}));
    }

    fn rest(&mut self) {
        self.steps += 1;
        let uneven = u64::from(self.steps * 7 % 23);
        std::thread::sleep(Duration::from_millis(45 + uneven));
    }

    fn time(&mut self, name: &str, of: &str, answer: Option<Answer>) -> bool {
        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        self.write(&match answer {
            Some(answer) => json!({
                "name": name,
                "of": of,
                "ms": ms(answer.total),
                "built": ms(answer.built),
                "painted": ms(answer.painted),
            }),
            None => json!({"name": name, "of": of, "missed": true}),
        });
        answer.is_some()
    }

    /// Events nobody measures, and a frame for them.
    fn quietly(&mut self, events: Vec<Event>) {
        self.meter.wish(events, Effect::Frame, true);
        self.meter.wait(LONGEST);
        self.rest();
    }

    fn measured(&mut self, name: &str, events: Vec<Event>, effect: Effect) -> bool {
        self.meter.wish(events, effect, true);
        let answer = self.meter.wait(LONGEST);
        let of = match effect {
            Effect::Tab => word(&self.meter.look().tab),
            Effect::Page => word(&self.meter.look().page),
            _ => String::new(),
        };
        let came = self.time(name, &of, answer);
        self.rest();
        came
    }

    fn key(&mut self, name: &str, (key, held): (Key, Modifiers), effect: Effect) -> bool {
        let came = self.measured(name, press(key, held), effect);
        self.quietly(release(key));
        came
    }

    fn open(&mut self, name: &str) {
        self.meter.wish(Vec::new(), Effect::Shown, false);
        ask(Ask::Show);
        let answer = self.meter.wait(LONGEST_WINDOW);
        self.time(name, "", answer);
    }

    /// The same picture again and again, far enough apart that no frame
    /// waits for the monitor: what one frame costs.
    fn frames(&mut self, name: &str) {
        self.meter.watch_frames();
        for _ in 0..FRAMES {
            self.meter.one_frame();
            std::thread::sleep(FRAME_GAP);
        }
        self.write_frames(name);
    }

    fn write_frames(&mut self, name: &str) {
        for (built, painted) in self.meter.frames() {
            let [built, painted] = [built, painted].map(|time| time.as_secs_f64() * 1000.0);
            let ms = built + painted;
            self.write(&json!({"name": name, "ms": ms, "built": built, "painted": painted}));
        }
    }

    fn whole(&mut self) {
        for _ in 0..REOPENED {
            ask(Ask::Hide);
            std::thread::sleep(Duration::from_millis(300));
            self.open("window.again");
            std::thread::sleep(Duration::from_millis(200));
        }
        self.open_tabs();
        for at in 0..KEYS {
            let key = if there(at) {
                Key::ArrowDown
            } else {
                Key::ArrowUp
            };
            self.key("key.down", (key, Modifiers::NONE), Effect::Picked);
        }
        self.clicks();
        self.round_the_tabs();
        self.typing();
        self.jumps();
        self.switches();
        self.scroll("scroll.list", pos2(200.0, 500.0));
        self.tabs_and_pages();
        self.changes();
    }

    /// Gives the first chats of the list a tab each, and goes back to the top.
    fn open_tabs(&mut self) {
        // A row may be the name of a group, which has no tab.
        for _ in 0..3 * TABS {
            if self.open_now() == TABS {
                break;
            }
            self.quietly(press(Key::ArrowDown, Modifiers::NONE));
            self.quietly(release(Key::ArrowDown));
            self.quietly(press(Key::T, Modifiers::NONE));
            self.quietly(release(Key::T));
        }
        self.quietly(press(Key::Home, Modifiers::NONE));
        self.quietly(release(Key::Home));
        self.write(&json!({"fact": "tabs", "open": self.open_now()}));
    }

    fn open_now(&self) -> usize {
        let state = self.meter.state.lock();
        state.map_or(0, |state| state.chat_tabs.row.count())
    }

    /// Ctrl+Tab: the other tab shows when Ctrl is let go.
    fn round_the_tabs(&mut self) {
        for _ in 0..WHEELS {
            self.quietly(press(Key::Tab, CTRL));
            self.measured("key.open-tab", release(Key::Tab), Effect::Picked);
        }
    }

    /// The rows in view: the name of a chat and the middle of it.
    fn rows(&self) -> Vec<(String, Pos2)> {
        let titles: Vec<String> = match self.meter.state.lock() {
            Ok(state) => state
                .cache
                .lines
                .iter()
                .filter_map(|line| match line {
                    Line::Chat(line) => Some(line.chat.title.clone()),
                    _ => None,
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        let mut rows = self.meter.texts();
        // A name also stands at the top of the page beside the list.
        rows.retain(|(text, at)| at.x < 300.0 && titles.contains(text));
        rows
    }

    fn clicks(&mut self) {
        let rows = self.rows();
        let some = rows.len().min(12);
        for at in 0..CLICKS {
            // Every fifth row, so the next one is another chat.
            let Some((_, place)) = rows.get(at * 5 % some.max(1)) else {
                break;
            };
            self.quietly(vec![Event::PointerMoved(*place)]);
            self.quietly(button(*place, true));
            self.measured("click.chat", button(*place, false), Effect::Picked);
        }
        self.quietly(vec![Event::PointerGone]);
    }

    fn typing(&mut self) {
        self.quietly(press(Key::F, CTRL));
        self.quietly(release(Key::F));
        for letter in TYPED.chars() {
            let events = vec![Event::Text(letter.to_string())];
            self.measured("key.search", events, Effect::Typed);
        }
        for _ in TYPED.chars() {
            self.key(
                "key.search",
                (Key::Backspace, Modifiers::NONE),
                Effect::Typed,
            );
        }
        self.quietly(press(Key::Escape, Modifiers::NONE));
        self.quietly(release(Key::Escape));
    }

    /// Ctrl+P: the box with all sessions, and letters typed in it.
    fn jumps(&mut self) {
        for _ in 0..WHEELS {
            self.key("key.jump", (Key::P, CTRL), Effect::Boxed);
            self.quietly(press(Key::Escape, Modifiers::NONE));
            self.quietly(release(Key::Escape));
        }
        self.quietly(press(Key::P, CTRL));
        self.quietly(release(Key::P));
        for letter in TYPED.chars() {
            let events = vec![Event::Text(letter.to_string())];
            self.measured("key.jump-letter", events, Effect::Typed);
        }
        for _ in TYPED.chars() {
            let back = (Key::Backspace, Modifiers::NONE);
            self.key("key.jump-letter", back, Effect::Typed);
        }
        self.quietly(press(Key::Escape, Modifiers::NONE));
        self.quietly(release(Key::Escape));
    }

    /// The list of the switcher, and a tap in it. The host thread draws it,
    /// so the time from the post to its answer counts too.
    fn switches(&mut self) {
        for _ in 0..WHEELS {
            let asked = Instant::now();
            ask(Ask::Switch);
            let took = loop {
                let took = SWITCHED.lock().ok().and_then(|mut took| took.take());
                if took.is_some() || asked.elapsed() > LONGEST {
                    break took;
                }
                std::thread::sleep(Duration::from_millis(1));
            };
            let waited = asked.elapsed().as_secs_f64() * 1000.0;
            let took = took.unwrap_or_default();
            // The press alone waited for the thread.
            let post = (waited - took.iter().sum::<f64>()).max(0.0);
            if took.is_empty() {
                self.write(&json!({"name": "key.switch", "of": "", "missed": true}));
            }
            for (at, ms) in took.iter().enumerate() {
                let ms = if at == 0 { ms + post } else { *ms };
                self.write(&json!({"name": "key.switch", "of": "", "ms": ms}));
            }
            self.rest();
        }
    }

    /// Turns the wheel over a place, down and back up. What fits its part
    /// cannot move, and has no such number then.
    fn scroll(&mut self, name: &str, over: Pos2) {
        self.quietly(vec![Event::PointerMoved(over)]);
        // The row's tooltip comes first.
        std::thread::sleep(Duration::from_millis(1200));
        for at in 0..WHEELS {
            if !self.measured(name, wheel((at / 5).is_multiple_of(2)), Effect::Moved) {
                break;
            }
            // egui moves a page over some frames.
            std::thread::sleep(Duration::from_millis(150));
        }
        self.quietly(vec![Event::PointerGone]);
    }

    fn tabs_and_pages(&mut self) {
        for _ in 0..3 * 5 {
            self.key("key.tab", (Key::PageDown, Modifiers::ALT), Effect::Tab);
        }
        for _ in 0..5 {
            self.key("key.tab", (Key::PageDown, Modifiers::ALT), Effect::Tab);
            std::thread::sleep(Duration::from_millis(400));
            let name = format!("frame.tab.{}", word(&self.meter.look().tab));
            self.frames(&name);
        }
        for _ in 0..4 * 4 {
            self.key("key.page", (Key::PageDown, CTRL), Effect::Page);
        }
        for _ in 0..4 {
            self.key("key.page", (Key::PageDown, CTRL), Effect::Page);
            std::thread::sleep(Duration::from_millis(400));
            let page = word(&self.meter.look().page);
            self.frames(&format!("frame.page.{page}"));
            if page == "roadmap" {
                self.scroll("scroll.page", pos2(1000.0, 800.0));
            }
        }
    }

    /// The tool changes files, and each change shows by itself some time
    /// later: nothing is asked of the window.
    fn changes(&mut self) {
        self.meter.watch_frames();
        self.phase("refresh");
        for change in 1..=CHANGES {
            self.meter.wish(Vec::new(), Effect::Changed(change), false);
            let answer = self.meter.wait(LONGEST_CHANGE);
            let at = answer.and_then(|answer| {
                let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
                Some((now - answer.at.elapsed()).as_secs_f64() * 1000.0)
            });
            self.write(&json!({"changed": change, "at": at}));
        }
        self.phase("refreshed");
        self.write_frames("frame.refresh");
    }
}

fn word(what: &impl std::fmt::Debug) -> String {
    format!("{what:?}").to_lowercase()
}
