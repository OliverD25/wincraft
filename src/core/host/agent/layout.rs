//! The door's saved layout: `layout list`, `save`, `forget` and `desktop`.
//! They do what Settings -> Layout does, but only where no window on screen
//! moves: Restore now, and another desktop for an open window, wait for the
//! owner queue of stage A4.

use super::*;
use crate::core::saved_layout::LayoutEdit;
use crate::core::ui_bridge::{LayoutApp, LayoutEntry, LayoutSnapshot};

const LIST_HINT: &str = "wincraft layout list shows every saved window with its id";

/// One saved window and the id agents name it by.
struct Saved<'a> {
    id: String,
    app: &'a LayoutApp,
    window: &'a LayoutEntry,
}

/// FNV-1a: the same words give the same id in every run and version.
fn short_hash(words: &[&str]) -> u32 {
    let bytes = words.iter().flat_map(|word| word.bytes().chain([0]));
    let hash = bytes.fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    hash & 0x00ff_ffff
}

/// The saved windows with their ids. An id comes from the program, the app
/// and the saved title, never from a place in the list, so it still names
/// the same window after another one was forgotten.
fn saved(layout: &LayoutSnapshot) -> Vec<Saved<'_>> {
    let mut all: Vec<Saved> = Vec::new();
    for app in &layout.apps {
        for window in &app.windows {
            let entry = &window.entry;
            let exe = entry.exe.to_lowercase();
            let hash = short_hash(&[&exe, &app.key, &entry.title]);
            let base = format!("{}-{hash:06x}", exe.trim_end_matches(".exe"));
            let mut id = base.clone();
            let mut number = 2;
            while all.iter().any(|known| known.id == id) {
                id = format!("{base}-{number}");
                number += 1;
            }
            all.push(Saved { id, app, window });
        }
    }
    all
}

fn desktop_name(layout: &LayoutSnapshot, id: &str) -> Option<String> {
    let mut desktops = layout.desktops.iter();
    let desktop = desktops.find(|desktop| desktop.id.eq_ignore_ascii_case(id))?;
    Some(desktop.name.clone())
}

fn off(action: &str) -> Outcome {
    Outcome::reply(agent_door::failed(
        action,
        "LayoutKeeper is off, so there is no saved layout",
        "wincraft plugin on layout_keeper turns it on",
    ))
}

pub(super) fn layout_list(target: &mut dyn Target) -> Outcome {
    let action = "layout.list";
    let Some(layout) = target.layout() else {
        return off(action);
    };
    let windows: Vec<Value> = saved(&layout)
        .iter()
        .map(|saved| {
            let window = saved.window;
            json!({
                "id": saved.id,
                "title": window.title,
                "app": saved.app.label,
                "open": window.hwnd.is_some(),
                "desktop": desktop_name(&layout, &window.desktop),
                "desktop_id": window.desktop,
                "desktop_removed": window.desktop_removed,
                "monitor": window.monitor,
                "closed_since": window.closed_since,
                "same_title": window.same_title,
            })
        })
        .collect();
    let desktops: Vec<Value> = layout
        .desktops
        .iter()
        .map(|desktop| json!({"id": desktop.id, "name": desktop.name, "current": desktop.current}))
        .collect();
    let data = json!({
        "last_saved": layout.last_saved,
        "desktops": desktops,
        "windows": windows,
    });
    Outcome::reply(agent_door::ok(action, data))
}

/// The one saved window that `who` names, by its id or its title.
fn find<'a>(action: &str, all: &'a [Saved<'a>], who: &str) -> Result<&'a Saved<'a>, Value> {
    if let Some(found) = all.iter().find(|saved| saved.id == who) {
        return Ok(found);
    }
    let wanted = who.trim().to_lowercase();
    let named: Vec<&Saved> = all
        .iter()
        .filter(|saved| {
            let window = saved.window;
            [&window.title, &window.entry.title]
                .iter()
                .any(|title| title.trim().to_lowercase() == wanted)
        })
        .collect();
    match named.as_slice() {
        [one] => Ok(one),
        [] => Err(agent_door::failed(
            action,
            &format!("no saved window \"{who}\""),
            LIST_HINT,
        )),
        many => {
            let ids: Vec<&str> = many.iter().map(|saved| saved.id.as_str()).collect();
            Err(agent_door::refused(
                action,
                &format!("refused: {} saved windows are called \"{who}\"", many.len()),
                &format!("name one by its id: {}", ids.join(", ")),
            ))
        }
    }
}

/// The edit did not go through; nothing was changed.
fn not_done(action: &str, why: &str) -> Outcome {
    Outcome::reply(agent_door::refused(
        action,
        &format!("refused: {why}"),
        "nothing was changed; try again in a few minutes, or read wincraft layout list again",
    ))
}

pub(super) fn layout_save(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "layout.save";
    let Some(before) = target.layout() else {
        return off(action);
    };
    let edit = LayoutEdit::Save {
        only_ask: request.dry_run,
    };
    let kept = match target.edit_layout(&before.plugin, &edit) {
        Ok(kept) => kept,
        Err(why) => return not_done(action, &why),
    };
    let changes = vec![Change::new(
        "layout",
        "saved-layout",
        "saved",
        json!(before.last_saved),
        json!("now"),
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let after = target.layout();
    let count = after.as_ref().map_or(0, |layout| saved(layout).len());
    let verify = Verify {
        passed: after.is_some_and(|layout| layout.last_saved.is_some()),
        checks: 1,
    };
    let undo = Undo::Layout {
        plugin: before.plugin,
        kept,
    };
    let what = "saved the window layout".to_string();
    let mut outcome = finish(action, changes, verify, what, Some(undo));
    outcome.reply["windows"] = json!(count);
    outcome
}

pub(super) fn layout_forget(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "layout.forget";
    let Some(layout) = target.layout() else {
        return off(action);
    };
    let all = saved(&layout);
    let found = match find(action, &all, &request.target) {
        Ok(found) => found,
        Err(reply) => return Outcome::reply(reply),
    };
    let title = &found.window.title;
    if found.window.hwnd.is_some() {
        return Outcome::reply(agent_door::refused(
            action,
            &format!("refused: \"{title}\" is open, and an open window is saved again at once"),
            "only a closed window can be forgotten; wincraft layout list shows which are open",
        ));
    }
    let changes = vec![Change::new(
        "saved window",
        &found.id,
        "title",
        json!(title),
        Value::Null,
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let edit = LayoutEdit::Forget(found.window.entry.clone());
    let kept = match target.edit_layout(&layout.plugin, &edit) {
        Ok(kept) => kept,
        Err(why) => return not_done(action, &why),
    };
    let same = |layout: &LayoutSnapshot| {
        let entry = &found.window.entry;
        let apps = layout.apps.iter().filter(|app| app.key == found.app.key);
        apps.flat_map(|app| &app.windows)
            .filter(|window| window.entry.exe == entry.exe && window.entry.title == entry.title)
            .count()
    };
    let after = target.layout();
    let verify = Verify {
        passed: after.is_some_and(|after| same(&after) + 1 == same(&layout)),
        checks: 1,
    };
    let what = format!("made LayoutKeeper forget the saved window {title}");
    let undo = Undo::Layout {
        plugin: layout.plugin.clone(),
        kept,
    };
    finish(action, changes, verify, what, Some(undo))
}

pub(super) fn layout_desktop(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "layout.desktop";
    let Some(layout) = target.layout() else {
        return off(action);
    };
    let all = saved(&layout);
    let found = match find(action, &all, &request.target) {
        Ok(found) => found,
        Err(reply) => return Outcome::reply(reply),
    };
    let title = &found.window.title;
    let wanted = request.value.as_ref().and_then(Value::as_str).unwrap_or("");
    let desktops: Vec<_> = layout
        .desktops
        .iter()
        .filter(|desktop| {
            desktop.id.eq_ignore_ascii_case(wanted)
                || desktop.name.to_lowercase() == wanted.trim().to_lowercase()
        })
        .collect();
    let desktop = match desktops.as_slice() {
        [one] => *one,
        [] => {
            let names: Vec<&str> = layout.desktops.iter().map(|d| d.name.as_str()).collect();
            return Outcome::reply(agent_door::failed(
                action,
                &format!("no desktop \"{wanted}\""),
                &format!("the desktops now: {}", names.join(", ")),
            ));
        }
        many => {
            let ids: Vec<&str> = many.iter().map(|desktop| desktop.id.as_str()).collect();
            return Outcome::reply(agent_door::refused(
                action,
                &format!("refused: {} desktops are called \"{wanted}\"", many.len()),
                &format!("name one by its id: {}", ids.join(", ")),
            ));
        }
    };
    if found.window.hwnd.is_some() {
        return Outcome::reply(agent_door::refused(
            action,
            HIGH_RISK,
            &format!("\"{title}\" is open, so it would move on screen now; ask the user to pick the desktop in Settings -> Layout"),
        ));
    }
    if desktop.id.eq_ignore_ascii_case(&found.window.desktop) {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let from = desktop_name(&layout, &found.window.desktop);
    let changes = vec![Change::new(
        "saved window",
        &found.id,
        "desktop",
        json!(from),
        json!(desktop.name),
    )];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    let edit = LayoutEdit::SetDesktop {
        entry: found.window.entry.clone(),
        desktop: desktop.id.clone(),
    };
    let kept = match target.edit_layout(&layout.plugin, &edit) {
        Ok(kept) => kept,
        Err(why) => return not_done(action, &why),
    };
    let passed = target.layout().is_some_and(|after| {
        saved(&after)
            .iter()
            .any(|now| now.id == found.id && now.window.desktop.eq_ignore_ascii_case(&desktop.id))
    });
    let verify = Verify { passed, checks: 1 };
    let what = format!("saved the desktop {} for {title}", desktop.name);
    let undo = Undo::Layout {
        plugin: layout.plugin.clone(),
        kept,
    };
    finish(action, changes, verify, what, Some(undo)).of(format!("Desktop of {title}"))
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
