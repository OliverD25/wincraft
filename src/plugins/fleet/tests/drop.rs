//! Where a dragged chat or group lands, the menus' items and
//! the keyboard's pick order.

use super::*;
use crate::plugins::fleet::drop::*;
use crate::plugins::fleet::edit::GroupSpot;
use crate::plugins::fleet::group_order::Spot;
use crate::plugins::fleet::menu::{
    chat_items, group_items, has_letter, has_number, with_quick, Item,
};
use crate::plugins::fleet::order::ALL_ID;

fn group(id: &str, top: f32) -> Placed {
    Placed {
        kind: Kind::Group { id: id.into() },
        top,
        bottom: top + 24.0,
    }
}

fn row(key: Option<&str>, top: f32) -> Placed {
    Placed {
        kind: Kind::Chat {
            key: key.map(str::to_string),
        },
        top,
        bottom: top + 22.0,
    }
}

/// Group A (0-24) with a (24-46) and its fork (46-68), b (68-90); group B
/// (90-114) with c (114-136); folded group C (136-160); All chats (160-184)
/// with d (184-206); the line of the hidden chats (206-230) with one.
fn screen() -> Vec<Placed> {
    vec![
        group("A", 0.0),
        row(Some("a"), 24.0),
        row(None, 46.0),
        row(Some("b"), 68.0),
        group("B", 90.0),
        row(Some("c"), 114.0),
        group("C", 136.0),
        group(ALL_ID, 160.0),
        row(Some("d"), 184.0),
        Placed {
            kind: Kind::Other,
            top: 206.0,
            bottom: 230.0,
        },
        row(Some("hidden"), 230.0),
    ]
}

/// The group, the place, and where the line (one height) or the mark of the
/// whole group shows.
fn lands(key: &str, y: f32) -> Option<(String, Option<Spot>, Shows)> {
    chat_spot(&screen(), key, y).map(|at| (at.group, at.spot, at.shows))
}

#[test]
fn a_chat_lands_between_two_others_where_the_line_shows() {
    let line = |id: &str, spot: Option<Spot>, y: f32| Some((id.to_string(), spot, Shows::Line(y)));
    let before = |id: &str| Some(Spot::Before(id.into()));
    let after = |id: &str| Some(Spot::After(id.into()));
    // In another group, and from All chats.
    assert_eq!(lands("a", 115.0), line("B", before("c"), 114.0));
    assert_eq!(lands("a", 130.0), line("B", after("c"), 136.0));
    assert_eq!(lands("d", 30.0), line("A", before("a"), 24.0));
    // Over the fork of a, the line is above a or below the fork.
    assert_eq!(lands("d", 50.0), line("A", before("b"), 68.0));
    assert_eq!(lands("d", 44.0), line("A", before("a"), 24.0));
    assert_eq!(lands("d", 85.0), line("A", after("b"), 90.0));
    // In its own group: another place, and the one it has.
    assert_eq!(lands("b", 30.0), line("A", before("a"), 24.0));
    assert_eq!(lands("a", 85.0), line("A", after("b"), 90.0));
    for (key, y, at) in [
        ("a", 30.0, 24.0),
        ("a", 50.0, 68.0),
        ("b", 60.0, 68.0),
        ("b", 85.0, 90.0),
    ] {
        assert_eq!(lands(key, y), line("A", None, at), "{key} {y}");
    }
}

#[test]
fn a_header_a_folded_group_and_all_chats_take_a_chat_as_a_whole() {
    let whole = |id: &str, top: f32, bottom: f32| {
        Some((id.to_string(), Some(Spot::End), Shows::Group(top, bottom)))
    };
    assert_eq!(lands("a", 95.0), whole("B", 90.0, 136.0), "the header");
    assert_eq!(lands("a", 150.0), whole("C", 136.0, 160.0), "folded");
    assert_eq!(lands("a", 200.0), whole(ALL_ID, 160.0, 206.0));
    assert_eq!(lands("a", 10.0), whole("A", 0.0, 90.0), "its own header");
    // The last one is at the end already; the lines at the end and below
    // them take nothing.
    for (key, y) in [
        ("b", 10.0),
        ("d", 170.0),
        ("d", 200.0),
        ("a", 215.0),
        ("a", 240.0),
        ("a", 500.0),
    ] {
        assert_eq!(lands(key, y), None, "{key} {y}");
    }
}

#[test]
fn a_group_lands_above_or_below_the_group_under_the_mouse() {
    let lines = screen();
    assert_eq!(
        group_spot(&lines, 10.0),
        Some((GroupSpot::Before("A".into()), 0.0))
    );
    assert_eq!(
        group_spot(&lines, 80.0),
        Some((GroupSpot::Before("B".into()), 90.0))
    );
    assert_eq!(
        group_spot(&lines, 125.0),
        Some((GroupSpot::Before("C".into()), 136.0))
    );
    assert_eq!(group_spot(&lines, 155.0), Some((GroupSpot::End, 160.0)));
    assert_eq!(group_spot(&lines, 400.0), Some((GroupSpot::End, 160.0)));
}

fn line(depth: usize) -> ChatLine {
    ChatLine {
        kept: false,
        chat: chat("a", Some(r"E:\code\WinCraft"), 1),
        stand_in: false,
        depth,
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

#[test]
fn the_chat_menu_offers_what_fits_the_row() {
    use Item::*;
    assert_eq!(
        chat_items(&line(0), true),
        [
            Open,
            Favorite(true),
            SetIcon,
            Keep(true),
            AddNote,
            Hide,
            Copy,
            RenameChat,
            Separator,
            MoveTo,
            NewWith
        ]
    );
    // A fork stays under its chat: no favorite, no move; it has its own note.
    assert_eq!(
        chat_items(&line(1), true),
        [Open, SetIcon, Keep(true), AddNote, Hide, Copy, RenameChat]
    );
    // A favorite: Remove from favorites in the same place, and Move to
    // group (the group it goes back to), but no new group with it.
    let favorite = ChatLine {
        favorite: true,
        badge: Some(crate::plugins::fleet::favorites::Badge::Number(0)),
        ..line(0)
    };
    assert_eq!(
        chat_items(&favorite, true),
        [
            Open,
            Favorite(false),
            SetIcon,
            Keep(true),
            AddNote,
            Hide,
            Copy,
            RenameChat,
            Separator,
            MoveTo
        ]
    );
    let hidden = ChatLine {
        hidden: true,
        ..line(0)
    };
    assert_eq!(
        chat_items(&hidden, false),
        [Open, Show, Keep(true), Copy, RenameChat]
    );
    let stand_in = ChatLine {
        stand_in: true,
        ..line(0)
    };
    assert_eq!(
        chat_items(&stand_in, true),
        [Favorite(true), Hide, Separator, MoveTo, NewWith]
    );
    // Under the lines at the end: no favorite and no move.
    assert_eq!(
        chat_items(&line(0), false),
        [Open, SetIcon, Keep(true), AddNote, Hide, Copy, RenameChat]
    );
}

#[test]
fn a_chat_with_a_note_can_edit_or_remove_it_and_stand_ins_and_hidden_chats_have_no_note_items() {
    use Item::*;
    let noted = ChatLine {
        note: Some("Test the tray".into()),
        ..line(0)
    };
    assert_eq!(
        chat_items(&noted, true),
        [
            Open,
            Favorite(true),
            SetIcon,
            Keep(true),
            EditNote,
            RemoveNote,
            Hide,
            Copy,
            RenameChat,
            Separator,
            MoveTo,
            NewWith
        ]
    );
    let no_note = |items: Vec<Item>| {
        !items
            .iter()
            .any(|item| matches!(item, AddNote | EditNote | RemoveNote))
    };
    let stand_in = ChatLine {
        stand_in: true,
        ..noted.clone()
    };
    assert!(no_note(chat_items(&stand_in, true)));
    let hidden = ChatLine {
        hidden: true,
        ..noted.clone()
    };
    assert!(no_note(chat_items(&hidden, false)));
    let mut terminal = noted;
    terminal.chat.id = "fork/0f3a".into();
    terminal.chat.terminal = Some("rdehome2:E:/code".to_string());
    assert!(no_note(chat_items(&terminal, true)));
}

#[test]
fn the_group_menu_matches_the_design_with_fold_all_added() {
    use Item::*;
    assert_eq!(
        group_items(false, false),
        [
            Rename,
            FoldGroup,
            FoldAll,
            UnfoldAll,
            Colour,
            SetGroupIcon,
            Separator,
            NewGroup,
            MoveUp,
            MoveDown,
            Separator,
            Ungroup
        ]
    );
    assert_eq!(group_items(true, false)[1], UnfoldGroup);
    let with_icon = group_items(false, true);
    let colour = with_icon.iter().position(|item| *item == Colour).unwrap();
    assert_eq!(
        with_icon[colour + 1..colour + 3],
        [SetGroupIcon, RemoveGroupIcon],
        "the icon items follow Colour, and Remove only with an icon"
    );
}

#[test]
fn up_and_down_walk_groups_and_chats() {
    use crate::plugins::fleet::keys::{picks, step};
    use crate::plugins::fleet::window::Pick;
    let chats = vec![chat("a", None, 1), chat("b", Some(r"E:\code\WinCraft"), 2)];
    let view = View {
        saved: grouped(&chats),
        ..View::default()
    };
    let all = picks(&lines(&chats, &Archived::new(), &view, NOW));
    let g = |id: &str| Pick::Group(id.into());
    let c = |id: &str| Pick::Chat(id.into());
    assert_eq!(all, [g("g1"), c("b"), g(ALL_ID), c("a")]);
    assert_eq!(step(&all, None, false), Some(g("g1")));
    assert_eq!(step(&all, None, true), Some(c("a")));
    assert_eq!(step(&all, Some(&c("b")), false), Some(g(ALL_ID)));
    assert_eq!(step(&all, Some(&c("a")), false), Some(c("a")));
    assert_eq!(step(&all, Some(&g("g1")), true), Some(g("g1")));
    assert!(step::<Pick>(&[], None, false).is_none());
}

#[test]
fn only_a_chat_that_can_be_forked_gets_the_fork_item() {
    use crate::plugins::fleet::fork::Fork;
    use Item::*;
    let id = "0f3a9c1e-1b2d-4c5e-8f60-123456789abc";
    let mut forkable = line(0);
    forkable.chat.fork = Fork::new(id, Some(r"E:\code\WinCraft"));
    assert_eq!(
        chat_items(&forkable, true),
        [
            Open,
            Favorite(true),
            SetIcon,
            Keep(true),
            AddNote,
            Hide,
            Copy,
            RenameChat,
            Fork,
            ForkInApp,
            Separator,
            MoveTo,
            NewWith
        ]
    );
    assert!(!chat_items(&line(0), true).contains(&Fork));
    let stand_in = ChatLine {
        stand_in: true,
        ..forkable.clone()
    };
    assert!(!chat_items(&stand_in, true).contains(&Fork));
    let hidden = ChatLine {
        hidden: true,
        ..forkable
    };
    assert_eq!(
        chat_items(&hidden, false),
        [Open, Show, Keep(true), Copy, RenameChat, Fork, ForkInApp]
    );
}

#[test]
fn rows_in_no_group_and_forks_get_rename_like_other_chats() {
    use Item::*;
    let fork = chat_items(&line(1), false);
    assert!(fork.contains(&RenameChat));
    let alone = chat_items(&line(0), false);
    assert!(alone.contains(&RenameChat));
}

#[test]
fn show_in_app_is_offered_only_for_a_chat_with_a_local_id() {
    let mut desktop = line(0);
    desktop.chat.id = "local_9f2c-41".into();
    assert!(chat_items(&desktop, true).starts_with(&[Item::Open, Item::ShowInApp]));
    let mut stand_in = desktop.clone();
    stand_in.stand_in = true;
    assert!(!chat_items(&stand_in, true).contains(&Item::ShowInApp));
    let mut terminal = desktop.clone();
    terminal.chat.id = "fork/0f3a".into();
    terminal.chat.terminal = Some("rdehome2:E:/code".to_string());
    assert!(!chat_items(&terminal, true).contains(&Item::ShowInApp));
    assert!(!chat_items(&line(0), true).contains(&Item::ShowInApp));
}

#[test]
fn the_quick_access_items_follow_the_favorites_item_and_need_quickjump_and_a_desktop_chat() {
    let mut desktop = line(0);
    desktop.chat.id = "local_9f2c-41".into();
    let items = |number| with_quick(chat_items(&desktop, true), &desktop, number);
    let plain = chat_items(&desktop, true);
    assert_eq!(items(None), plain, "QuickJump off: no items");
    let free = items(Some(None));
    // After Add to favorites, Always keep and the note item, as on the
    // design page.
    let at = free.iter().position(|item| *item == Item::AddNote).unwrap();
    assert_eq!(
        free[at - 3..at],
        [Item::Favorite(true), Item::SetIcon, Item::Keep(true)]
    );
    assert_eq!(
        free[at + 1..at + 3],
        [Item::Quick(None), Item::QuickLetter(None)],
        "the letter item right under the number item"
    );
    assert!(!free.contains(&Item::RemoveQuick));
    let held = items(Some(Some(2)));
    assert_eq!(
        &held[at + 1..at + 3],
        &[Item::Quick(Some(2)), Item::RemoveQuick]
    );
    assert!(!held.iter().any(|item| matches!(item, Item::QuickLetter(_))));
    // A chat holds one place: with letter C, only the letter items.
    let lettered = items(Some(Some(12)));
    assert_eq!(
        &lettered[at + 1..at + 3],
        &[Item::QuickLetter(Some(12)), Item::RemoveQuickLetter]
    );
    assert!(!lettered.iter().any(|item| matches!(item, Item::Quick(_))));
    assert_eq!(has_letter(12), "Quick access letter C");
    // A chat with no local id has no link a pin could open.
    let other = line(0);
    assert_eq!(
        with_quick(chat_items(&other, true), &other, Some(None)),
        chat_items(&other, true)
    );
    // A fork has no Pin: the item follows its note item.
    let mut fork = line(1);
    fork.chat.id = "local_ab".into();
    let fork_items = with_quick(chat_items(&fork, true), &fork, Some(None));
    assert_eq!(
        &fork_items[..6],
        &[
            Item::Open,
            Item::ShowInApp,
            Item::SetIcon,
            Item::Keep(true),
            Item::AddNote,
            Item::Quick(None)
        ]
    );
    assert_eq!(fork_items[6], Item::QuickLetter(None));
    assert_eq!(has_number(9), "Quick access number 0");
}
