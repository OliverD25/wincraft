//! The door's bookmarks: list, add, edit and remove. It changes the store
//! that the palette and the Bookmarks settings page share, by the same
//! rules as the page's forms. Whether a place exists is looked for in the
//! caller's process (`agent_cli::bookmarks`): a share that does not answer
//! can take seconds, and must not hold up the host.

use super::*;
use crate::search::bookmarks::{self, Bookmark, Kind, Store};

const LIST_HINT: &str = "wincraft bookmarks list shows every bookmark";

fn with<T>(target: &dyn Target, act: impl FnOnce(&mut Store) -> T) -> Option<T> {
    let shared = target.bookmarks()?;
    let mut store = shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    Some(act(&mut store))
}

fn none_here(action: &str) -> Outcome {
    Outcome::reply(agent_door::failed(
        action,
        &format!("{} has no bookmarks", app().name),
        "wincraft help lists the commands",
    ))
}

fn change(id: &str, field: &str, from: Option<&str>, to: Option<&str>) -> Change {
    Change::new("bookmark", id, field, json!(from), json!(to))
}

/// The bookmark reads back as `wanted`, and the file took it.
fn verified(target: &dyn Target, phrase: &str, wanted: Option<&str>) -> Verify {
    let passed = with(target, |store| {
        store.is_saved() && store.find(phrase).map(|item| item.target.as_str()) == wanted
    });
    Verify {
        passed: passed == Some(true),
        checks: 1,
    }
}

pub(super) fn bookmarks_list(target: &dyn Target) -> Outcome {
    let action = "bookmarks.list";
    let Some(items) = with(target, |store| store.sorted()) else {
        return none_here(action);
    };
    let rows: Vec<Value> = items
        .iter()
        .map(|item| {
            let kind = match bookmarks::kind(&item.target) {
                Kind::Url => "address",
                Kind::Path => "path",
            };
            json!({"phrase": item.phrase, "place": item.target, "kind": kind})
        })
        .collect();
    Outcome::reply(agent_door::ok(action, json!({ "bookmarks": rows })))
}

pub(super) fn bookmarks_add(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "bookmarks.add";
    let place = request.value.as_ref().and_then(Value::as_str).unwrap_or("");
    let checked = with(target, |store| {
        let new = store.check_new(&request.target, place)?;
        if !request.dry_run {
            store.set(&new.0, &new.1, bookmarks::now());
        }
        Ok::<_, String>(new)
    });
    let (phrase, place) = match checked {
        None => return none_here(action),
        Some(Ok(new)) => new,
        Some(Err(message)) => {
            let hint = "a phrase that is taken: wincraft bookmarks edit \"<phrase>\" --place \"<new>\"; for example: wincraft bookmarks add \"notes\" \"D:\\Notes\"";
            return Outcome::reply(agent_door::failed(action, &message, hint));
        }
    };
    let changes = vec![change(&phrase, "place", None, Some(&place))];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    target.bookmarks_changed();
    let verify = verified(target, &phrase, Some(&place));
    let what = format!("added the bookmark {phrase}");
    let undo = Undo::Bookmark {
        now: Some(phrase),
        was: None,
    };
    finish(action, changes, verify, what, Some(undo))
}

pub(super) fn bookmarks_edit(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "bookmarks.edit";
    let new = |key: &str| {
        let value = request.value.as_ref()?.get(key)?;
        value.as_str().map(str::to_string)
    };
    let was = match with(target, |store| store.find(&request.target).cloned()) {
        None => return none_here(action),
        Some(None) => return missing(action, &request.target),
        Some(Some(was)) => was,
    };
    let (new_phrase, new_place) = (new("phrase"), new("place"));
    if new_phrase.is_none() && new_place.is_none() {
        return Outcome::reply(agent_door::failed(
            action,
            "nothing to change was given",
            "add --phrase \"<new>\", --place \"<new>\" or both",
        ));
    }
    let phrase = bookmarks::clean_phrase(new_phrase.as_deref().unwrap_or(&was.phrase));
    let place = bookmarks::clean_target(new_place.as_deref().unwrap_or(&was.target));
    let checked = with(target, |store| {
        store.check_edit(&was.phrase, &phrase, &place)
    });
    if let Some(Err(error)) = checked {
        return Outcome::reply(agent_door::failed(action, &error.words(&phrase), LIST_HINT));
    }
    let mut changes = Vec::new();
    if phrase != was.phrase {
        changes.push(change(
            &was.phrase,
            "phrase",
            Some(&was.phrase),
            Some(&phrase),
        ));
    }
    if place != was.target {
        changes.push(change(
            &was.phrase,
            "place",
            Some(&was.target),
            Some(&place),
        ));
    }
    if changes.is_empty() || request.dry_run {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &changes, None));
    }
    with(target, |store| store.edit(&was.phrase, &phrase, &place));
    target.bookmarks_changed();
    let verify = verified(target, &phrase, Some(&place));
    let what = if phrase == was.phrase {
        format!("changed the place of the bookmark {phrase}")
    } else {
        format!("renamed the bookmark {} to {phrase}", was.phrase)
    };
    let undo = Undo::Bookmark {
        now: Some(phrase),
        was: Some(was),
    };
    finish(action, changes, verify, what, Some(undo))
}

pub(super) fn bookmarks_remove(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "bookmarks.remove";
    let was = match with(target, |store| store.find(&request.target).cloned()) {
        None => return none_here(action),
        Some(None) => return missing(action, &request.target),
        Some(Some(was)) => was,
    };
    let changes = vec![change(&was.phrase, "place", Some(&was.target), None)];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    with(target, |store| store.remove(&was.phrase));
    target.bookmarks_changed();
    let verify = verified(target, &was.phrase, None);
    let what = format!("removed the bookmark {}", was.phrase);
    let undo = Undo::Bookmark {
        now: None,
        was: Some(was),
    };
    finish(action, changes, verify, what, Some(undo))
}

fn missing(action: &str, phrase: &str) -> Outcome {
    let phrase = bookmarks::clean_phrase(phrase);
    Outcome::reply(agent_door::failed(
        action,
        &format!("no bookmark \"{phrase}\""),
        LIST_HINT,
    ))
}

/// Puts a bookmark back as it was: `now` is the phrase it has now.
pub(super) fn put_back(target: &mut dyn Target, now: Option<&str>, was: Option<&Bookmark>) {
    let done = with(target, |store| match (now, was) {
        (Some(now), None) => store.remove(now),
        (Some(now), Some(was)) => store.edit(now, &was.phrase, &was.target).is_ok(),
        // The user may have used the phrase again since: theirs stays.
        (None, Some(was)) if store.find(&was.phrase).is_none() => {
            store.set(&was.phrase, &was.target, was.created);
            true
        }
        _ => false,
    });
    if done != Some(true) {
        log::warn!("agent undo of a bookmark: it was changed since");
    }
    target.bookmarks_changed();
}

#[cfg(test)]
#[path = "bookmarks_tests.rs"]
mod tests;
