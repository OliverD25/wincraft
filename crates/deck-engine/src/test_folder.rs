//! A folder of a test's own that goes when the test ends, also when it
//! panics. The app's tests use this same file.

use std::cell::RefCell;
use std::path::PathBuf;

/// Every test runs in a thread of its own, so what the thread keeps is
/// dropped with it. That way a helper can go on returning a plain path.
#[derive(Default)]
struct Folders(Vec<PathBuf>);

impl Drop for Folders {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

thread_local! {
    static MADE: RefCell<Folders> = RefCell::default();
}

/// An empty folder under the temp folder. `name` tells the tests apart that
/// run at the same time.
pub fn make(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the test");
    MADE.with_borrow_mut(|made| made.0.push(folder.clone()));
    folder
}

#[test]
fn the_folder_goes_with_the_test_also_after_a_panic() {
    for panics in [false, true] {
        let (say, hear) = std::sync::mpsc::channel();
        let test = std::thread::spawn(move || {
            let folder = make("deck-own-folder");
            std::fs::write(folder.join("left.txt"), "left").expect("a file");
            say.send(folder).expect("sent");
            if panics {
                std::panic::resume_unwind(Box::new("a failed test"));
            }
        });
        assert_eq!(test.join().is_err(), panics);
        assert!(!hear.recv().expect("its path").exists(), "{panics}");
    }
}
