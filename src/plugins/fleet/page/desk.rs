//! The address of a project's Notion desk for "Open the desk" on the Stats
//! page. It is `board` in the project's `.claude\notion-desk.json`, read on
//! a thread of its own and only again when the file changed. WinCraft never
//! asks Notion anything: a click hands the address to the browser. A file
//! of a project may hold anything, so only an https address of Notion is
//! taken.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use serde_json::Value;

use super::super::model::Chat;
use super::super::tasks::read::repo_root;

const FILE: [&str; 2] = [".claude", "notion-desk.json"];
/// A bigger file is not a desk's.
const MOST_BYTES: u64 = 64 * 1024;
const LONGEST: usize = 2000;
/// How far above a chat's folder its project starts at most.
const UP: usize = 8;
const LOOK_EVERY: Duration = Duration::from_secs(10);

/// The address, when it is one of Notion's: https, no user, no port, and
/// only plain characters.
pub fn checked(address: &str) -> Option<&str> {
    let plain = |c: char| c.is_ascii_graphic() && !r#"\"'<>`{}|^"#.contains(c);
    if address.len() > LONGEST || !address.chars().all(plain) {
        return None;
    }
    let rest = address.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    let label = |label: &str| {
        let fine = |c: char| c.is_ascii_alphanumeric() || c == '-';
        !label.is_empty() && label.chars().all(fine)
    };
    if !host.split('.').all(label) {
        return None;
    }
    let ends = |own: &str| {
        host.strip_suffix(own)
            .is_some_and(|sub| sub.is_empty() || sub.ends_with('.'))
    };
    (ends("notion.so") || ends("notion.com")).then_some(address)
}

/// Where the desk's file of a chat in `folder` may be: in the worktree or
/// the repository the folder is in, then in the main checkout.
fn places(folder: &Path) -> Vec<PathBuf> {
    let own = folder.ancestors().take(UP);
    let own = own.into_iter().find(|at| at.join(".git").exists());
    let mut places = vec![own.unwrap_or(folder).to_path_buf()];
    places.extend(repo_root(folder).filter(|main| *main != places[0]));
    places
}

/// What tells that the file is another one now.
type Stamp = (PathBuf, Option<SystemTime>, u64);

/// What was read of the folders asked for last.
#[derive(Clone, Default)]
struct Found {
    folders: Vec<String>,
    stamp: Option<Stamp>,
    address: Option<String>,
}

fn read(file: &Path) -> Option<String> {
    let mut text = String::new();
    let limit = MOST_BYTES + 1;
    let mut file = File::open(file).ok()?.take(limit);
    file.read_to_string(&mut text).ok()?;
    if text.len() as u64 > MOST_BYTES {
        return None;
    }
    let desk: Value = serde_json::from_str(&text).ok()?;
    checked(desk.get("board")?.as_str()?).map(str::to_string)
}

/// Looks at the first desk file of `folders`, and reads it when it is not
/// the one of `before`.
fn look(folders: Vec<String>, before: Found) -> Found {
    let places = folders.iter().flat_map(|folder| places(Path::new(folder)));
    let stamp = places.into_iter().find_map(|place| {
        let file = place.join(FILE[0]).join(FILE[1]);
        let about = fs::metadata(&file).ok().filter(|about| about.is_file())?;
        Some((file, about.modified().ok(), about.len()))
    });
    let address = if stamp == before.stamp {
        before.address
    } else {
        stamp.as_ref().and_then(|(file, ..)| read(file))
    };
    Found {
        folders,
        stamp,
        address,
    }
}

/// The folders of a chat: the one it runs in, which may be a worktree, and
/// its project's.
fn folders(chat: &Chat) -> Vec<String> {
    let runs_in = chat.fork.as_ref().map(|fork| fork.folder.clone());
    let mut folders: Vec<String> = runs_in.into_iter().chain(chat.folder.clone()).collect();
    folders.dedup();
    folders
}

#[derive(Default)]
struct Shared {
    found: Found,
    busy: bool,
}

/// The desk of the picked chat.
#[derive(Default)]
pub struct Desk {
    shared: Arc<Mutex<Shared>>,
    folders: Vec<String>,
    asked: Option<Instant>,
    address: Option<String>,
    /// What a drawing test says the file holds.
    #[cfg(test)]
    pub given: Option<String>,
}

impl Desk {
    /// The address of the chat's desk as far as it was read. Has the file
    /// looked at when a look is due; `wake` repaints the window after it.
    pub fn of(&mut self, chat: &Chat, wake: impl FnOnce() + Send + 'static) -> Option<String> {
        #[cfg(test)]
        if self.given.is_some() {
            return self.given.clone();
        }
        let folders = folders(chat);
        if self.folders != folders {
            self.folders = folders;
            self.asked = None;
            self.address = None;
        }
        let Ok(mut shared) = self.shared.try_lock() else {
            return self.address.clone();
        };
        if shared.found.folders == self.folders {
            self.address.clone_from(&shared.found.address);
        }
        let due = self.asked.is_none_or(|at| at.elapsed() >= LOOK_EVERY);
        if self.folders.is_empty() || !due || shared.busy {
            return self.address.clone();
        }
        self.asked = Some(Instant::now());
        let before = shared.found.clone();
        let folders = self.folders.clone();
        let shown = self.address.clone();
        let result = Arc::clone(&self.shared);
        let started = std::thread::Builder::new()
            .name("fleet-desk".into())
            .spawn(move || {
                let found = look(folders, before);
                let news = found.address != shown;
                if let Ok(mut shared) = result.lock() {
                    *shared = Shared { found, busy: false };
                }
                if news {
                    wake();
                }
            });
        shared.busy = started.is_ok();
        self.address.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_engine::chats::Fork;

    const BOARD: &str = "https://app.notion.com/p/0a1b2c3d";

    #[test]
    fn only_an_https_address_of_notion_is_taken() {
        for fine in [
            BOARD,
            "https://notion.so/shop",
            "https://notion.com",
            "https://www.notion.so/shop/Desk-1?v=2#row",
            "https://shop.notion.so?v=1",
        ] {
            assert_eq!(checked(fine), Some(fine));
        }
        for evil in [
            "",
            "notion.so",
            "http://notion.so/shop",
            "HTTPS:notion.so",
            "file:///C:/Windows/System32/calc.exe",
            "https://notion.so.evil.com",
            "https://evilnotion.so",
            "https://evil-notion.com/notion.so",
            "https://x@notion.so",
            "https://notion.so@evil.com",
            "https://notion.so:443/shop",
            "https://evil.com/?https://notion.so",
            "https://evil.com#.notion.so",
            "https://evil.com\\.notion.so",
            "https://notion.so\\@evil.com",
            "https://.notion.so",
            "https://evil..notion.so",
            "https://notion.so.",
            "https:///notion.so",
            "https://notion.so/a b",
            "https://notion.so/\r\nHost: evil.com",
            "https://notion.so/\0",
            "https://notion.so/\u{202e}moc",
            "https://n\u{43e}tion.so",
            "https://notion.so/\" --new-window",
            " https://notion.so",
        ] {
            assert_eq!(checked(evil), None, "{evil:?}");
        }
        let long = format!("https://notion.so/{}", "a".repeat(LONGEST));
        assert_eq!(checked(&long), None);
    }

    /// A folder of a test, gone at its end.
    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let name = format!("wincraft-desk-{}-{name}", std::process::id());
            let folder = std::env::temp_dir().join(name);
            fs::create_dir_all(&folder).expect("a folder");
            Temp(folder)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write(folder: &Path, text: &str) {
        fs::create_dir_all(folder.join(FILE[0])).expect("a folder");
        fs::write(folder.join(FILE[0]).join(FILE[1]), text).expect("a file");
    }

    fn board(address: &str) -> String {
        format!(r#"{{ "version": 3, "board": "{address}" }}"#)
    }

    fn of(folder: &Path) -> Option<String> {
        look(vec![folder.display().to_string()], Found::default()).address
    }

    #[test]
    fn a_worktree_uses_its_own_file_and_else_the_main_checkouts() {
        let temp = Temp::new("worktree");
        let main = temp.path().join("shop");
        let tree = main.join(".claude").join("worktrees").join("photos");
        fs::create_dir_all(main.join(".git").join("worktrees").join("photos")).expect("git");
        fs::create_dir_all(tree.join("src")).expect("a worktree");
        let link = main.join(".git").join("worktrees").join("photos");
        fs::write(tree.join(".git"), format!("gitdir: {}", link.display())).expect("a link");
        assert_eq!(of(&main), None);
        write(&main, &board(BOARD));
        assert_eq!(of(&main).as_deref(), Some(BOARD));
        assert_eq!(of(&tree).as_deref(), Some(BOARD));
        let own = "https://notion.so/photos";
        write(&tree, &board(own));
        assert_eq!(of(&tree).as_deref(), Some(own));
        assert_eq!(of(&tree.join("src")).as_deref(), Some(own));
        assert_eq!(of(&main).as_deref(), Some(BOARD));
    }

    #[test]
    fn a_big_or_broken_file_gives_no_address() {
        let temp = Temp::new("broken");
        let spaces = " ".repeat(MOST_BYTES as usize);
        for text in [
            String::new(),
            "{".into(),
            "[]".into(),
            r#"{ "board": 5 }"#.into(),
            r#"{ "view": "https://notion.so/shop" }"#.into(),
            board("https://notion.so.evil.com"),
            board(BOARD) + &spaces,
        ] {
            write(temp.path(), &text);
            assert_eq!(of(temp.path()), None);
        }
        write(temp.path(), &board(BOARD));
        assert!(of(temp.path()).is_some());
    }

    #[test]
    fn a_file_that_did_not_change_is_not_read_again() {
        let temp = Temp::new("same");
        write(temp.path(), &board(BOARD));
        let folders = vec![temp.path().display().to_string()];
        let mut found = look(folders.clone(), Found::default());
        found.address = Some("as before".into());
        let again = look(folders.clone(), found.clone());
        assert_eq!(again.address.as_deref(), Some("as before"));
        write(temp.path(), &board("https://notion.so/another"));
        let changed = look(folders, again);
        assert_eq!(
            changed.address.as_deref(),
            Some("https://notion.so/another")
        );
    }

    #[test]
    fn the_file_is_read_on_a_thread_and_wakes_the_window() {
        let temp = Temp::new("thread");
        write(temp.path(), &board(BOARD));
        let chat = Chat {
            folder: Some(r"E:\nowhere".into()),
            fork: Some(Fork {
                session: "0".into(),
                folder: temp.path().display().to_string(),
            }),
            ..super::super::tests::chat("")
        };
        let mut desk = Desk::default();
        let (send, woken) = std::sync::mpsc::channel();
        let wake = move || {
            let _ = send.send(());
        };
        assert_eq!(desk.of(&chat, wake), None, "not read while it draws");
        let waited = woken.recv_timeout(Duration::from_secs(5));
        waited.expect("the thread wakes the window");
        assert_eq!(desk.of(&chat, || ()).as_deref(), Some(BOARD));
        let other = super::super::tests::chat(r"E:\nowhere");
        assert_eq!(desk.of(&other, || ()), None, "another chat's folder");
    }
}
