//! The words of `wincraft bookmarks add|edit|remove`, and the look on disk
//! for the places in the reply. The look runs here, in the caller's
//! process, so a share that does not answer never holds up WinCraft.

use std::path::Path;

use serde_json::{json, Value};

use crate::search::bookmarks::{self, Kind};

use super::{usage, Usage};

/// The door's target and value for these words. `new` is what `--phrase`
/// and `--place` gave.
pub(super) fn words(
    verb: &str,
    rest: &[String],
    new: (Option<String>, Option<String>),
) -> Result<(String, Option<Value>), Usage> {
    let example = match verb {
        "add" => "wincraft bookmarks add \"my notes\" \"D:\\Notes\"",
        "edit" => "wincraft bookmarks edit \"my notes\" --place \"D:\\New\"",
        _ => "wincraft bookmarks remove \"my notes\"",
    };
    let wrong = |message: &str| Err(usage(message, &format!("for example: {example}")));
    if verb != "edit" && (new.0.is_some() || new.1.is_some()) {
        return wrong("--phrase and --place are for bookmarks edit");
    }
    match (verb, rest) {
        ("add", [phrase, place]) => Ok((phrase.clone(), Some(json!(place)))),
        // With more words nobody knows where the phrase ends.
        ("add", _) => wrong("a phrase and a place are needed, each in quotes"),
        (_, []) => wrong("the phrase is missing"),
        ("edit", phrase) => {
            let mut value = json!({});
            for (key, text) in [("phrase", new.0), ("place", new.1)] {
                if let Some(text) = text {
                    value[key] = json!(text);
                }
            }
            Ok((phrase.join(" "), Some(value)))
        }
        (_, phrase) => Ok((phrase.join(" "), None)),
    }
}

const NOT_FOUND: &str =
    "That folder or file was not found. Check the spelling, or the drive. It needs its full path.";

/// WinCraft opens the place from its own folder, so a path that is not
/// full never counts as found, though it may be right for this terminal.
fn is_missing(place: &str) -> bool {
    let path = Path::new(place);
    bookmarks::kind(place) == Kind::Path && !(path.is_absolute() && path.exists())
}

/// Says in the reply which places were not found: `found` for each path of
/// a list, a `note` for the new place of a change.
pub(super) fn look(action: &str, reply: &mut Value) {
    if action == "bookmarks.list" {
        let Some(rows) = reply["data"]["bookmarks"].as_array_mut() else {
            return;
        };
        std::thread::scope(|scope| {
            for row in rows.iter_mut().filter(|row| row["kind"] == "path") {
                scope.spawn(move || {
                    let missing = is_missing(row["place"].as_str().unwrap_or_default());
                    row["found"] = json!(!missing);
                });
            }
        });
        return;
    }
    if !matches!(action, "bookmarks.add" | "bookmarks.edit") || reply["ok"] != json!(true) {
        return;
    }
    let changes = reply["changes"].as_array();
    let place = changes
        .into_iter()
        .flatten()
        .find(|change| change["field"] == "place")
        .and_then(|change| change["to"].as_str());
    if place.is_some_and(is_missing) {
        reply["note"] = json!(NOT_FOUND);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn add_takes_two_quoted_words_and_edit_what_its_flags_give() {
        let none = || (None, None);
        assert_eq!(
            words("add", &typed(&["my notes", r"D:\N"]), none()).unwrap(),
            ("my notes".to_string(), Some(json!(r"D:\N")))
        );
        assert!(words("add", &typed(&["my", "notes", r"D:\N"]), none()).is_err());
        assert!(words("add", &typed(&["my notes"]), none()).is_err());
        assert_eq!(
            words("edit", &typed(&["my", "notes"]), (None, Some("x".into()))).unwrap(),
            ("my notes".to_string(), Some(json!({"place": "x"})))
        );
        assert!(words("remove", &[], none()).is_err());
        assert!(words("remove", &typed(&["a"]), (Some("b".into()), None)).is_err());
    }

    #[test]
    fn a_place_that_is_not_there_is_named_in_the_reply() {
        let here = std::env::temp_dir().display().to_string();
        let mut list = json!({"ok": true, "data": {"bookmarks": [
            {"phrase": "a", "place": here, "kind": "path"},
            {"phrase": "b", "place": r"Z:\no\such\folder", "kind": "path"},
            {"phrase": "c", "place": "https://a.test", "kind": "address"},
        ]}});
        look("bookmarks.list", &mut list);
        let rows = &list["data"]["bookmarks"];
        assert_eq!(rows[0]["found"], true);
        assert_eq!(rows[1]["found"], false);
        assert!(rows[2]["found"].is_null());
        let reply = |to: &str| json!({"ok": true, "changes": [{"field": "place", "to": to}]});
        let mut gone = reply(r"Z:\no\such\folder");
        look("bookmarks.add", &mut gone);
        assert_eq!(gone["note"], NOT_FOUND);
        let mut fine = reply(&here);
        look("bookmarks.add", &mut fine);
        assert!(fine["note"].is_null());
    }
}
