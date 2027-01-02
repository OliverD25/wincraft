//! What a chat with folded sub-sessions still says: the colour of its number
//! and the words, its one mark in mini mode, the menu and the command. Also
//! the pictures. The arrow itself is tested in `subs_fold`.

use std::path::Path;

use egui::{Key, Modifiers};

use deck_engine::list::folded::{Folds, Inside};

use super::canvas::Canvas;
use super::deck::Deck;
use super::pictures::paint;
use super::screen::Screen;
use super::subs::{deck_of, in_block, mark, picked, row_at};
use super::subs_fold::{arrow, deck, folds, in_order, left, lines_under, select};
use super::subs_views::{contrast, many, pages, with, SIZE};
use super::*;
use crate::core::app::tests::as_app;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::theme::{self, Tokens};
use crate::plugins::fleet::icons::cli::Known;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::subs::view::{Side, View};
use crate::plugins::fleet::subs::{fold, fold_cli, words};
use crate::plugins::fleet::{menu, mini, Settings};

/// The colour the number has with this inside.
fn tells(deck: &Deck, inside: Inside) -> Option<egui::Color32> {
    fold::colour(inside, &deck.screen.tokens())
}

#[test]
fn a_question_an_approval_and_a_reply_inside_are_told_in_words_and_colour() {
    let mut deck = deck(View::One, View::One);
    deck.state.saved.not_needed = ["search".to_string()].into();
    for side in Side::ALL {
        fold::set(&mut deck.state, side, "shop", true);
    }
    let row = |deck: &Deck| match deck
        .lines()
        .iter()
        .find(|line| matches!(line, Line::Chat(row) if row.chat.id == "shop"))
    {
        Some(Line::Chat(row)) => row.subs.clone(),
        _ => panic!("the shop"),
    };
    let both = |deck: &mut Deck, wanted: &str| {
        let painted = in_order(deck, wanted);
        let name = left(deck, &painted, "Garden shop");
        let panel = deck.rest(name.center(), 12);
        assert!(panel.has(wanted), "{wanted}: {:?}", panel.texts);
        let arrow = deck.rest(arrow(deck, &panel, "Garden shop"), 12);
        assert!(arrow.has(wanted), "{wanted}: {:?}", arrow.texts);
        let heading = row_at(deck, &painted, "Sub-sessions 6").center();
        let right = deck.rest(heading, 12);
        assert!(right.has(words::UNFOLD_TIP), "{:?}", right.texts);
        assert!(right.has(wanted), "{wanted}: {:?}", right.texts);
    };
    // The hidden one asks.
    both(
        &mut deck,
        "6 sub-sessions, folded: 1 asks you, 1 with a new reply",
    );
    let orange = tells(&deck, row(&deck).inside).expect("orange");
    mark(&mut deck, "search", Mark::NeedsApproval);
    both(&mut deck, "1 needs your approval, 1 with a new reply");
    assert_eq!(tells(&deck, row(&deck).inside), Some(orange));
    mark(&mut deck, "search", Mark::Working);
    both(&mut deck, "folded: 1 with a new reply");
    let blue = tells(&deck, row(&deck).inside).expect("blue");
    assert_ne!(orange, blue);
    mark(&mut deck, "draft", Mark::Idle(Age::Cold));
    assert_eq!(tells(&deck, row(&deck).inside), None);
    let painted = deck.settle();
    let panel = deck.rest(left(&deck, &painted, "Garden shop").center(), 12);
    assert!(panel.has("6 sub-sessions, folded\n1 sub-session hidden by you"));
}

#[test]
fn the_number_can_be_read_in_every_theme() {
    let ctx = egui::Context::default();
    let asks = Inside {
        asks: 1,
        ..Inside::default()
    };
    let new = Inside {
        new: 1,
        ..Inside::default()
    };
    for theme in ThemeName::ALL {
        for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
            theme::apply(&ctx, theme, mode);
            let tokens = Tokens::get(&ctx);
            for inside in [asks, new] {
                let colour = fold::colour(inside, &tokens).expect("a colour");
                for over in [None, Some(tokens.hover_bg), Some(tokens.selection_bg)] {
                    let ground = over.map_or(tokens.window_bg, |over| tokens.window_bg.blend(over));
                    let reads = contrast(colour, ground);
                    assert!(reads >= 4.5, "{theme:?} {mode:?} {inside:?}: {reads}");
                }
            }
            assert_ne!(fold::colour(asks, &tokens), fold::colour(new, &tokens));
        }
    }
}

/// A question that comes, a reply, and a sub-session more change the number
/// and its colour, and move nothing.
#[test]
fn nothing_jumps_while_a_folded_chat_changes() {
    for view in View::ALL {
        let mut deck = many(5, view, view);
        for side in Side::ALL {
            fold::set(&mut deck.state, side, "shop", true);
        }
        let places = |deck: &mut Deck| {
            let painted = deck.settle();
            let heading = in_block(deck, &painted, "Sub-sessions").expect("the line");
            let names = ["Garden shop", "News desk"].map(|name| left(deck, &painted, name));
            (names, heading.left_top(), pages(&painted))
        };
        let before = places(&mut deck);
        for now in [Mark::AsksYou, Mark::DoneNotSeen, Mark::Idle(Age::Cold)] {
            mark(&mut deck, "s01", now);
            assert_eq!(places(&mut deck), before, "{view:?} {now:?}");
        }
        let one = Chat {
            title: "One more".into(),
            ..fork("s99", "shop", 60)
        };
        deck.state.chats.push(one);
        deck.state.cache.built = None;
        assert_eq!(places(&mut deck), before, "{view:?}");
        assert_eq!(folds(&deck, "shop"), (true, true));
        assert!(deck.settle().has("Sub-sessions 6"));
    }
}

#[test]
fn a_fold_acts_at_once_while_the_rows_rest() {
    let mut deck = deck(View::One, View::Buttons);
    deck.key_with(Key::F, Modifiers::COMMAND);
    deck.state.in_front = true;
    let painted = deck.settle();
    assert!(deck.state.rows_rest, "the search box has the keyboard");
    deck.click(arrow(&deck, &painted, "Garden shop"));
    assert_eq!(lines_under(&deck, "shop"), 0);
}

#[test]
fn the_menu_of_a_chat_with_sub_sessions_folds_them() {
    let mut deck = deck(View::One, View::Buttons);
    for (label, folded) in [(words::FOLD, true), (words::UNFOLD, false)] {
        let painted = deck.settle();
        let shown = deck.right_click(left(&deck, &painted, "Garden shop").center());
        assert!(
            shown.has(menu::COPY) && shown.has(label),
            "{:?}",
            shown.texts
        );
        deck.click(shown.at(label));
        assert_eq!(folds(&deck, "shop"), (folded, false));
        deck.settle();
    }
    let painted = deck.settle();
    let shown = deck.right_click(left(&deck, &painted, "News desk").center());
    assert!(shown.has(menu::COPY) && !shown.has(words::FOLD));
}

/// A chat that is not there any more stands in the list for its two
/// sub-sessions.
pub(super) fn with_a_stand_in(settings: Settings) -> Deck {
    let mut deck = deck_of(SIZE, settings);
    for (id, mark) in [("one", Mark::AsksYou), ("two", Mark::Working)] {
        deck.state.chats.push(Chat {
            title: format!("Part {id}"),
            mark,
            ..fork(id, "gone", 3)
        });
    }
    deck.state.cache.built = None;
    deck.settle();
    deck
}

#[test]
fn a_stand_in_folds_like_a_chat() {
    let mut deck = with_a_stand_in(with(View::One, View::Buttons));
    let painted = deck.settle();
    deck.click(arrow(&deck, &painted, "Chat not found"));
    assert_eq!(folds(&deck, "gone"), (true, false));
    let painted = deck.settle();
    assert!(!painted.has("Part one"));
    let tip = deck.rest(arrow(&deck, &painted, "Chat not found"), 12);
    assert!(
        tip.has("2 sub-sessions, folded: 1 asks you"),
        "{:?}",
        tip.texts
    );
    select(&mut deck, "gone");
    deck.key(Key::Space);
    assert!(deck.settle().has("Part one"));
}

#[test]
fn mini_mode_has_one_mark_for_a_folded_chat() {
    let settings = Settings {
        mini: true,
        ..with(View::One, View::Buttons)
    };
    let mut deck = with_a_stand_in(settings);
    let marks = |deck: &Deck| mini::items(&deck.lines()).len();
    let all = marks(&deck);
    select(&mut deck, "search");
    deck.key(Key::Space);
    assert_eq!(
        (folds(&deck, "shop"), picked(&deck)),
        ((true, false), "shop")
    );
    assert_eq!(marks(&deck), all - 6);
    // A stand-in has no mark of its own; folded it has one for the two.
    fold::set(&mut deck.state, Side::List, "gone", true);
    deck.settle();
    assert_eq!(marks(&deck), all - 6 - 1);
    deck.state.saved.not_needed = ["price".to_string()].into();
    deck.settle();
    let panel = super::subs::panel_of(&mut deck, "shop");
    let words =
        "6 sub-sessions, folded: 1 asks you, 1 with a new reply\n1 sub-session hidden by you";
    assert!(panel.has(words), "{:?}", panel.texts);
}

#[test]
fn groups_and_the_inbox_are_as_before() {
    let mut deck = deck(View::One, View::Buttons);
    let counts = deck.state.cache.counts.clone();
    fold::set(&mut deck.state, Side::List, "shop", true);
    deck.settle();
    assert_eq!(deck.state.cache.counts, counts);
    deck.state.news.tab = Tab::Inbox;
    let painted = deck.settle();
    left(&deck, &painted, "Try a new");
    select(&mut deck, "search");
    deck.key(Key::Space);
    assert_eq!(folds(&deck, "shop"), (true, false), "Space is the Inbox's");
}

#[test]
fn the_command_names_a_chat_with_sub_sessions_and_a_side() {
    let words = |line: &str| {
        let words: Vec<String> = line.split(' ').map(str::to_string).collect();
        fold_cli::words(&words)
    };
    let two = |a: &str, b: &str| Ok((a.to_string(), b.to_string()));
    assert_eq!(words("Garden shop list"), two("Garden shop", "list"));
    assert_eq!(words("shop BOTH"), two("shop", "both"));
    assert!(words("shop").is_err() && words("shop left").is_err());
    let known = |id: &str, title: &str| Known {
        id: id.into(),
        title: title.into(),
        is_sub: false,
        under_a_row: false,
    };
    let (shop, desk) = (known("shop", "Garden shop"), known("desk", "News desk"));
    let (all, mains) = ([shop.clone(), desk], [shop]);
    let mut saved = Saved::default();
    let plan = |saved: &Saved, who: &str, side: &str, on: bool| {
        fold_cli::plan(saved, (&all, &mains), who, (side, on))
    };
    let one = plan(&saved, "garden shop", "right", true).expect("a plan");
    assert_eq!(
        (one.id.as_str(), one.to.list, one.to.right),
        ("shop", false, true)
    );
    one.to.save(&mut saved, "shop");
    let back = plan(&saved, "shop", "both", false).expect("a plan");
    assert_eq!((back.from, back.to), (one.to, Folds::default()));
    let none = plan(&saved, "desk", "list", true).expect_err("it has none");
    assert!(none.0.contains("no sub-sessions"), "{none:?}");
    let nobody = plan(&saved, "nobody", "list", true).expect_err("nobody");
    assert!(nobody.0.contains("no chat on this PC"), "{nobody:?}");
}

/// One chat is open, and one is folded with a question inside.
fn scene(mode: ThemeChoice, view: View, right: bool) -> Deck {
    let mut deck = many(5, view, view);
    let about = [
        (
            "Payment test",
            "Last: Both cards work.",
            Mark::Idle(Age::Fresh),
        ),
        ("Order model", "The table has an index now.", Mark::Working),
        (
            "New texts",
            "Last: Twelve texts are ready.",
            Mark::Idle(Age::Cold),
        ),
        ("Photos", "Last: All photos are smaller.", Mark::DoneNotSeen),
        (
            "Mail",
            "Last: The mail goes at nine.",
            Mark::Idle(Age::Cold),
        ),
    ];
    for chat in &mut deck.state.chats {
        let found = about.iter().find(|(name, ..)| chat.title == *name);
        if let Some((_, text, mark)) = found {
            (chat.text, chat.mark, chat.news) = (Some(text.to_string()), *mark, false);
        }
        if chat.id == "codes" {
            chat.mark = Mark::AsksYou;
        }
    }
    fold::set(&mut deck.state, Side::List, "law", true);
    fold::set(&mut deck.state, Side::Right, "shop", right);
    deck.state.cache.built = None;
    deck.screen = Screen::sized(mode, SIZE.into());
    deck.screen.canvas = Some(Canvas::new(1.0));
    deck
}

/// The pictures of the work of 2027-01-02, in `.screenshots/q48`.
#[test]
#[ignore]
fn fold_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    as_app(&crate::FLEET, || {
        for (name, mode, view, right) in [
            ("1-one-line-dark", dark, View::One, false),
            ("2-one-line-right-folded-dark", dark, View::One, true),
            ("3-buttons-dark", dark, View::Buttons, false),
            ("4-buttons-right-folded-dark", dark, View::Buttons, true),
            ("5-one-line-light", light, View::One, false),
        ] {
            let file = format!(".screenshots/q48/{name}.png");
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
            paint(&file, 1.0, scene(mode, view, right));
        }
    });
}
