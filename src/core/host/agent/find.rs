//! `wincraft setting find <text>`: the Settings search box for agents. It
//! only reads, and answers with the same rows in the same order the box
//! shows, so an agent can tell the user where a setting is.

use super::*;
use crate::core::settings_index;

/// The most rows one answer holds; the best come first.
const MOST: usize = 30;

pub(super) fn setting_find(target: &dyn Target, text: &str) -> Outcome {
    let action = "setting.find";
    if text.trim().is_empty() {
        return Outcome::reply(agent_door::failed(
            action,
            "the words to look for are missing",
            "wincraft setting find dark mode",
        ));
    }
    let all = target.settings_index();
    let hits = settings_index::find(&all, text);
    let rows: Vec<Value> = hits
        .iter()
        .take(MOST)
        .map(|hit| {
            json!({
                "key": match hit.entry.kind {
                    settings_index::Kind::Hotkey => target.hotkey_name(&hit.entry.key),
                    _ => hit.entry.key.clone(),
                },
                "kind": hit.entry.kind.name(),
                "label": hit.entry.label,
                "where": hit.entry.at,
                "score": hit.score,
            })
        })
        .collect();
    Outcome::reply(agent_door::ok(
        action,
        json!({ "matches": rows, "total": hits.len() }),
    ))
}
