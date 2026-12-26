//! The apps the user opened files with here, by file type, the last one
//! first. They are in a small file of Fleet's own: what Windows opens a file
//! with never changes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{App, MOST};
use crate::core::{config, renamed};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    apps: BTreeMap<String, Vec<App>>,
}

pub fn path() -> PathBuf {
    renamed::file("open_with")
}

fn load(path: &Path) -> Saved {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                log::warn!("Fleet: could not read the apps that open files: {err}");
            }
            return Saved::default();
        }
    };
    serde_json::from_str(&text).unwrap_or_else(|err| {
        log::warn!("Fleet: the file of the apps that open files is broken: {err}");
        Saved::default()
    })
}

/// The apps the user chose for files that end with `ending`.
pub fn chosen(path: &Path, ending: &str) -> Vec<App> {
    load(path).apps.remove(ending).unwrap_or_default()
}

/// Puts the app first for files that end with `ending`.
pub fn remember(path: &Path, ending: &str, app: &App) {
    let mut saved = load(path);
    let apps = saved.apps.entry(ending.to_string()).or_default();
    if apps.first() == Some(app) {
        return;
    }
    apps.retain(|one| !one.is(app));
    apps.insert(0, app.clone());
    apps.truncate(MOST);
    let Ok(text) = serde_json::to_string(&saved) else {
        return;
    };
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("Fleet: could not save the app that opened a file: {err}");
    }
}
