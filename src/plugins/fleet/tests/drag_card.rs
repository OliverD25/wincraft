//! The card that follows the mouse in a drag: what it must leave free, in a
//! whole window.

use std::path::Path;

use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2, Rect};

use super::canvas::Canvas;
use super::deck::Deck;
use super::more_rows::{drawn, THREE};
use super::pictures::paint;
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::edit::fold_group;
use crate::plugins::fleet::Settings;

const HIGH: f32 = 420.0;

/// Groups One (six chats, one with a sub-session) and Two (two chats), three
/// favorites and some chats in All chats.
fn deck(wide: f32, right_part: bool) -> Deck {
    let long = "with a very long name that is cut at the end of each row";
    let mut chats: Vec<Chat> = (0..6)
        .map(|n| chat(&format!("a{n}"), Some(r"E:\1\One"), 9 - n))
        .collect();
    chats.extend((0..2).map(|n| chat(&format!("b{n}"), Some(r"E:\2\Two"), 9 - n)));
    chats.extend((0..8).map(|n| chat(&format!("x{n}"), None, 9 - n)));
    chats.push(fork("s", "a1", 1));
    for chat in &mut chats {
        chat.title = format!("{} {long}", chat.id);
    }
    let settings = Settings {
        right_part,
        ..Settings::default()
    };
    let mut deck = Deck::new(chats, settings);
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(wide, HIGH));
    deck.settings.favorites = ["x0", "x1", "x2"].map(String::from).into();
    deck.settle();
    deck
}

fn button(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Where the rows with a name that starts so stand, top to bottom.
fn rows(painted: &Painted, name: &str) -> Vec<Rect> {
    let starts = |text: &str| text.starts_with(&format!("{name} ")) || text == name;
    let all = painted.rects.iter().filter(|(text, _)| starts(text));
    all.map(|(_, rect)| *rect).collect()
}

fn hold(deck: &mut Deck, from: Pos2, to: Pos2) -> Painted {
    deck.frame(vec![Event::PointerMoved(from)]);
    deck.frame(vec![button(from, true)]);
    deck.frame(vec![Event::PointerMoved(from + vec2(0.0, 12.0))]);
    deck.frame(vec![Event::PointerMoved(to)]);
    let painted = deck.frame(Vec::new());
    assert!(deck.state.drag.is_some());
    painted
}

/// The names in the list, which have larger letters than the rest, without
/// the one on the card: it is painted last.
fn names(painted: &Painted) -> Vec<Rect> {
    let large = painted
        .rects
        .iter()
        .filter(|(_, rect)| rect.height() > 16.5);
    let mut all: Vec<Rect> = large.map(|(_, rect)| *rect).collect();
    all.pop();
    all
}

/// Holds the row `from` at each height of the list. At each of them the card
/// is whole in the window and off the drop line, the names at both sides of
/// it and the name of a marked group. How often it stood above the mouse.
fn sweep(deck: &mut Deck, from: &str, x: f32) -> usize {
    let still = deck.settle();
    let start = rows(&still, from)[0].center();
    let tokens = deck.screen.tokens();
    let (mut lines, mut frames, mut over) = (0, 0, 0);
    hold(deck, start, pos2(x, start.y + 20.0));
    for y in (40..HIGH as i32 - 2).step_by(3) {
        let at = pos2(x, y as f32);
        deck.frame(vec![Event::PointerMoved(at)]);
        let painted = deck.frame(Vec::new());
        let boxes = painted.boxes.iter();
        let card = boxes
            .clone()
            .filter(|(rect, fill)| *fill == tokens.elevated_bg && rect.height() == 24.0)
            .map(|(rect, _)| *rect)
            .next_back()
            .expect("the card");
        assert!(card.left() >= 0.0 && card.right() <= deck.screen.size.x);
        assert!(card.top() >= 0.0 && card.bottom() <= HIGH, "{card:?}");
        over += usize::from(card.bottom() < at.y);
        let names = names(&painted);
        let line = boxes.clone().find(|(rect, fill)| {
            *fill == tokens.accent && (rect.height() - 2.0).abs() < 0.1 && rect.width() > 150.0
        });
        if let Some((line, _)) = line.filter(|(line, _)| line.center().y < HIGH) {
            lines += 1;
            assert!(!card.intersects(*line), "{from} at {y}: {card:?} {line:?}");
            let y = line.center().y;
            let mut now: Vec<&Rect> = names.iter().collect();
            now.sort_by(|a, b| a.top().total_cmp(&b.top()));
            let above = now.iter().rev().find(|name| name.center().y < y);
            let below = now.iter().find(|name| name.center().y > y);
            for name in above.into_iter().chain(below) {
                assert!(
                    !card.intersects(**name),
                    "{from} at {at:?}: {card:?} {name:?}"
                );
            }
        }
        let marked = tokens.accent.gamma_multiply(0.14);
        if let Some((group, _)) = boxes.clone().find(|(_, fill)| *fill == marked) {
            frames += 1;
            let name = names.iter().find(|name| group.contains(name.center()));
            let name = name.expect("the group's name");
            assert!(
                !card.intersects(*name),
                "{from} at {at:?}: {card:?} {name:?}"
            );
        }
    }
    assert!(lines > 0, "{from}: no drop line");
    assert!(
        frames > 0 || !from.starts_with('a'),
        "{from}: no marked group"
    );
    over
}

#[test]
fn the_card_never_lies_on_the_landing_place() {
    for (wide, right_part) in [(260.0, false), (700.0, false), (1000.0, true)] {
        for folded in [false, true] {
            let mut over = 0;
            for from in ["a3", "x1", "One"] {
                for right in [false, true] {
                    let mut deck = deck(wide, right_part);
                    if folded {
                        fold_group(&mut deck.state.saved, "g2");
                    }
                    let name = rows(&deck.settle(), "a4")[0];
                    let x = if right { name.right() } else { name.left() };
                    over += sweep(&mut deck, from, x);
                }
            }
            assert!(over > 0, "near the bottom it is above the mouse");
        }
    }
}

/// For a person to look at (`.screenshots/q49`).
#[test]
#[ignore]
fn own_order_pictures() {
    let save = |name: &str, mode, folded: bool, favorite: bool| {
        let mut deck = drawn(&THREE, false, 810.0);
        deck.screen = Screen::sized(mode, vec2(810.0, 1390.0));
        deck.screen.canvas = Some(Canvas::new(1.0));
        deck.settings.right_part = false;
        deck.settle();
        let groups = &mut deck.state.saved.groups;
        groups[0].name = "House".into();
        groups[1].folded = folded;
        let group = groups[1].name.clone();
        let mut chats = groups[0].chats.clone();
        if favorite {
            chats.truncate(4);
            deck.settings.favorites = chats.clone();
        }
        let painted = deck.settle();
        let lines = deck.lines();
        let name_of = |id: &str| chat_line(&lines, id).chat.title.clone();
        let from = painted.at(&name_of(chats.last().expect("a chat")));
        let to = match folded {
            true => painted.at(&group).y + 4.0,
            false => painted.at(&name_of(&chats[1])).y - 4.0,
        };
        hold(&mut deck, from, pos2(from.x, to));
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let path = root.join(format!(".screenshots/q49/{name}.png"));
        paint(&path, 1.0, deck);
    };
    save("drag-in-group-dark", ThemeChoice::Dark, false, false);
    save("drag-in-group-light", ThemeChoice::Light, false, false);
    save("drag-over-folded-dark", ThemeChoice::Dark, true, false);
    save("drag-favorite-dark", ThemeChoice::Dark, false, true);
}
