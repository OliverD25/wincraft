//! Chat icons (stage E1): which emoji a row shows, how long it is kept,
//! the menu items, the mini column, the search, and where the emoji is
//! painted.

use egui::{pos2, vec2, Rect};

use super::deck::{sample, Deck};
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::claude_deck::find;
use crate::plugins::claude_deck::find::palette;
use crate::plugins::claude_deck::icons::{self, picker, Slot};
use crate::plugins::claude_deck::menu::{chat_items, Item};
use crate::plugins::claude_deck::mini;
use crate::plugins::claude_deck::rows::{self, GroupState, Look};
use crate::plugins::claude_deck::Settings;

const CRAB: &str = "\u{1f980}";
const TOOLS: &str = "\u{1f6e0}\u{fe0f}";
const ART: &str = "\u{1f3a8}";

/// p and its fork f and q in Alpha, r in Beta.
fn family() -> Vec<Chat> {
    let mut f = fork("f", "p", 2);
    f.folder = Some(r"E:\a\Alpha".into());
    vec![
        chat("p", Some(r"E:\a\Alpha"), 1),
        f,
        chat("q", Some(r"E:\a\Alpha"), 3),
        chat("r", Some(r"E:\b\Beta"), 4),
    ]
}

fn group_id(saved: &Saved, name: &str) -> String {
    saved
        .groups
        .iter()
        .find(|group| group.name == name)
        .map(|group| group.id.clone())
        .expect("a group")
}

/// The family's lines with p's crab and Alpha's tools.
fn with_icons(chats: &[Chat]) -> (Vec<Line>, Saved) {
    let mut saved = arrange(&Saved::default(), chats, NOW, DAY_MS);
    icons::set_chat(&mut saved, "p", Some(CRAB));
    let alpha = group_id(&saved, "Alpha");
    icons::set_group(&mut saved, &alpha, Some(TOOLS));
    let view = View {
        saved: saved.clone(),
        ..View::default()
    };
    (lines(chats, &Archived::new(), &view, NOW), saved)
}

#[test]
fn the_menu_offers_set_and_remove_only_with_an_own_emoji() {
    let chats = family();
    let (got, _) = with_icons(&chats);
    let own = chat_items(chat_line(&got, "p"), true);
    assert!(own.contains(&Item::SetIcon) && own.contains(&Item::RemoveIcon));
    let inherited = chat_items(chat_line(&got, "q"), true);
    assert!(inherited.contains(&Item::SetIcon));
    assert!(
        !inherited.contains(&Item::RemoveIcon),
        "a faded emoji is the group's: nothing of the chat's to remove"
    );
    let mut stand_in = chat_line(&got, "p").clone();
    stand_in.stand_in = true;
    assert!(!chat_items(&stand_in, true).contains(&Item::SetIcon));
    let mut hidden = chat_line(&got, "p").clone();
    hidden.hidden = true;
    assert!(!chat_items(&hidden, false).contains(&Item::SetIcon));
}

#[test]
fn set_an_icon_in_the_menu_opens_the_icon_window_on_that_chat() {
    let mut deck = Deck::new(sample(), Settings::default());
    let painted = deck.settle();
    deck.right_click(painted.at("Chat a2"));
    let up = deck.settle();
    assert!(up.has(icons::SET) && !up.has(icons::REMOVE));
    deck.click(up.at(icons::SET));
    let open = deck.state.icon_picker.as_ref().expect("the icon window");
    assert_eq!(open.target, picker::Target::Chat("a2".into()));
    assert_eq!(picker::heading(&open.name), "Icon for \"Chat a2\"");
}

#[test]
fn the_mini_column_grows_for_emoji_and_keeps_the_marks_in_one_line() {
    let chats = family();
    let plain = lines(&chats, &Archived::new(), &View::default(), NOW);
    let items = mini::items(&plain);
    assert!(!mini::wide(&plain, &items));
    assert_eq!(mini::size(&items, false).x, mini::WIDTH);

    let (got, _) = with_icons(&chats);
    let items = mini::items(&got);
    assert!(mini::wide(&got, &items));
    assert_eq!(mini::size(&items, true).x, mini::WIDE);
    assert_eq!((mini::WIDTH, mini::WIDE), (30.0, 52.0));
    let cell = |y: f32| Rect::from_min_size(pos2(2.0, y), vec2(mini::WIDE - 4.0, 20.0));
    let marks: Vec<f32> = [10.0, 40.0, 70.0]
        .iter()
        .map(|y| mini::mark_at(cell(*y), true).x)
        .collect();
    assert!(marks.windows(2).all(|pair| pair[0] == pair[1]));
    let mark_right = marks[0] + crate::plugins::claude_deck::marks::SIZE;
    let icon = mini::icon_at(cell(10.0));
    assert!(icon.x > mark_right, "the emoji is after the mark");
    assert!(
        icon.x + icons::draw::EM <= mini::WIDE - 2.0,
        "the emoji fits in the column"
    );
}

#[test]
fn the_search_finds_a_chat_by_its_emoji() {
    let chats = family();
    let (got, _) = with_icons(&chats);
    assert!(find::chat_hits(chat_line(&got, "p"), CRAB));
    assert!(
        find::chat_hits(chat_line(&got, "q"), "\u{1f6e0}"),
        "without the variation selector too"
    );
    assert!(!find::chat_hits(chat_line(&got, "r"), CRAB));
    let searched = palette::searched(&got);
    let p = searched.iter().find(|chat| chat.id == "p").unwrap();
    assert_eq!(p.icon.as_deref(), Some(CRAB));
    assert!(palette::score(p, CRAB, CRAB).is_some());
    assert!(palette::fuzzy_score(p, CRAB).is_some());
    let r = searched.iter().find(|chat| chat.id == "r").unwrap();
    assert!(palette::score(r, CRAB, CRAB).is_none());
}

fn look<'a>(tokens: &'a crate::core::theme::Tokens, settings: &'a Settings) -> Look<'a> {
    Look {
        tokens,
        settings,
        now: NOW,
        clock: None,
        shares: Box::leak(Box::default()),
        find: "",
    }
}

#[test]
fn a_rows_emoji_sits_between_the_mark_and_the_name_and_never_under_text() {
    let chats = family();
    let (got, _) = with_icons(&chats);
    for mode in [ThemeChoice::Light, ThemeChoice::Dark] {
        let mut screen = Screen::new(mode);
        let tokens = screen.tokens();
        let settings = Settings::default();
        let row = Rect::from_min_size(pos2(0.0, 40.0), vec2(360.0, 34.0));
        let mut paint = |line: &ChatLine| {
            screen.frame(Vec::new(), |ui| {
                rows::chat(
                    ui.painter(),
                    row,
                    line,
                    &look(&tokens, &settings),
                    false,
                    false,
                );
            })
        };
        let mut off = chat_line(&got, "p").clone();
        off.icon = Slot::Off;
        let without = paint(&off);
        let with = paint(chat_line(&got, "p"));
        let empty = paint(chat_line(&got, "r"));
        let faded = paint(chat_line(&got, "q"));
        let shift = with.at("Chat p").x - without.at("Chat p").x;
        assert_eq!(shift, icons::draw::EM + icons::draw::GAP);
        // q and r are alike but for the emoji (p has a fold arrow).
        let left = |painted: &super::screen::Painted, name: &str| {
            painted
                .rects
                .iter()
                .find(|(text, _)| text == name)
                .map(|(_, rect)| rect.left())
                .unwrap()
        };
        assert_eq!(
            left(&empty, "Chat r"),
            left(&faded, "Chat q"),
            "names in line"
        );
        assert!(empty.images.is_empty(), "an empty place paints nothing");
        if crate::core::emoji_bitmap::font_installed() {
            assert_eq!(with.images.len(), 1, "one emoji, in colour");
            let emoji = with.images[0];
            for (text, rect) in &with.rects {
                assert!(
                    !emoji.intersects(*rect),
                    "the emoji covers {text:?}: {emoji:?} and {rect:?}"
                );
            }
        }
    }
}

#[test]
fn a_groups_emoji_takes_the_colour_dots_place() {
    let (got, _) = with_icons(&family());
    let alpha = got
        .iter()
        .find_map(|line| match line {
            Line::Group(group) if group.name == "Alpha" => Some(group.clone()),
            _ => None,
        })
        .unwrap();
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let settings = Settings::default();
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, 30.0));
    let mut paint = |line: &GroupLine| {
        screen.frame(Vec::new(), |ui| {
            rows::group(
                ui.painter(),
                rect,
                line,
                &look(&tokens, &settings),
                GroupState::default(),
            );
        })
    };
    let with = paint(&alpha);
    let plain = paint(&GroupLine {
        icon: None,
        ..alpha.clone()
    });
    assert!(with.at("Alpha").x > plain.at("Alpha").x);
    if crate::core::emoji_bitmap::font_installed() {
        assert_eq!(with.images.len(), 1);
        let name = with
            .rects
            .iter()
            .find(|(text, _)| text == "Alpha")
            .unwrap()
            .1;
        assert!(with.images[0].right() <= name.left());
    }
}
