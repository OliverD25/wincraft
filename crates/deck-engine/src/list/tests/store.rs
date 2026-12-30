//! The file that keeps the user's arrangement: read, written, and kept
//! safe when it is broken or from a newer version.

use super::*;
use crate::chats::{ChatId, BARE_AGENT};

fn scratch(name: &str) -> std::path::PathBuf {
    let folder =
        std::env::temp_dir().join(format!("deck-engine-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    folder
}

fn sample() -> Saved {
    Saved {
        groups: vec![Group {
            id: "g1".into(),
            name: "Work".into(),
            colour: Some(Colour::Green),
            folded: true,
            folder: Some(r"e:\code\wincraft".into()),
            keep: true,
            icon: Some("\u{1f6e0}\u{fe0f}".into()),
            chats: vec!["a".into(), "b".into()],
        }],
        icons: std::collections::BTreeMap::from([(
            "a".to_string(),
            "\u{1f469}\u{200d}\u{1f4bb}".to_string(),
        )]),
        hidden: BTreeSet::from(["c".to_string()]),
        pinned: BTreeSet::from(["a".to_string()]),
        all_folded: true,
        ..Saved::default()
    }
}

#[test]
fn no_file_is_the_first_run_and_a_saved_list_reads_back() {
    let folder = scratch("roundtrip");
    let path = folder.join("list.json");
    assert_eq!(load(&path), Loaded::Missing);
    assert_eq!(Loaded::Missing.start(), (Saved::default(), true));
    std::fs::write(&path, text(&sample()).expect("text")).expect("written");
    let Loaded::Read(read) = load(&path) else {
        panic!("read back");
    };
    assert_eq!(read.version, VERSION);
    assert_eq!(read.groups, sample().groups);
    assert_eq!(read.hidden, sample().hidden);
    assert!(read.all_folded);
    let _ = std::fs::remove_dir_all(&folder);
}

/// The marks of the sub-sessions are read back; a file without them loads,
/// and so does one with a field this version does not know, as an older
/// version meets it.
#[test]
fn the_marks_of_sub_sessions_read_back_and_their_absence_is_fine() {
    let marked = Saved {
        outside_open: BTreeSet::from(["a".to_string()]),
        forgotten_open: true,
        not_needed: BTreeSet::from(["b".to_string()]),
        version: VERSION,
        ..Saved::default()
    };
    let folder = scratch("marks");
    let path = folder.join("list.json");
    let written = text(&marked).expect("text");
    std::fs::write(&path, &written).expect("written");
    assert_eq!(load(&path), Loaded::Read(marked));
    std::fs::write(&path, written.replace("not_needed", "of_a_newer_version")).expect("written");
    let Loaded::Read(read) = load(&path) else {
        panic!("read, not put aside");
    };
    assert!(read.not_needed.is_empty() && read.forgotten_open);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_broken_file_is_kept_aside_and_never_overwritten() {
    let folder = scratch("broken");
    let path = folder.join("list.json");
    std::fs::write(&path, "{ not json").expect("written");
    let aside = folder.join("list.json.bad");
    assert_eq!(load(&path), Loaded::Broken(Some(aside.clone())));
    assert!(!path.exists());
    assert_eq!(std::fs::read_to_string(&aside).expect("kept"), "{ not json");
    // A second broken file does not replace the first one kept aside.
    std::fs::write(&path, "[1").expect("written");
    let second = folder.join("list.json.bad.1");
    assert_eq!(load(&path), Loaded::Broken(Some(second.clone())));
    assert_eq!(std::fs::read_to_string(&aside).expect("kept"), "{ not json");
    assert_eq!(std::fs::read_to_string(&second).expect("kept"), "[1");
    // Starting over is allowed, because the old file is safe.
    assert_eq!(
        Loaded::Broken(Some(aside)).start(),
        (Saved::default(), true)
    );
    assert_eq!(Loaded::Broken(None).start(), (Saved::default(), false));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_file_from_a_newer_version_is_used_but_not_written() {
    let folder = scratch("newer");
    let path = folder.join("list.json");
    std::fs::write(
        &path,
        r#"{"version": 99, "groups": [{"id": "g1", "name": "Later"}], "more": 1}"#,
    )
    .expect("written");
    let loaded = load(&path);
    let Loaded::Newer(saved) = &loaded else {
        panic!("newer");
    };
    assert_eq!(saved.groups[0].name, "Later");
    let (_, writable) = loaded.start();
    assert!(!writable);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn missing_fields_take_their_defaults() {
    let saved: Saved = serde_json::from_str(r#"{"groups": [{"id": "g1"}]}"#).expect("read");
    assert_eq!(saved.groups[0].chats, Vec::<String>::new());
    assert_eq!(saved.groups[0].colour, None);
    assert!(!saved.all_folded && !saved.one_list);
    let text = serde_json::to_string(&Colour::Yellow).expect("written");
    assert_eq!(text, "\"yellow\"");
}

/// The file as 0.26 writes it, with every field and every kind of key.
const BEFORE: &str = r#"{
  "version": 1,
  "groups": [
    {
      "id": "new",
      "name": "New",
      "colour": null,
      "folded": false,
      "folder": null,
      "keep": false,
      "icon": null,
      "chats": []
    },
    {
      "id": "g1",
      "name": "Work",
      "colour": "green",
      "folded": true,
      "folder": "e:\\code\\wincraft",
      "keep": true,
      "icon": "🛠️",
      "chats": [
        "local_0f3a9c1e-1b2d-4c5e-8f60-123456789abc",
        "local_b"
      ]
    }
  ],
  "folded_chats": [
    "local_b"
  ],
  "hidden": [
    "home2/-home-x-app/11111111-2222-4333-8444-555555555555",
    "local_c"
  ],
  "pinned": [
    "home2/-home-x-app/99999999-2222-4333-8444-555555555555"
  ],
  "favorites_ready": true,
  "favorites_folded": true,
  "cold_open": true,
  "gone": {
    "local_c": 1800000000000
  },
  "warm": {
    "fork/0f3a9c1e": 1800000000001
  },
  "notes": {
    "local_b": "Ask \"why\" first"
  },
  "kept": {
    "home2/-home-x-app/11111111-2222-4333-8444-555555555555": "On the server",
    "local_b": "A chat – kept"
  },
  "icons": {
    "local_b": "👩‍💻"
  }
}"#;

/// An older version reads what this one writes, and this one what an older
/// one wrote: only the two fields of the cold chats are left out.
#[test]
fn an_older_file_is_written_back_without_its_cold_fields() {
    let mut saved: Saved = serde_json::from_str(BEFORE).expect("read");
    let mut without: serde_json::Value = serde_json::from_str(BEFORE).expect("read");
    let fields = without.as_object_mut().expect("an object");
    fields.remove("cold_open");
    fields.remove("warm");
    let written = |saved: &Saved| -> serde_json::Value {
        serde_json::from_str(&text(saved).expect("text")).expect("read")
    };
    assert_eq!(written(&saved), without);
    saved.one_list = true;
    saved.all_folded = true;
    saved.messages.insert("local_b".into(), NOW);
    let read: Saved = serde_json::from_value(written(&saved)).expect("read");
    assert_eq!(read, saved);
    assert_eq!(read.version, 1, "an older version may go on writing it");
}

#[test]
fn every_key_of_the_file_names_a_chat_of_the_first_agent() {
    let saved: Saved = serde_json::from_str(BEFORE).expect("read");
    let keys = saved
        .groups
        .iter()
        .flat_map(|group| group.chats.iter())
        .chain(&saved.folded_chats)
        .chain(&saved.hidden)
        .chain(&saved.pinned)
        .chain(saved.gone.keys())
        .chain(saved.notes.keys().chain(saved.kept.keys()))
        .chain(saved.icons.keys());
    let mut seen = 0;
    for key in keys {
        let id = ChatId::from(key.as_str());
        assert_eq!((id.agent(), id.id()), (BARE_AGENT, key.as_str()));
        assert_eq!(id.key(), key);
        seen += 1;
    }
    assert_eq!(seen, 11);
}
