//! The status marks and the rows, painted on a headless screen.

use egui::{pos2, vec2, Rect};

use deck_engine::list::subs::Eye;

use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::{self, Click};
use crate::plugins::fleet::marks;
use crate::plugins::fleet::rows::{self, GroupState, Look};
use crate::plugins::fleet::sections;
use crate::plugins::fleet::store::Colour;
use crate::plugins::fleet::{MarkStyle, Settings};

const ALL_MARKS: [Mark; 11] = [
    Mark::NeedsApproval,
    Mark::AsksYou,
    Mark::DoneNotSeen,
    Mark::Working,
    Mark::Background,
    Mark::Idle(Age::Fresh),
    Mark::Idle(Age::Cooling),
    Mark::Idle(Age::Cold),
    Mark::Idle(Age::Frozen),
    Mark::Stopped,
    Mark::Failed,
];

pub(super) fn line_of(chat: Chat) -> ChatLine {
    ChatLine {
        kept: false,
        chat,
        stand_in: false,
        depth: 0,
        favorite: false,
        badge: None,
        hidden: false,
        adding: false,
        icon: Default::default(),
        inbox: None,
        subs: Default::default(),
        no_window: false,
        note: None,
    }
}

fn row_rect() -> Rect {
    Rect::from_min_size(pos2(0.0, 40.0), vec2(360.0, 34.0))
}

#[test]
fn every_mark_paints_in_every_style_and_the_words_come_with_the_words_style() {
    for mode in [ThemeChoice::Light, ThemeChoice::Dark] {
        let mut screen = Screen::new(mode);
        let tokens = screen.tokens();
        for mark in ALL_MARKS.into_iter().chain([Mark::Unknown]) {
            for style in [MarkStyle::Off, MarkStyle::Shapes, MarkStyle::ShapesAndWords] {
                let mut used = 0.0;
                let painted = screen.frame(Vec::new(), |ui| {
                    used = marks::paint(
                        ui.painter(),
                        pos2(10.0, 10.0),
                        mark,
                        style,
                        &tokens,
                        Some(0.4),
                    );
                });
                match style {
                    MarkStyle::Off => {
                        assert_eq!(used, 0.0, "{mark:?}");
                        assert_eq!(painted.shapes, 0);
                    }
                    MarkStyle::Shapes => {
                        assert_eq!(used, marks::SIZE);
                        assert!(painted.shapes > 0, "{mark:?} paints a shape");
                        assert!(painted.texts.is_empty());
                    }
                    MarkStyle::ShapesAndWords => {
                        assert!(used >= marks::WORD_WIDTH, "names line up");
                        assert!(painted.has(mark.word()), "{mark:?}: {:?}", painted.texts);
                    }
                }
            }
        }
    }
}

#[test]
fn a_mark_has_its_own_colour_and_the_widths_are_the_styles() {
    let screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    assert_eq!(marks::colour(Mark::NeedsApproval, &tokens), tokens.warning);
    assert_eq!(marks::colour(Mark::AsksYou, &tokens), tokens.warning);
    assert_eq!(marks::colour(Mark::DoneNotSeen, &tokens), tokens.success);
    assert_eq!(marks::colour(Mark::Working, &tokens), tokens.info);
    assert_eq!(marks::colour(Mark::Failed, &tokens), tokens.danger);
    assert_eq!(marks::colour(Mark::Idle(Age::Frozen), &tokens), tokens.info);
    assert_eq!(
        marks::colour(Mark::Idle(Age::Cooling), &tokens),
        tokens.text_disabled
    );
    assert_eq!(marks::width(MarkStyle::Off), 0.0);
    assert_eq!(marks::width(MarkStyle::Shapes), marks::SIZE);
    assert_eq!(marks::width(MarkStyle::ShapesAndWords), marks::WORD_WIDTH);
}

#[test]
fn the_working_ring_turns_with_the_clock() {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let mut count = Vec::new();
    for clock in [Some(0.0), Some(0.5), Some(1.8)] {
        let painted = screen.frame(Vec::new(), |ui| {
            marks::shape(
                ui.painter(),
                Rect::from_min_size(pos2(0.0, 0.0), vec2(14.0, 14.0)),
                Mark::Working,
                &tokens,
                clock,
            );
        });
        count.push(painted.shapes);
    }
    assert!(count.iter().all(|n| *n == count[0] && *n >= 2), "{count:?}");
    let painted = screen.frame(Vec::new(), |ui| {
        marks::stand_in(
            ui.painter(),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(14.0, 14.0)),
            &tokens,
        );
    });
    assert!(painted.shapes >= 4, "a dashed square has several dashes");
}

#[test]
fn a_chat_row_shows_its_name_branch_time_jobs_and_text_line() {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let mut one = chat("a", Some(r"E:\code\WinCraft"), 1);
    one.jobs = 2;
    one.model = Some("claude-opus-5-5".into());
    one.text = Some("Run the tests?".into());
    let line = line_of(one);
    let full = Settings {
        model: true,
        ..Settings::default()
    };
    let mut paint = |settings: &Settings, selected: bool, hovered: bool| {
        let look = Look {
            tokens: &tokens,
            settings,
            now: NOW,
            clock: None,
            shares: &Default::default(),
            find: "",
            agents: &Default::default(),
        };
        screen.frame(Vec::new(), |ui| {
            rows::chat(ui.painter(), row_rect(), &line, &look, hovered, selected);
        })
    };
    let plain = paint(&full, false, false);
    assert!(plain.has("Chat a"));
    assert!(!plain.has("main"), "the branch is on the page at the right");
    assert!(plain.has("Run the tests?"), "the text line");
    let hovered = paint(&full, false, true);
    let selected = paint(&full, true, false);
    assert!(hovered.shapes > plain.shapes, "a hover fill");
    assert!(selected.shapes > hovered.shapes, "a fill and a border");

    let bare = Settings {
        text: false,
        time: false,
        branch: false,
        jobs: false,
        mark: MarkStyle::Off,
        ..Settings::default()
    };
    let painted = paint(&bare, false, false);
    assert!(painted.has("Chat a"));
    assert!(!painted.has("Run the tests?"));
    assert!(!painted.has("main"));
    assert!(painted.shapes < plain.shapes);
}

/// The texts of one row, 500 points wide.
fn texts(chat: Chat, settings: &Settings) -> Vec<String> {
    let mut screen = Screen::sized(ThemeChoice::Dark, vec2(500.0, 200.0));
    let tokens = screen.tokens();
    let line = line_of(chat);
    let look = Look {
        tokens: &tokens,
        settings,
        now: NOW,
        clock: None,
        shares: &Default::default(),
        find: "",
        agents: &Default::default(),
    };
    let row = Rect::from_min_size(pos2(0.0, 40.0), vec2(500.0, 34.0));
    let painted = screen.frame(Vec::new(), |ui| {
        rows::chat(ui.painter(), row, &line, &look, false, false);
    });
    painted.texts
}

#[test]
fn the_branch_shows_when_asked_and_the_server_always() {
    let mut one = chat("a", Some(r"E:\code\WinCraft"), 1);
    one.server = Some("home2".into());
    let row = texts(one.clone(), &Settings::default());
    assert!(row.contains(&"home2".to_string()), "{row:?}");
    let on = Settings {
        branch: true,
        ..Settings::default()
    };
    let row = texts(one, &on);
    assert!(row.contains(&"home2 \u{b7} main".to_string()), "{row:?}");
}

#[test]
fn the_status_word_starts_the_line_of_text() {
    let words = Settings {
        mark: MarkStyle::ShapesAndWords,
        ..Settings::default()
    };
    let line = |mark: Mark, text: Option<&str>| {
        let mut one = chat("a", None, 1);
        one.mark = mark;
        one.text = text.map(String::from);
        texts(one, &words)
    };
    let idle = Mark::Idle(Age::Fresh);
    for (mark, text, shown) in [
        (idle, Some("Last: All done."), "Idle \u{b7} All done."),
        (idle, None, "Idle"),
        (
            Mark::AsksYou,
            Some("Which one?"),
            "Asks you \u{b7} Which one?",
        ),
        (Mark::Stopped, Some("You stopped it"), "You stopped it"),
        (
            Mark::WaitsOnServer,
            Some("Waits on home2"),
            "Waits on home2",
        ),
    ] {
        let row = line(mark, text);
        assert!(row.contains(&shown.to_string()), "{shown}: {row:?}");
    }
    let one_line = Settings {
        text: false,
        ..words.clone()
    };
    let row = texts(chat("a", None, 1), &one_line);
    assert!(
        row.contains(&"Idle".to_string()),
        "after the shape: {row:?}"
    );
}

/// The amber dot took its room from the name while the tag kept its own.
#[test]
fn the_name_is_whole_before_the_tag_gets_room() {
    let mut one = chat("a", None, 1);
    one.title = "Tag photos by place".into();
    one.news = true;
    one.model = Some("claude-sonnet-5-6".into());
    let settings = Settings {
        model: true,
        ..Settings::default()
    };
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let line = line_of(one);
    for width in 230..330 {
        let look = Look {
            tokens: &tokens,
            settings: &settings,
            now: NOW,
            clock: None,
            shares: &Default::default(),
            find: "",
            agents: &Default::default(),
        };
        let row = Rect::from_min_size(pos2(0.0, 40.0), vec2(width as f32, 34.0));
        let painted = screen.frame(Vec::new(), |ui| {
            rows::chat(ui.painter(), row, &line, &look, false, false);
        });
        let whole = painted
            .texts
            .iter()
            .any(|text| text == "Tag photos by place");
        let tag = painted.texts.iter().any(|text| text.starts_with("sonnet"));
        assert!(whole || !tag, "{width}: {:?}", painted.texts);
    }
}

#[test]
fn forks_stand_ins_and_folded_parents_are_drawn_differently() {
    let mut screen = Screen::new(ThemeChoice::Light);
    let tokens = screen.tokens();
    let look_settings = Settings::default();
    let mut shapes = |line: &ChatLine, settings: &Settings| {
        let look = Look {
            tokens: &tokens,
            settings,
            now: NOW,
            clock: None,
            shares: &Default::default(),
            find: "",
            agents: &Default::default(),
        };
        screen.frame(Vec::new(), |ui| {
            rows::chat(ui.painter(), row_rect(), line, &look, false, false);
        })
    };
    let top = line_of(chat("p", Some(r"E:\code\WinCraft"), 1));
    let mut child = line_of(fork("f", "p", 2));
    child.depth = 1;
    child.subs.short = Some("the short one".into());
    let mut main = top.clone();
    main.subs.count = 3;
    let mut at_right = child.clone();
    at_right.depth = 0;
    at_right.subs.eye = Some(Eye {
        open: true,
        hidden: false,
    });
    let mut closed = at_right.clone();
    closed.subs.eye = Some(Eye {
        open: false,
        hidden: true,
    });
    let mut stand = top.clone();
    stand.stand_in = true;
    stand.chat.title = "Old one \u{b7} archived".into();
    let mut hidden = top.clone();
    hidden.hidden = true;

    let base = shapes(&top, &look_settings);
    let thin = shapes(&child, &look_settings);
    assert!(thin.has("the short one") && !thin.has("Chat f"));
    let name = |painted: &super::screen::Painted, words: &str| painted.at(words);
    assert!(name(&thin, "the short one").x > name(&base, "Chat p").x);
    let f = shapes(&main, &look_settings);
    assert!(f.shapes > base.shapes && f.has("3"), "{:?}", f.texts);
    let open = shapes(&at_right, &look_settings);
    let struck = shapes(&closed, &look_settings);
    assert!(open.shapes > thin.shapes, "the eye");
    assert_eq!(struck.shapes, open.shapes + 1, "the line through it");
    let s = shapes(&stand, &look_settings);
    assert!(s.has("archived"));
    assert!(shapes(&hidden, &look_settings).has("Chat p"));
    let off = Settings {
        mark: MarkStyle::Off,
        ..Settings::default()
    };
    assert!(shapes(&stand, &off).has("Old one"));
    let words = Settings {
        mark: MarkStyle::ShapesAndWords,
        ..Settings::default()
    };
    assert!(shapes(&top, &words).has("Idle"));
}

#[test]
fn a_long_name_is_cut_and_a_narrow_row_does_not_panic() {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let settings = Settings {
        model: true,
        ..Settings::default()
    };
    let mut long = chat("l", Some(r"E:\code\WinCraft"), 1);
    long.title = "A very long name that cannot fit in a narrow window at all".into();
    long.jobs = 12;
    long.text = Some("x".repeat(300));
    let mut line = line_of(long);
    line.subs.count = 9;
    for width in [40.0, 90.0, 160.0, 360.0] {
        let look = Look {
            tokens: &tokens,
            settings: &settings,
            now: NOW,
            clock: Some(0.1),
            shares: &Default::default(),
            find: "",
            agents: &Default::default(),
        };
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 34.0));
        let painted = screen.frame(Vec::new(), |ui| {
            rows::chat(ui.painter(), rect, &line, &look, false, false);
        });
        assert!(painted.shapes > 0, "width {width}");
    }
}

fn group_line(name: &str, folded: bool, colour: Option<Colour>, roll: Mark) -> GroupLine {
    GroupLine {
        key: "g1".into(),
        name: name.into(),
        colour,
        chats: 4,
        folded,
        icon: None,
        roll,
        roll_since: Some(NOW - MIN),
    }
}

#[test]
fn group_headers_open_folded_coloured_and_being_renamed() {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let settings = Settings::default();
    let off = Settings {
        mark: MarkStyle::Off,
        ..Settings::default()
    };
    let rect = Rect::from_min_size(pos2(0.0, 30.0), vec2(360.0, 24.0));
    let mut draw = |line: &GroupLine, set: &Settings, state: GroupState| {
        let look = Look {
            tokens: &tokens,
            settings: set,
            now: NOW,
            clock: None,
            shares: &Default::default(),
            find: "",
            agents: &Default::default(),
        };
        let mut room = Rect::NOTHING;
        let painted = screen.frame(Vec::new(), |ui| {
            room = rows::group(ui.painter(), rect, line, &look, state);
        });
        (painted, room)
    };
    let (open, _) = draw(
        &group_line("Alpha", false, None, Mark::Working),
        &settings,
        GroupState::default(),
    );
    assert!(open.has("Alpha") && open.has("4"));
    let (folded, _) = draw(
        &group_line("Alpha", true, None, Mark::Working),
        &settings,
        GroupState::default(),
    );
    assert!(folded.has("4 chats"), "{:?}", folded.texts);
    assert!(folded.shapes > open.shapes, "the urgent mark inside");
    let (no_mark, _) = draw(
        &group_line("Alpha", true, None, Mark::Working),
        &off,
        GroupState::default(),
    );
    assert!(no_mark.shapes < folded.shapes);
    for colour in Colour::ALL {
        let (dotted, _) = draw(
            &group_line("Beta", false, Some(colour), Mark::Idle(Age::Fresh)),
            &settings,
            GroupState {
                hovered: true,
                ..GroupState::default()
            },
        );
        assert!(dotted.shapes > open.shapes, "{colour:?}: a dot and a hover");
    }
    let (picked, room) = draw(
        &group_line("Alpha", false, None, Mark::Working),
        &settings,
        GroupState {
            selected: true,
            ..GroupState::default()
        },
    );
    assert!(picked.shapes > open.shapes);
    let (renaming, field) = draw(
        &group_line("Alpha", false, None, Mark::Working),
        &settings,
        GroupState {
            renaming: true,
            ..GroupState::default()
        },
    );
    assert!(!renaming.has("Alpha"), "the field takes the name's place");
    assert!(field.width() > 0.0 && room.width() > 0.0);
}

#[test]
fn the_cold_the_hidden_and_the_drop_lines() {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let settings = Settings::default();
    let look = Look {
        tokens: &tokens,
        settings: &settings,
        now: NOW,
        clock: None,
        shares: &Default::default(),
        find: "",
        agents: &Default::default(),
    };
    let rect = Rect::from_min_size(pos2(0.0, 30.0), vec2(360.0, 28.0));
    let cold_line = sections::ColdLine {
        chats: 5,
        days: (2, 30),
        open: false,
    };
    let (line, seen) = (&cold_line, &look);
    let cold = |hovered, selected| {
        move |ui: &mut egui::Ui| sections::cold(ui.painter(), rect, line, seen, hovered, selected)
    };
    let plain = screen.frame(Vec::new(), cold(false, false));
    let hovered = screen.frame(Vec::new(), cold(true, false));
    let selected = screen.frame(Vec::new(), cold(false, true));
    assert!(plain.has(sections::COLD_TITLE), "{:?}", plain.texts);
    assert!(
        plain.has("5 chats \u{b7} 2 \u{2013} 30 days"),
        "{:?}",
        plain.texts
    );
    assert_eq!(hovered.shapes, plain.shapes + 1);
    assert_eq!(selected.shapes, plain.shapes + 2, "a fill and an outline");
    for open in [false, true] {
        let line = HiddenLine { chats: 2, open };
        let a = screen.frame(Vec::new(), |ui| {
            rows::hidden(ui.painter(), rect, &line, &look, false)
        });
        let b = screen.frame(Vec::new(), |ui| {
            rows::hidden(ui.painter(), rect, &line, &look, true)
        });
        assert!(a.has(&hidden_label(2)), "{:?}", a.texts);
        assert_eq!(b.shapes, a.shapes + 1);
    }
    let dropped = screen.frame(Vec::new(), |ui| {
        rows::drop_line(ui.painter(), rect, 40.0, &tokens)
    });
    assert_eq!(dropped.shapes, 1);
    assert_eq!(rows::colour_of(Colour::Red, &tokens), tokens.danger);
    assert_eq!(
        rows::colour_of(Colour::Grey, &tokens),
        tokens.text_secondary
    );
}

#[test]
fn row_heights_and_the_drawn_body() {
    let two = Settings::default();
    let one = Settings {
        one_line: true,
        ..Settings::default()
    };
    let g = Line::Group(group_line("A", false, None, Mark::Idle(Age::Fresh)));
    let c = Line::Chat(Box::new(line_of(chat("a", None, 1))));
    let k = Line::Forgotten(deck_engine::list::outside::ForgottenLine {
        chats: 1,
        open: false,
    });
    let h = Line::Hidden(HiddenLine {
        chats: 1,
        open: false,
    });
    assert_eq!(rows::height(&c, false, &one), rows::ROW);
    assert_eq!(rows::height(&c, false, &two), rows::ROW_TWO);
    // Design section 31: a 24 px header; 4 px more above every group but the
    // first; 26 px for the cold chats' line and 6 px above it.
    assert_eq!(rows::height(&g, true, &two), 24.0, "the first group");
    assert_eq!(rows::height(&g, false, &two), 28.0);
    assert_eq!(rows::height(&k, false, &one), 32.0);
    assert_eq!(rows::height(&k, true, &one), 26.0, "nothing above it");
    assert_eq!(
        rows::height(&h, true, &one),
        rows::FOLD_LINE + rows::FOLD_GAP
    );
    let whole = Rect::from_min_size(pos2(0.0, 100.0), vec2(300.0, 42.0));
    assert_eq!(rows::body(&g, whole).height(), 24.0);
    assert_eq!(rows::body(&k, whole).height(), 26.0);
    assert_eq!(rows::body(&k, whole).bottom(), whole.bottom());
    assert_eq!(rows::body(&h, whole).height(), rows::FOLD_LINE);
    assert_eq!(rows::body(&c, whole), whole, "a chat row has no gap above");
}

#[test]
fn the_header_counts_and_the_seven_buttons() {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, header::HEIGHT));
    let counts = vec![
        (Mark::NeedsApproval, 2),
        (Mark::AsksYou, 1),
        (Mark::Working, 3),
        (Mark::DoneNotSeen, 4),
    ];
    let mut got: Vec<Option<Click>> = Vec::new();
    let state = Settings::default();
    let mut gear_clicks = 0;
    let mut draw = |ui: &mut egui::Ui| {
        let mut quick = crate::plugins::fleet::quick::Quick::default();
        let clicked = header::show(
            ui,
            rect,
            &counts[..2],
            &state,
            &tokens,
            &mut quick,
            Default::default(),
        );
        if quick.toggle {
            gear_clicks += 1;
        }
        if clicked.is_some() {
            got.push(clicked);
        }
    };
    let painted = screen.settle(&mut draw);
    assert!(
        !painted.has("Only open windows"),
        "the switch lives in the gear menu"
    );
    assert!(painted.has("2") && painted.has("1"), "{:?}", painted.texts);
    let middle = header::HEIGHT / 2.0;
    let close = pos2(360.0 - 4.0 - 11.0, middle);
    let maximize = pos2(close.x - 3.0 - 22.0, middle);
    let minimize = pos2(maximize.x - 3.0 - 22.0, middle);
    let right_part = pos2(minimize.x - 3.0 - 22.0, middle);
    let mini = pos2(right_part.x - 3.0 - 22.0, middle);
    let pin = pos2(mini.x - 3.0 - 22.0, middle);
    let gear = pos2(pin.x - 3.0 - 22.0, middle);
    screen.click(close, &mut draw);
    screen.click(maximize, &mut draw);
    screen.click(minimize, &mut draw);
    screen.click(right_part, &mut draw);
    screen.click(mini, &mut draw);
    screen.click(pin, &mut draw);
    screen.click(gear, &mut draw);
    assert_eq!(
        got,
        [
            Some(Click::Close),
            Some(Click::Maximize),
            Some(Click::Minimize),
            Some(Click::RightPart),
            Some(Click::Mini),
            Some(Click::Pin)
        ]
    );
    assert_eq!(gear_clicks, 1, "the gear asks for the quick settings");

    // At the window's default width all four counts fit, now that the
    // switch is gone from the header.
    let narrow = Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, header::HEIGHT));
    let painted = Screen::new(ThemeChoice::Dark).settle(&mut |ui: &mut egui::Ui| {
        header::show(
            ui,
            narrow,
            &counts,
            &state,
            &tokens,
            &mut Default::default(),
            Default::default(),
        );
    });
    assert!(painted.has("4"), "{:?}", painted.texts);
    let off_state = Settings {
        only_open: true,
        stay_on_top: false,
        mark: MarkStyle::Off,
        ..Settings::default()
    };
    let on = Screen::new(ThemeChoice::Light).frame(Vec::new(), |ui| {
        header::show(
            ui,
            rect,
            &counts,
            &off_state,
            &tokens,
            &mut Default::default(),
            Default::default(),
        );
    });
    assert!(on.shapes > 0);
    let words = Settings {
        mark: MarkStyle::ShapesAndWords,
        ..Settings::default()
    };
    let narrow = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, header::HEIGHT));
    let few = Screen::new(ThemeChoice::Light).frame(Vec::new(), |ui| {
        header::show(
            ui,
            narrow,
            &counts,
            &words,
            &tokens,
            &mut Default::default(),
            Default::default(),
        );
    });
    assert!(
        few.shapes > 0 && !few.has("4"),
        "the counts that do not fit are left out"
    );
}

/// "Update to 0.6.0" shows only while there is one, and gives way to the
/// counts step by step.
#[test]
fn the_update_button_shows_what_fits_beside_the_counts() {
    let counts = vec![
        (Mark::NeedsApproval, 2),
        (Mark::AsksYou, 1),
        (Mark::Working, 3),
        (Mark::DoneNotSeen, 4),
    ];
    let draw = |width: f32, update: Option<&str>, click: bool| {
        let mut screen = Screen::sized(ThemeChoice::Dark, vec2(width, 200.0));
        let tokens = screen.tokens();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, header::HEIGHT));
        let mut hit = None;
        let mut frame = |ui: &mut egui::Ui| {
            let mut quick = crate::plugins::fleet::quick::Quick::default();
            quick.update = update.map(str::to_string);
            let settings = Settings::default();
            let window = Default::default();
            hit = header::show(ui, rect, &counts, &settings, &tokens, &mut quick, window).or(hit);
        };
        let painted = screen.settle(&mut frame);
        if click {
            let gear_left = width - 4.0 - 7.0 * 25.0 + 3.0;
            screen.click(
                pos2(gear_left - 8.0 - 11.0, header::HEIGHT / 2.0),
                &mut frame,
            );
        }
        for (_, count) in &counts {
            assert!(
                painted.has(&count.to_string()),
                "{width}: {:?}",
                painted.texts
            );
        }
        let words = painted.texts.iter().map(|text| format!("{text:?}"));
        let words = words
            .filter(|text| text.contains("Update"))
            .collect::<String>();
        (words, hit)
    };
    assert_eq!(
        draw(1463.0, None, true),
        (String::new(), None),
        "up to date"
    );
    let (words, hit) = draw(1463.0, Some("0.6.0"), true);
    assert!(words.contains("Update to 0.6.0"), "{words}");
    assert_eq!(hit, Some(Click::Update));
    let (words, hit) = draw(390.0, Some("0.6.0"), true);
    assert!(
        words.contains("Update") && !words.contains("0.6.0"),
        "{words}"
    );
    assert_eq!(hit, Some(Click::Update));
    let (words, hit) = draw(360.0, Some("0.6.0"), true);
    assert_eq!(
        (words.as_str(), hit),
        ("", Some(Click::Update)),
        "the arrow"
    );
}
