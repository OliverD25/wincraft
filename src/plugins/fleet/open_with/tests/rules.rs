use std::path::Path;

use super::super::apps::{merge, package_of};
use super::super::menu::{rows, Row};
use super::super::{store, Kind, MOST};
use super::*;

fn said(kind: &Kind, apps: Option<&[App]>) -> Vec<String> {
    let word = |row: Row| match row {
        Row::Line => "-".to_string(),
        Row::Head => HEAD.to_string(),
        Row::Looking => LOOKING.to_string(),
        Row::Pick(pick) => pick.label().to_string(),
    };
    rows(kind, apps).into_iter().map(word).collect()
}

#[test]
fn a_film_and_a_text_have_their_apps_and_a_folder_and_a_script_have_none() {
    let end = ["-", COPY_PATH];
    for (file, names) in [
        ("a.mp4", vec!["Film Cutter", "Night Player"]),
        ("a.txt", vec!["Notes"]),
        ("LICENSE", vec![]),
    ] {
        let kind = Kind::of(Path::new(file));
        let apps: Vec<App> = names.iter().map(|name| app(name)).collect();
        let mut all = vec!["Open", CONTAINING, "-", HEAD];
        all.extend(names);
        all.extend([OTHER, ADD]);
        all.extend(end);
        assert_eq!(said(&kind, Some(&apps)), all, "{file}");
    }
    let film = Kind::of(Path::new("a.mp4"));
    assert_eq!(said(&film, None)[3..5], [HEAD, LOOKING]);
    for kind in [Kind::Folder, Kind::of(Path::new("a.ps1"))] {
        let apps = [app("Runner")];
        let short = ["Open", CONTAINING, "-", COPY_PATH];
        assert_eq!(said(&kind, Some(&apps)), short, "{kind:?}");
    }
}

fn merged(chosen: &[&str], offered: &[&str]) -> Vec<String> {
    let of = |names: &[&str]| names.iter().map(|name| app(name)).collect::<Vec<_>>();
    let there = |id: &str| !id.contains("Gone");
    let apps = merge(&of(chosen), of(offered), &there);
    apps.into_iter().map(|app| app.name).collect()
}

#[test]
fn the_users_apps_come_first_none_twice_and_not_too_many() {
    assert_eq!(merged(&["C"], &["A", "B", "C"]), ["C", "A", "B"]);
    assert_eq!(merged(&["Own", "B"], &["A", "B"]), ["Own", "B", "A"]);
    assert_eq!(merged(&["Gone", "A"], &["A"]), ["A"], "it was removed");
    assert_eq!(merged(&[], &["A", "a", "B", "A"]), ["A", "B"]);
    let letters: Vec<String> = (0..MOST).map(|n| format!("App {n}")).collect();
    let letters: Vec<&str> = letters.iter().map(String::as_str).collect();
    let many = merged(&["Own"], &letters);
    assert_eq!(many.len(), MOST);
    assert_eq!(many[..2], ["Own", "App 0"]);

    // An update of a Store app moved its program.
    let before = App {
        id: r"C:\Gone\1.2\B.exe".into(),
        name: "B".into(),
    };
    let apps = merge(&[before], vec![app("A"), app("B")], &|_| false);
    assert_eq!(apps, [app("B"), app("A")]);

    // Windows' own name for the app is the one that shows.
    let old = App {
        name: "Old name".into(),
        ..app("a")
    };
    let apps = merge(&[old], vec![app("A")], &|_| true);
    assert_eq!(apps, [app("A")]);
    // Two programs with one name cannot be told apart in the menu.
    let other = App {
        id: r"D:\a.exe".into(),
        name: "A".into(),
    };
    assert_eq!(merge(&[], vec![app("A"), other], &|_| true).len(), 1);
}

#[test]
fn an_app_of_the_store_is_found_by_its_package() {
    let icon = "@{Shop.Player_11.26.1.0_x64__8wekyb3d8bbwe?ms-resource://Shop/Files/a.png}";
    let package = "Shop.Player_11.26.1.0_x64__8wekyb3d8bbwe";
    assert_eq!(package_of(icon), Some(package));
    for other in [r"C:\Apps\a.exe", r"@C:\Apps\a.dll,-3", "@{odd}", ""] {
        assert_eq!(package_of(other), None, "{other}");
    }
}

#[test]
fn an_app_is_remembered_for_its_file_type() {
    let own = format!("fleet-open-with-store-{}.json", std::process::id());
    let path = std::env::temp_dir().join(own);
    let _ = std::fs::remove_file(&path);
    let names = |ending: &str| -> Vec<String> {
        let apps = store::chosen(&path, ending);
        apps.into_iter().map(|app| app.name).collect()
    };
    assert!(names("mp4").is_empty());
    for name in ["A", "B", "a"] {
        store::remember(&path, "mp4", &app(name));
    }
    store::remember(&path, "txt", &app("Notes"));
    assert_eq!(names("mp4"), ["a", "B"], "the last one first, none twice");
    assert_eq!(names("txt"), ["Notes"]);
    let many: Vec<String> = (0..MOST).map(|n| format!("App {n}")).collect();
    for name in &many {
        store::remember(&path, "mp4", &app(name));
    }
    let newest: Vec<String> = many.into_iter().rev().collect();
    assert_eq!(names("mp4"), newest, "the oldest ones are gone");
    std::fs::write(&path, "{broken").unwrap();
    assert!(names("mp4").is_empty());
    let _ = std::fs::remove_file(&path);
}
