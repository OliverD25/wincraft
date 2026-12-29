//! The words of `wincraft layout save|forget|desktop`, and the recent
//! activity under `layout list`: the page's list of LayoutKeeper's last log
//! lines, read here so the disk never holds up WinCraft.

use serde_json::{json, Value};

use crate::core::{config, log_tail};

use super::{usage, Usage};

/// The page shows up to 200 lines; this many tell an agent what happened.
const LINES: usize = 20;

/// The door's target and value for these words.
pub(super) fn words(verb: &str, rest: &[String]) -> Result<(String, Option<Value>), Usage> {
    let example = match verb {
        "desktop" => "for example: wincraft layout desktop chrome-1a2b3c \"Desktop 2\"",
        _ => "for example: wincraft layout forget chrome-1a2b3c",
    };
    match (verb, rest) {
        ("save", []) => Ok((String::new(), None)),
        ("save", _) => Err(usage(
            "layout save takes no words: it saves every window",
            "wincraft layout save",
        )),
        ("desktop", [window, desktop]) => Ok((window.clone(), Some(json!(desktop)))),
        // With more words nobody knows where the title ends.
        ("desktop", _) => Err(usage(
            "a window and a desktop are needed, each in quotes",
            example,
        )),
        (_, []) => Err(usage("the window is missing", example)),
        (_, window) => Ok((window.join(" "), None)),
    }
}

pub(super) fn look(action: &str, reply: &mut Value) {
    if action != "layout.list" || reply["ok"] != json!(true) {
        return;
    }
    let lines = log_tail::tail(&config::log_path(), "layout_keeper", LINES);
    let lines: Vec<Value> = lines
        .into_iter()
        .map(|line| json!({"when": line.when, "level": line.level, "text": line.text}))
        .collect();
    reply["data"]["activity"] = json!(lines);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_one_word_or_a_title_and_a_desktop_needs_both_quoted() {
        let typed =
            |words: &[&str]| -> Vec<String> { words.iter().map(|word| word.to_string()).collect() };
        assert_eq!(
            words("forget", &typed(&["My", "notes"])).unwrap(),
            ("My notes".to_string(), None)
        );
        assert_eq!(
            words("desktop", &typed(&["a-1", "Desktop 2"])).unwrap(),
            ("a-1".to_string(), Some(json!("Desktop 2")))
        );
        assert!(words("desktop", &typed(&["a-1"])).is_err());
        assert!(words("desktop", &typed(&["a-1", "Desktop", "2"])).is_err());
        assert!(words("forget", &[]).is_err());
        assert!(words("save", &typed(&["x"])).is_err());
        assert!(words("save", &[]).is_ok());
    }
}
