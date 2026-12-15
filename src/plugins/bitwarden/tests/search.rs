//! Searching with several words, typos, folders and notes. Made-up items.

use super::*;

fn item(name: &str) -> Item {
    Item {
        id: name.replace(' ', "-"),
        name: name.to_string(),
        password: true,
        ..Item::default()
    }
}

fn titles(items: &[Item], text: &str) -> Vec<String> {
    rows::item_rows(items, text, 20)
        .into_iter()
        .map(|row| row.title)
        .collect()
}

#[test]
fn every_word_must_match_somewhere_in_any_order() {
    let github = Item {
        username: "ann@example.com".to_string(),
        uri: Some("https://github.com".to_string()),
        folder: "Work".to_string(),
        ..item("GitHub")
    };
    let items = vec![github, item("GitLab")];
    assert_eq!(titles(&items, "git ann"), ["GitHub"]);
    assert_eq!(titles(&items, "ann git"), ["GitHub"]);
    assert_eq!(titles(&items, "work  github.com"), ["GitHub"]);
    assert!(titles(&items, "git zzz").is_empty());
    assert_eq!(titles(&items, "git").len(), 2);
    assert!(rows::score(&items[0], "git ann") > rows::score(&items[0], "ann"));
}

#[test]
fn one_word_scores_as_before() {
    let example = example();
    let letters = crate::ui::fuzzy::score("exam", "Example login");
    assert_eq!(rows::score(&example, "exam"), letters);
    let host = crate::ui::fuzzy::score("ann", "ann@example.com").map(|s| s - 5);
    assert_eq!(rows::score(&example, "ann"), host);
}

#[test]
fn the_name_ranks_above_the_username_the_folder_and_the_notes() {
    let in_name = item("Purple otter");
    let in_username = Item {
        username: "purple.otter@x".to_string(),
        ..item("Alpha")
    };
    let in_folder = Item {
        folder: "Purple otter".to_string(),
        ..item("Beta")
    };
    let in_notes = Item {
        notes: Secret::new("feed the purple otter daily".to_string()),
        ..item("Gamma")
    };
    let items = vec![in_notes, in_folder, in_username, in_name];
    assert_eq!(
        titles(&items, "otter"),
        ["Purple otter", "Alpha", "Beta", "Gamma"]
    );
}

#[test]
fn notes_match_whole_pieces_not_scattered_letters() {
    let note = Item {
        kind: Kind::Note,
        notes: Secret::new("router password is purple-otter".to_string()),
        ..item("Wifi")
    };
    let items = vec![note];
    assert_eq!(titles(&items, "otter"), ["Wifi"]);
    assert_eq!(titles(&items, "Router wifi"), ["Wifi"]);
    assert!(
        titles(&items, "rtpw").is_empty(),
        "letters spread over words"
    );
}

#[test]
fn one_typo_is_forgiven_in_longer_words_and_ranks_lower() {
    let items = vec![item("GitHub"), item("Bank"), item("Gihtub mirror")];
    assert_eq!(titles(&items, "gihtub"), ["Gihtub mirror", "GitHub"]);
    assert_eq!(titles(&items, "githbu"), ["GitHub"], "two letters swapped");
    assert_eq!(titles(&items, "gitjub"), ["GitHub"], "a wrong letter");
    assert_eq!(titles(&items, "giithub"), ["GitHub"], "an extra letter");
    assert_eq!(titles(&items, "gitbu"), ["GitHub"], "a typo in the start");
    assert_eq!(titles(&items, "bnak"), ["Bank"]);
    assert!(titles(&items, "bkn").is_empty(), "too short for a typo");
    let github = "GitHub".to_string();
    assert!(!titles(&items, "gibhtu").contains(&github), "two typos");
    let typo = rows::score(&items[0], "githbu").unwrap();
    let weak = rows::score(&items[0], "h").unwrap();
    assert!(typo < weak, "a typo ranks below any match without one");
}

#[test]
fn typos_also_reach_the_username_folder_and_notes() {
    let card = Item {
        kind: Kind::Card,
        folder: "Travel".to_string(),
        notes: Secret::new("blocked abroad".to_string()),
        ..item("Visa")
    };
    let items = vec![card];
    assert_eq!(titles(&items, "travle"), ["Visa"]);
    assert_eq!(titles(&items, "abraod"), ["Visa"]);
}
