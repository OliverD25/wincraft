//! The Favorites group at the top of the list.

use super::*;
use crate::list::favorites::{badge_of, Badge, NUMBERED};

const WC: &str = r"E:\code\WinCraft";

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| id.to_string()).collect()
}

fn view(saved: Saved, favorites: &[&str]) -> View {
    View {
        saved,
        favorites: ids(favorites),
        ..View::default()
    }
}

fn family() -> Vec<Chat> {
    vec![
        chat("a", Some(WC), 1),
        fork("f", "a", 2),
        chat("b", Some(WC), 3),
        chat("c", Some(WC), 4),
    ]
}

fn badge(lines: &[Line], id: &str) -> Option<Badge> {
    chat_line(lines, id).badge
}

#[test]
fn a_favorite_shows_only_in_favorites_with_its_forks_and_its_number() {
    let chats = family();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let got = lines(
        &chats,
        &Archived::new(),
        &view(saved.clone(), &["c", "a"]),
        NOW,
    );
    assert_eq!(
        shape(&got),
        [
            "G Favorites 3",
            "C c 0",
            "C a 0",
            "C f 1",
            "G WinCraft 1",
            "C b 0"
        ]
    );
    assert_eq!(badge(&got, "c"), Some(Badge::Number(0)));
    assert_eq!(badge(&got, "a"), Some(Badge::Number(1)));
    assert_eq!(
        badge(&got, "f"),
        Some(Badge::Empty),
        "a fork keeps the place"
    );
    assert_eq!(badge(&got, "b"), None);
    assert!(chat_line(&got, "a").favorite && !chat_line(&got, "f").favorite);
    // The project group still holds it: that is where it goes back.
    assert!(saved.groups[0].chats.contains(&"a".to_string()));
    let back = lines(&chats, &Archived::new(), &view(saved.clone(), &["c"]), NOW);
    assert_eq!(
        shape(&back),
        [
            "G Favorites 1",
            "C c 0",
            "G WinCraft 3",
            "C a 0",
            "C f 1",
            "C b 0"
        ]
    );
    let folded = Saved {
        favorites_folded: true,
        ..saved
    };
    let got = lines(&chats, &Archived::new(), &view(folded, &["c", "a"]), NOW);
    assert_eq!(shape(&got), ["G Favorites 3", "G WinCraft 1", "C b 0"]);
}

#[test]
fn a_cold_favorite_stays_a_hidden_one_waits_and_a_gone_one_is_a_stand_in() {
    let chats = vec![chat("a", Some(WC), 1), cold("old", Some(WC), 5)];
    let saved = arrange(&Saved::default(), &chats, NOW, DAY_MS);
    let cold_view = View {
        fold_cold: true,
        ..view(saved.clone(), &["old"])
    };
    let got = lines(&chats, &Archived::new(), &cold_view, NOW);
    assert_eq!(&shape(&got)[..2], ["G Favorites 1", "C old 0"]);
    let hidden = Saved {
        hidden: ["a".to_string()].into(),
        ..saved.clone()
    };
    let got = lines(&chats, &Archived::new(), &view(hidden, &["a"]), NOW);
    assert!(!shape(&got).contains(&"G Favorites 1".to_string()));
    let got = lines(&chats, &Archived::new(), &view(saved, &["zz", "a"]), NOW);
    assert_eq!(
        &shape(&got)[..3],
        ["G Favorites 2", "S Chat not found", "C a 0"]
    );
    assert_eq!(badge(&got, "a"), Some(Badge::Number(1)));
}

#[test]
fn the_first_ten_favorites_have_a_number() {
    assert_eq!(badge_of(0), Badge::Number(0));
    assert_eq!(badge_of(NUMBERED - 1), Badge::Number(9));
    assert_eq!(badge_of(NUMBERED), Badge::Empty);
}
