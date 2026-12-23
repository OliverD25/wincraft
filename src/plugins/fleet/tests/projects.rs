//! The group "Claude Projects": what it shows and where, its keys, clicks
//! and page, and that it counts nowhere else. The projects are invented,
//! and nothing is opened: `OPENED` holds the links.

use std::sync::Arc;

use deck_engine::spaces::Spaces;
use egui::{vec2, Event, Key, Modifiers, PointerButton};

use super::deck::{sample, Deck};
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::drop::{chat_spot, group_spot, kinds, step_chat, Placed};
use crate::plugins::fleet::edit::{self, GroupSpot, Spot};
use crate::plugins::fleet::menu::{self, Item};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::projects::tests::{COPIED, OPENED};
use crate::plugins::fleet::projects::{self, GROUP_ID, NAME};
use crate::plugins::fleet::window::{self, Pick};
use crate::plugins::fleet::{demo, mini, select, store, MarkStyle, Settings};

const GARDEN: &str = "claude://code/project/garden";
const PHOTO: &str = "claude://code/project/garden?thread=photo";

fn on() -> Settings {
    Settings {
        projects: true,
        ..Settings::default()
    }
}

/// The sample chats and `found`, in a window this wide.
fn deck_of(found: Spaces, settings: Settings, width: f32) -> Deck {
    let mut deck = Deck::new(sample(), settings);
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 900.0));
    deck.state.projects.found = Some(Arc::new(found));
    deck.settle();
    deck
}

fn deck(width: f32) -> Deck {
    deck_of(demo::spaces(NOW), on(), width)
}

fn thread(id: &str) -> Pick {
    Pick::Space(format!("garden/{id}"))
}

fn garden() -> Pick {
    Pick::Space("garden".into())
}

fn opened() -> Vec<String> {
    OPENED.with_borrow_mut(std::mem::take)
}

/// Where the row of these words is, not the title of the page.
fn row(painted: &Painted, words: &str) -> egui::Pos2 {
    let mut rects = painted.rects.iter();
    let found = rects.find(|(text, rect)| text == words && rect.left() < 360.0);
    let (_, rect) = found.unwrap_or_else(|| panic!("{words:?}: {:?}", painted.texts));
    rect.center()
}

fn headers(deck: &Deck) -> Vec<String> {
    let lines = deck.lines();
    let names = lines.iter().filter_map(|line| match line {
        Line::Group(group) => Some(group.name.clone()),
        Line::Cold(_) => Some("cold".to_string()),
        _ => None,
    });
    names.collect()
}

#[test]
fn off_shows_no_group_and_on_shows_it_after_the_groups_and_before_the_cold_chats() {
    let mut deck = deck_of(demo::spaces(NOW), Settings::default(), 400.0);
    assert!(!headers(&deck).contains(&NAME.to_string()), "off");
    assert!(!deck.settle().has("Garden shop website"));
    let before = shape(&deck.lines());
    deck.settings.projects = true;
    deck.build();
    let after = shape(&deck.lines());
    let at = after.iter().position(|line| line == "G Claude Projects 2");
    let at = at.expect("the group");
    assert_eq!(
        after[at..at + 5],
        [
            "G Claude Projects 2",
            "P Garden shop website",
            "T Choose the photo style",
            "T Write the plant pages",
            "P Bakery newsletter",
        ]
    );
    assert!(after[at + 5].starts_with('~'), "{after:?}");
    let mut rest = after.clone();
    rest.drain(at..at + 5);
    assert_eq!(rest, before, "no other line changed");
    deck.settings.projects = false;
    deck.build();
    assert_eq!(shape(&deck.lines()), before, "off again");
}

#[test]
fn before_the_first_read_there_is_no_group() {
    let mut deck = deck(400.0);
    deck.state.projects.found = None;
    let painted = deck.settle();
    assert!(!painted.has(NAME));
    assert!(!painted.has("cannot read"));
}

#[test]
fn each_kind_of_row_says_its_words_in_every_look() {
    let mut deck = deck(400.0);
    let painted = deck.settle();
    let betas = painted.texts.iter().filter(|text| *text == "beta").count();
    assert_eq!(betas, 2, "at each project, not at the header");
    for words in [
        "as of 8 minutes ago",
        "as of 26 minutes ago",
        "Needs your answer",
        "Working",
        "21 min",
        "9 min",
    ] {
        assert!(painted.texts.iter().any(|text| text == words), "{words}");
    }
    deck.settings.mark = MarkStyle::ShapesAndWords;
    let painted = deck.settle();
    assert!(painted.has("Asks you \u{b7} Needs your answer"));
    assert!(painted.has("Idle \u{b7} as of 26 minutes ago"));
    deck.settings.text = false;
    let painted = deck.settle();
    assert!(!painted.has("as of") && painted.has("Bakery newsletter"));
    deck.settings.mark = MarkStyle::Off;
    deck.settings.time = false;
    let painted = deck.settle();
    assert!(painted.has("Choose the photo style") && !painted.has("21 min"));
}

#[test]
fn a_narrow_list_cuts_names_and_no_text_lies_over_another() {
    for width in [240.0, 300.0, 400.0, 1463.0] {
        for style in [MarkStyle::Shapes, MarkStyle::ShapesAndWords] {
            for text in [true, false] {
                let settings = Settings {
                    mark: style,
                    text,
                    ..on()
                };
                let mut deck = deck_of(demo::spaces(NOW), settings, width);
                deck.state.selected = Some(thread("photo"));
                let painted = deck.settle();
                let found = (painted.clashes(), &painted.cut);
                assert_eq!(found, (Vec::new(), &Vec::new()), "{width} {style:?} {text}");
                assert!(painted.smallest >= 11.99);
            }
        }
    }
}

#[test]
fn a_copy_that_cannot_be_read_and_an_empty_one_have_one_row_and_beta_at_the_header() {
    let states = [
        (
            Spaces::Unreadable("version 9".into()),
            "Fleet cannot read Claude Projects now",
        ),
        (
            Spaces::Found(Vec::new()),
            "No projects yet. Open one in the Claude app.",
        ),
    ];
    for (found, words) in states {
        let mut deck = deck_of(found, on(), 400.0);
        let words = crate::core::app::app().list_words(words);
        let painted = deck.settle();
        assert!(painted.has(&words), "{:?}", painted.texts);
        assert!(!painted.has("version 9"), "the reason is for the log");
        let header = painted.at(NAME).y;
        let betas: Vec<_> = painted.rects.iter().filter(|(t, _)| t == "beta").collect();
        assert_eq!(betas.len(), 1);
        assert!((betas[0].1.center().y - header).abs() < 3.0);
        assert!(!painted.texts.iter().any(|text| text == "0"));
        let picks = crate::plugins::fleet::keys::picks(&deck.lines());
        assert!(!picks.iter().any(|pick| matches!(pick, Pick::Space(_))));
        deck.click(painted.at(&words));
        assert_eq!(opened(), Vec::<String>::new());
        edit::fold_group(&mut deck.state.saved, GROUP_ID);
        assert!(!deck.settle().has(&words), "folded");
    }
}

#[test]
fn the_group_folds_and_moves_and_the_file_keeps_both() {
    let mut deck = deck(400.0);
    let last = headers(&deck);
    assert_eq!(last[last.len() - 2], NAME);
    deck.state.selected = Some(Pick::Group(GROUP_ID.into()));
    deck.key_with(Key::ArrowUp, Modifiers::ALT);
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(painted.has("2 projects"), "folded: {:?}", painted.texts);
    assert!(!painted.has("Garden shop website"));
    let moved = headers(&deck);
    assert_eq!(moved[moved.len() - 3], NAME);

    let text = store::text(&deck.state.saved).unwrap();
    let read: Saved = serde_json::from_str(&text).unwrap();
    deck.state.saved = arrange(&read, &deck.state.chats, NOW, DAY_MS);
    deck.build();
    assert_eq!(headers(&deck), moved);
    // Off and on again, it stands where it stood.
    deck.settings.projects = false;
    deck.build();
    assert!(!headers(&deck).contains(&NAME.to_string()));
    deck.settings.projects = true;
    deck.build();
    assert_eq!(headers(&deck), moved);
}

#[test]
fn a_file_of_an_older_version_still_loads_and_the_group_comes_last() {
    let old = r#"{ "version": 1, "groups": [
        { "id": "g1", "name": "Mine", "keep": true, "chats": ["b1"] },
        { "id": "g2", "name": "Rest", "chats": ["a1", "a2", "n", "h", "gone"] }
    ] }"#;
    let mut deck = deck(400.0);
    deck.state.saved = serde_json::from_str(old).unwrap();
    deck.build();
    let names = headers(&deck);
    assert_eq!(names[..3], ["Mine", "Rest", NAME], "{names:?}");
}

#[test]
fn the_first_chats_still_get_a_group_for_each_project() {
    let mut saved = Saved::default();
    projects::place(&mut saved, NAME);
    projects::place(&mut saved, NAME);
    assert_eq!(saved.groups.len(), 1);
    let saved = arrange(&saved, &sample(), NOW, DAY_MS);
    let names: Vec<&str> = saved.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["New", "Alpha", "Beta", NAME]);
}

#[test]
fn a_hidden_group_of_projects_takes_no_step_of_the_other_groups() {
    let mut deck = deck(400.0);
    deck.state.selected = Some(Pick::Group(GROUP_ID.into()));
    deck.key_with(Key::ArrowUp, Modifiers::ALT);
    deck.settings.projects = false;
    deck.state.projects.found = None;
    deck.settle();
    let names = headers(&deck);
    let last = deck.state.saved.groups.last().unwrap().id.clone();
    deck.state.selected = Some(Pick::Group(last));
    deck.key_with(Key::ArrowUp, Modifiers::ALT);
    deck.settle();
    assert_ne!(headers(&deck), names, "one press moves it past what shows");
}

#[test]
fn no_chat_lands_in_the_group_but_other_groups_move_past_it() {
    let deck = deck(400.0);
    let lines = deck.lines();
    let rows = kinds(&lines).into_iter().enumerate();
    let placed: Vec<Placed> = rows
        .map(|(at, kind)| Placed {
            kind,
            top: at as f32 * 20.0,
            bottom: at as f32 * 20.0 + 20.0,
        })
        .collect();
    let header = lines
        .iter()
        .position(|line| matches!(line, Line::Group(g) if g.key == GROUP_ID))
        .unwrap();
    for at in header..header + 5 {
        let spot = chat_spot(&placed, at as f32 * 20.0 + 5.0).map(|(spot, _)| spot);
        assert_ne!(spot, Some(Spot::End(GROUP_ID.into())), "{at}");
    }
    assert_eq!(step_chat(&placed, "h", false), None, "nor step into it");
    let (spot, _) = group_spot(&placed, header as f32 * 20.0 + 5.0).unwrap();
    assert_eq!(spot, GroupSpot::Before(GROUP_ID.into()));
}

#[test]
fn a_waiting_thread_counts_nowhere() {
    let mut plain = Deck::new(Vec::new(), Settings::default());
    plain.build();
    let mut deck = deck(400.0);
    let mut calm = sample();
    calm[2].mark = Mark::Working;
    deck.state.chats = calm;
    deck.state.cache = Default::default();
    deck.build();
    let cache = &deck.state.cache;
    assert_eq!((cache.waiting, cache.waiting_ids.len()), (0, 0));
    assert!(deck.state.waits.lines.is_empty());
    assert_eq!(deck.state.news.count, 0);
    let chats: usize = cache.counts.iter().map(|(_, count)| count).sum();
    deck.settings.projects = false;
    deck.build();
    let without: usize = deck.state.cache.counts.iter().map(|(_, n)| n).sum();
    assert_eq!(chats, without, "the header counts chats only");
    deck.settings.projects = true;
    for folded in [false, true] {
        deck.build();
        let pick = select::open_pick(&deck.lines(), None);
        assert_eq!(pick, Some(Pick::Chat("n".into())), "folded: {folded}");
        edit::fold_group(&mut deck.state.saved, GROUP_ID);
    }
    deck.state.news.tab = Tab::Waits;
    assert!(!deck.settle().has("Choose the photo style"));
    deck.settings.mini = true;
    deck.build();
    assert!(!headers(&deck).contains(&NAME.to_string()));
    assert!(!mini::items(&deck.lines()).is_empty());
}

#[test]
fn the_keys_pick_open_and_copy_a_row_and_nothing_else() {
    let mut deck = deck(400.0);
    deck.state.selected = Some(Pick::Group(GROUP_ID.into()));
    for pick in [garden(), thread("photo"), thread("plants")] {
        deck.key(Key::ArrowDown);
        assert_eq!(deck.state.selected, Some(pick));
    }
    deck.key(Key::ArrowUp);
    deck.key(Key::Enter);
    assert_eq!(opened(), [PHOTO]);
    deck.key(Key::ArrowUp);
    deck.key(Key::Enter);
    assert_eq!(opened(), [GARDEN]);
    deck.frame(vec![Event::Copy]);
    assert_eq!(
        COPIED.with_borrow_mut(std::mem::take),
        ["Garden shop website"]
    );
    let (saved, chats) = (deck.state.saved.clone(), deck.state.chats.clone());
    deck.requests();
    for key in [
        Key::Space,
        Key::F2,
        Key::N,
        Key::K,
        Key::Delete,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Num1,
    ] {
        deck.key(key);
        assert_eq!(deck.state.selected, Some(garden()), "{key:?}");
    }
    deck.key_with(Key::Enter, Modifiers::COMMAND);
    deck.key_with(Key::ArrowUp, Modifiers::ALT);
    deck.key_with(Key::ArrowDown, Modifiers::ALT);
    assert_eq!(deck.state.selected, Some(garden()));
    assert_eq!((&deck.state.saved, &deck.state.chats), (&saved, &chats));
    assert!(deck.state.renaming.is_none() && deck.state.noting.is_none());
    assert_eq!(opened(), Vec::<String>::new());
    assert_eq!(deck.requests().len(), 0);
}

fn press(deck: &mut Deck, at: egui::Pos2, clicks: usize, modifiers: Modifiers) -> Vec<String> {
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::ModifiersChanged(modifiers)]);
    for pressed in [true, false].repeat(clicks) {
        deck.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        }]);
    }
    deck.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    opened()
}

#[test]
fn a_click_opens_as_the_setting_says_and_ctrl_click_only_picks() {
    for (double_click, one, two) in [(false, 1, 1), (true, 0, 1)] {
        let cases = [
            (1, Modifiers::NONE, one),
            (2, Modifiers::NONE, two),
            (1, Modifiers::COMMAND, 0),
        ];
        for (clicks, modifiers, times) in cases {
            let settings = Settings {
                double_click,
                ..on()
            };
            let mut deck = deck_of(demo::spaces(NOW), settings, 400.0);
            let at = row(&deck.settle(), "Choose the photo style");
            let links = press(&mut deck, at, clicks, modifiers);
            assert_eq!(links, vec![PHOTO; times], "{double_click} {clicks}");
            assert_eq!(deck.state.selected, Some(thread("photo")));
        }
    }
}

#[test]
fn the_menus_hold_only_what_fits_a_project() {
    let mut deck = deck(400.0);
    let painted = deck.settle();
    deck.right_click(row(&painted, "Garden shop website"));
    let up = deck.settle();
    assert!(up.has(menu::OPEN_IN_APP) && up.has(menu::COPY));
    for not in [menu::HIDE, menu::ADD_NOTE, menu::MOVE_TO, menu::RENAME_CHAT] {
        assert!(!up.has(not), "{not}");
    }
    deck.click(up.at(menu::OPEN_IN_APP));
    assert_eq!(opened(), [GARDEN]);
    let items = projects::group_items(false);
    for not in [
        Item::Rename,
        Item::Colour,
        Item::SetGroupIcon,
        Item::Ungroup,
    ] {
        assert!(!items.contains(&not), "{not:?}");
    }
    assert!(items.contains(&Item::MoveUp) && items.contains(&Item::FoldGroup));
    // F2 and a double-click do not rename the group.
    deck.state.selected = Some(Pick::Group(GROUP_ID.into()));
    deck.key(Key::F2);
    let at = row(&deck.settle(), NAME);
    press(&mut deck, at, 2, Modifiers::NONE);
    assert!(deck.state.renaming.is_none());
    // A chat's "Move to group" does not offer it.
    let painted = deck.settle();
    deck.right_click(row(&painted, "Chat a2"));
    let up = deck.settle();
    deck.click(up.at(menu::MOVE_TO));
    let names = |text: &&String| text.as_str() == NAME;
    assert_eq!(deck.settle().texts.iter().filter(names).count(), 1);
}

#[test]
fn the_page_says_what_the_row_is_and_opens_it() {
    let mut deck = deck(1463.0);
    deck.state.selected = Some(thread("photo"));
    let painted = deck.settle();
    for words in [
        "Asks you \u{b7} 21 min",
        "It waits for your answer. The question is in the Claude app.",
        "Garden shop website",
        "as of 8 minutes ago",
    ] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    assert!(!painted.has("Stats (") && !painted.has("Chat b1 "));
    deck.click(painted.at("Open the thread in the Claude app"));
    assert_eq!(opened(), [PHOTO]);

    deck.state.selected = Some(thread("plants"));
    let painted = deck.settle();
    assert!(painted.has("Working \u{b7} 9 min"));
    assert!(!painted.has("It waits for your answer"));

    deck.state.selected = Some(garden());
    let painted = deck.settle();
    assert!(painted.has("1 asks you, 1 works"));
    deck.key(Key::F6);
    assert!(deck.state.page.focused);
    deck.key(Key::Enter);
    assert_eq!(opened(), [GARDEN]);
    deck.key(Key::Escape);
    assert!(!deck.state.page.focused);

    deck.state.selected = Some(Pick::Space("bakery".into()));
    let painted = deck.settle();
    assert!(painted.has("None is active"));
    assert!(painted.has("Open the project in the Claude app"));
    // A group picked after it keeps the page, a chat takes it.
    deck.state.selected = Some(Pick::Group(GROUP_ID.into()));
    assert!(deck.settle().has("None is active"));
    deck.state.selected = Some(Pick::Chat("b1".into()));
    assert!(!deck.settle().has("None is active"));
}

#[test]
fn ctrl_1_and_ctrl_2_change_no_page_of_a_project() {
    let mut deck = deck(1463.0);
    deck.state.selected = Some(garden());
    deck.settle();
    for key in [Key::Num2, Key::Num1, Key::Num2] {
        deck.key_with(key, Modifiers::COMMAND);
        assert_eq!(deck.state.page.page, Page::Stats);
        assert!(!deck.state.page.focused);
        assert!(deck.settle().has("1 asks you, 1 works"));
    }
    deck.state.selected = Some(Pick::Chat("b1".into()));
    deck.settle();
    deck.key_with(Key::Num2, Modifiers::COMMAND);
    assert_eq!(deck.state.page.page, Page::Tasks, "a chat has it");
}

#[test]
fn a_picked_row_that_disappears_leaves_an_empty_page_and_opens_nothing() {
    let mut deck = deck(1463.0);
    deck.state.selected = Some(Pick::Chat("b1".into()));
    deck.settle();
    deck.state.selected = Some(thread("photo"));
    deck.settle();
    let Spaces::Found(mut spaces) = demo::spaces(NOW) else {
        unreachable!()
    };
    spaces[0].threads.remove(0);
    deck.state.projects.found = Some(Arc::new(Spaces::Found(spaces)));
    let painted = deck.settle();
    assert!(!painted.has("Choose the photo style"));
    assert!(painted.has("Pick a chat at the left"));
    deck.requests();
    deck.key(Key::Enter);
    deck.key(Key::F6);
    deck.key(Key::Enter);
    assert_eq!(opened(), Vec::<String>::new());
    assert_eq!(deck.requests().len(), 0, "and no other chat");
    deck.key(Key::Escape);
    deck.key(Key::ArrowDown);
    assert!(deck.state.selected.is_some());
}

#[test]
fn a_search_finds_projects_and_threads_by_name() {
    let mut deck = deck(400.0);
    let mut search = |words: &str| {
        deck.state.find.start(words, false);
        deck.settle();
        let lines = crate::plugins::fleet::find::lines(&mut deck.state, &deck.settings, NOW);
        let rows = shape(&lines);
        rows.into_iter().filter(|r| !r.starts_with('C')).collect()
    };
    let found: Vec<String> = search("photo");
    let photo = [
        "G Claude Projects 1",
        "P Garden shop website",
        "T Choose the photo style",
    ];
    assert_eq!(found, photo);
    let found: Vec<String> = search("newsletter");
    assert_eq!(found, ["G Claude Projects 1", "P Bakery newsletter"]);
    let found: Vec<String> = search("garden");
    assert_eq!(found.len(), 4, "a project that matches is whole");
    let found: Vec<String> = search("zeta");
    assert_eq!(found, Vec::<String>::new());
    deck.state.find.start("photo", false);
    deck.settle();
    assert_eq!(deck.state.selected, Some(garden()), "the first match");
    deck.key(Key::ArrowDown);
    deck.key(Key::Enter);
    assert_eq!(opened(), [PHOTO]);
    assert_eq!(deck.state.find.counts().0, 1);
}

#[test]
fn the_switch_is_off_by_default_and_stands_with_the_hook() {
    use crate::core::traits::{FieldKind, WinCraftPlugin};
    let plugin = crate::plugins::fleet::Fleet::new();
    let fields = plugin.settings_fields();
    let field = fields.iter().find(|field| field.key == "claude_projects");
    let field = field.expect("the switch");
    assert_eq!(field.label, "Claude Projects (beta)");
    assert!(matches!(field.kind, FieldKind::Toggle));
    let group = plugin.settings_group("claude_projects");
    assert_eq!(group, Some("Claude Code"));
    assert_eq!(group, plugin.settings_group("/claude_code_hook"));
    assert!(!Settings::read(&plugin.default_settings()).projects);
    let on = serde_json::json!({ "claude_projects": true });
    assert!(Settings::read(&on).projects);
    // A window that closes lets go of the reading.
    let mut deck = deck(400.0);
    window::forget(&mut deck.state);
    assert!(deck.state.projects.found.is_none());
}
