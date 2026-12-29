use std::cell::RefCell;

use super::*;
use crate::core::app::tests::as_app;
use crate::FLEET;

thread_local! {
    /// The old copy a unit test pretends to be.
    pub(crate) static PRETENDED: RefCell<Option<Mine>> = const { RefCell::new(None) };
}

/// An old Fleet or WinCraft while `run` runs.
pub(crate) fn as_old<R>(installed_is_newer: bool, run: impl FnOnce() -> R) -> R {
    PRETENDED.set(Some(Mine {
        version: "0.24.2".to_string(),
        newest: "0.25.0".to_string(),
        installed_is_newer,
    }));
    let result = run();
    PRETENDED.set(None);
    result
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("wincraft-old-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("plugins")).unwrap();
        Self(dir)
    }

    fn start(&self, version: &str, start: Start) -> Option<String> {
        start_in(&self.0, version, None, start).map(|mine| mine.newest)
    }

    fn text(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(file)).ok()
    }

    fn put(&self, file: &str, text: &str) {
        std::fs::write(self.0.join(file), text).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn only_a_copy_older_than_the_newest_that_ran_is_old() {
    let folder = Folder::new("rules");
    assert_eq!(folder.start("0.24.2", Start::Plain), None, "the first ever");
    assert_eq!(folder.start("0.25.0", Start::Plain), None);
    for _ in 0..2 {
        let newest = folder.start("0.24.2", Start::Plain);
        assert_eq!(newest.as_deref(), Some("0.25.0"), "at every start");
    }
    assert_eq!(folder.start("0.25.0", Start::Plain), None, "the same again");
    folder.put("newest_version.json", "broken");
    assert_eq!(folder.start("0.24.2", Start::Plain), None);
}

#[test]
fn a_version_an_update_put_back_is_not_old() {
    let folder = Folder::new("put-back");
    folder.start("0.24.2", Start::Plain);
    assert_eq!(folder.start("0.25.0", Start::OnTrial), None);
    assert_eq!(
        read(&folder.0).newest,
        "0.24.2",
        "it only counts once healthy"
    );
    assert_eq!(folder.start("0.24.2", Start::PutBack), None);

    // It was healthy, and the user's next start of it fails an update.
    folder.start("0.25.0", Start::Plain);
    assert_eq!(folder.start("0.24.2", Start::PutBack), None);
    assert_eq!(folder.start("0.24.2", Start::Plain), None, "and it stays");
    assert_eq!(
        folder.start("0.24.0", Start::Plain).as_deref(),
        Some("0.25.0"),
        "another old one is old"
    );
}

#[test]
fn a_healthy_version_counts_and_forgets_the_older_choice() {
    let mut record = Record {
        newest: "0.24.2".to_string(),
        chosen: "0.24.0".to_string(),
        uninstalled: true,
        copied: true,
    };
    record.ran("0.24.1");
    assert_eq!(record.newest, "0.24.2");
    record.ran("0.25.0");
    assert_eq!(
        record,
        Record {
            newest: "0.25.0".to_string(),
            ..Record::default()
        }
    );
}

#[test]
fn an_older_version_the_user_installed_is_not_old() {
    let mut record = Record {
        newest: "0.25.0".to_string(),
        uninstalled: true,
        ..Record::default()
    };
    record.installed("0.24.2");
    assert!(!record.uninstalled);
    assert_eq!(record.start("0.24.2", Start::Plain), None);
    assert!(record.start("0.5.0", Start::Plain).is_some());
}

#[test]
fn the_files_of_the_newer_version_are_copied_once_before_an_older_one_writes() {
    let folder = Folder::new("files");
    folder.put("config.json", "new config");
    folder.put("plugins/fleet.list.json", "new list");
    folder.put("plugins/fleet.log", "not settings");
    folder.start("0.25.0", Start::Plain);
    assert!(!folder.0.join(KEPT).exists(), "nothing older ran");

    folder.start("0.24.2", Start::Plain);
    folder.put("plugins/fleet.list.json", "old list");
    folder.start("0.24.2", Start::Plain);
    let kept = |file: &str| folder.text(&format!("{KEPT}/{file}"));
    assert_eq!(kept("config.json").as_deref(), Some("new config"));
    assert_eq!(kept("plugins/fleet.list.json").as_deref(), Some("new list"));
    assert_eq!(kept("plugins/fleet.log"), None);

    // The newer one works again: the next older start copies again.
    folder.start("0.25.0", Start::Plain);
    folder.put("plugins/fleet.list.json", "newer list");
    folder.start("0.24.2", Start::Plain);
    assert_eq!(
        kept("plugins/fleet.list.json").as_deref(),
        Some("newer list")
    );
}

#[test]
fn the_words_name_the_app_and_both_versions() {
    as_app(&FLEET, || {
        as_old(false, || {
            let mine = mine().unwrap();
            assert_eq!(
                mine.line(),
                "This is an old Fleet: 0.24.2. You used 0.25.0 before."
            );
            assert_eq!(mine.short(), "Old Fleet 0.24.2");
            assert_eq!(mine.button(), "Install the newest");
        });
    });
    as_old(true, || {
        let mine = mine().unwrap();
        assert!(mine.line().starts_with("This is an old WinCraft: 0.24.2."));
        assert_eq!(mine.button(), "Open the installed one");
    });
    let folder = Folder::new("installed");
    folder.start("0.25.0", Start::Plain);
    let newer = |installed| {
        start_in(&folder.0, "0.24.2", installed, Start::Plain)
            .unwrap()
            .installed_is_newer
    };
    assert!(newer(Some("0.24.3")));
    assert!(!newer(Some("0.24.2")) && !newer(Some("0.5.0")) && !newer(None));
}
