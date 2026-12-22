//! The page of Fleet's first start, on the headless screen.

use egui::{vec2, Event, Key, Modifiers, Rect, Ui};

use super::screen::{Painted, Screen};
use crate::core::config::ThemeChoice;
use crate::plugins::claude_deck::copy::page::{self, Choice, EMPTY, LATER, TITLE, WORDS};
use crate::plugins::claude_deck::copy::LABEL;
use crate::plugins::claude_deck::keys::Asked;

struct Page {
    screen: Screen,
    chosen: Vec<Choice>,
    asked: Vec<Asked>,
}

impl Page {
    fn new(width: f32) -> Self {
        let mut page = Self {
            screen: Screen::sized(ThemeChoice::Light, vec2(width, 520.0)),
            chosen: Vec::new(),
            asked: Vec::new(),
        };
        page.frame(Vec::new());
        page
    }

    fn frame(&mut self, events: Vec<Event>) -> Painted {
        let tokens = self.screen.tokens();
        let (chosen, asked) = (&mut self.chosen, &mut self.asked);
        self.screen.frame(events, |ui: &mut Ui| {
            let rect = ui.max_rect();
            chosen.extend(page::show(ui, rect, &tokens));
            asked.push(page::keys(ui));
        })
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![
                Event::ModifiersChanged(modifiers),
                Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                },
            ]);
        }
        self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    }
}

#[test]
fn it_fits_a_narrow_window_and_says_what_is_copied() {
    for width in [280.0, 420.0] {
        let mut page = Page::new(width);
        let painted = page.frame(Vec::new());
        for words in [TITLE, WORDS, LABEL, EMPTY, LATER] {
            assert!(painted.has(words), "{words}");
        }
        let room = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 520.0));
        for (words, rect) in &painted.rects {
            assert!(room.contains_rect(*rect), "{width}: {words} at {rect:?}");
        }
    }
}

#[test]
fn enter_copies_and_tab_or_an_arrow_goes_to_start_empty() {
    let mut page = Page::new(360.0);
    assert!(page.chosen.is_empty(), "nothing is chosen by itself");
    page.key(Key::Enter, Modifiers::NONE);
    assert_eq!(page.chosen, [Choice::Copy]);
    for next in [Key::Tab, Key::ArrowDown] {
        let mut page = Page::new(360.0);
        page.key(next, Modifiers::NONE);
        page.key(Key::Enter, Modifiers::NONE);
        assert_eq!(page.chosen, [Choice::Empty], "{next:?}");
    }
}

#[test]
fn a_click_chooses_and_esc_and_ctrl_w_work_as_on_the_list() {
    let mut page = Page::new(360.0);
    let at = page.frame(Vec::new()).at(EMPTY);
    page.frame(vec![Event::PointerMoved(at)]);
    for pressed in [true, false] {
        page.frame(vec![Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }
    assert_eq!(page.chosen, [Choice::Empty]);
    page.asked.clear();
    page.key(Key::Escape, Modifiers::NONE);
    assert!(page.asked.iter().any(|asked| asked.give_back));
    page.key(Key::W, Modifiers::COMMAND);
    assert!(page.asked.iter().any(|asked| asked.hide));
    assert_eq!(page.chosen, [Choice::Empty], "neither chooses");
}
