use super::super::tests::{ask, fake, Fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

fn all(target: &Fake) -> Vec<(String, String)> {
    with(target, |store| store.sorted())
        .unwrap()
        .into_iter()
        .map(|item| (item.phrase, item.target))
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(phrase, place)| (phrase.to_string(), place.to_string()))
        .collect()
}

#[test]
fn a_bookmark_is_added_cleaned_listed_and_undone() {
    let mut target = fake();
    let place = Some(json!("D:/Notes/"));
    let dry = ask(
        &mut target,
        "bookmarks.add",
        " my  notes ",
        place.clone(),
        true,
    );
    assert_eq!(dry.reply["changes"][0]["to"], r"D:\Notes");
    assert!(dry.done.is_none() && all(&target).is_empty(), "a dry run");
    let added = ask(&mut target, "bookmarks.add", " my  notes ", place, false);
    assert_eq!(added.reply["ok"], true, "{}", added.reply);
    assert_eq!(all(&target), pairs(&[("my notes", r"D:\Notes")]));
    let list = ask(&mut target, "bookmarks.list", "", None, false).reply;
    assert_eq!(
        list["data"]["bookmarks"][0],
        json!({"phrase": "my notes", "place": r"D:\Notes", "kind": "path"})
    );
    let done = added.done.unwrap();
    assert_eq!(done.what, "added the bookmark my notes");
    undo(&mut target, &done.undo.unwrap());
    assert!(all(&target).is_empty());
    assert_eq!(target.told, 2, "an open Settings page is told each time");
}

#[test]
fn a_taken_phrase_is_refused_and_keeps_its_place() {
    let mut target = fake();
    ask(
        &mut target,
        "bookmarks.add",
        "Docs",
        Some(json!("https://a.test")),
        false,
    );
    let taken = ask(
        &mut target,
        "bookmarks.add",
        "docs",
        Some(json!(r"C:\x")),
        false,
    );
    assert_eq!(exit_of(&taken.reply), Exit::Failed);
    let error = taken.reply["error"].to_string();
    assert!(
        error.contains("already opens") && error.contains("bookmarks edit"),
        "{error}"
    );
    assert_eq!(all(&target), pairs(&[("Docs", "https://a.test")]));
    for (phrase, place) in [("", r"C:\x"), ("x", " ")] {
        let empty = ask(
            &mut target,
            "bookmarks.add",
            phrase,
            Some(json!(place)),
            false,
        );
        assert_eq!(exit_of(&empty.reply), Exit::Failed);
    }
}

#[test]
fn an_edit_changes_what_is_given_and_undo_gives_both_back() {
    let mut target = fake();
    ask(
        &mut target,
        "bookmarks.add",
        "a",
        Some(json!(r"C:\a")),
        false,
    );
    ask(
        &mut target,
        "bookmarks.add",
        "b",
        Some(json!(r"C:\b")),
        false,
    );
    let both = json!({"phrase": "Alpha", "place": r"C:\new\"});
    let edited = ask(&mut target, "bookmarks.edit", "A", Some(both), false);
    assert_eq!(edited.reply["changes"].as_array().unwrap().len(), 2);
    assert_eq!(all(&target), pairs(&[("Alpha", r"C:\new"), ("b", r"C:\b")]));
    undo(&mut target, &edited.done.unwrap().undo.unwrap());
    assert_eq!(all(&target), pairs(&[("a", r"C:\a"), ("b", r"C:\b")]));
    let same = ask(
        &mut target,
        "bookmarks.edit",
        "a",
        Some(json!({"place": r"C:\a"})),
        false,
    );
    assert!(same.done.is_none(), "nothing changed");
    for (phrase, value) in [
        ("a", Some(json!({"phrase": "B"}))),
        ("a", Some(json!({"phrase": " "}))),
        ("zzz", Some(json!({"phrase": "c"}))),
        ("a", None),
    ] {
        let reply = ask(&mut target, "bookmarks.edit", phrase, value, true).reply;
        assert_eq!(exit_of(&reply), Exit::Failed, "{reply}");
    }
}

#[test]
fn a_removed_bookmark_comes_back_unless_its_phrase_was_used_again() {
    let mut target = fake();
    ask(
        &mut target,
        "bookmarks.add",
        "a",
        Some(json!(r"C:\a")),
        false,
    );
    let removed = ask(&mut target, "bookmarks.remove", "A", None, false);
    assert!(all(&target).is_empty());
    let back = removed.done.unwrap().undo.unwrap();
    undo(&mut target, &back);
    assert_eq!(all(&target), pairs(&[("a", r"C:\a")]));
    ask(&mut target, "bookmarks.remove", "a", None, false);
    ask(
        &mut target,
        "bookmarks.add",
        "a",
        Some(json!(r"C:\mine")),
        false,
    );
    undo(&mut target, &back);
    assert_eq!(all(&target), pairs(&[("a", r"C:\mine")]));
    let gone = ask(&mut target, "bookmarks.remove", "zzz", None, false).reply;
    assert_eq!(exit_of(&gone), Exit::Failed);
}
