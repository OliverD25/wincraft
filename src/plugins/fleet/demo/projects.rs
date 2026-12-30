//! The invented projects of the Tasks tab: a folder per project under the
//! test instance's own data folder, each with a `docs/my-tasks.md`, so the
//! tab reads them with its normal code. Only the scene writes them.

use std::path::PathBuf;

use super::super::store;
use super::super::tasks::read::{self, Homes};

const FILE: &str = "docs\\my-tasks.md";

/// A task: its title, its state line and its text.
type Task = (&'static str, &'static str, &'static str);

/// A task with steps in two parts, some of them done.
const PHONE: &str = "**You do:** open the app and look at three screens

**Part A. The first screen**

- [x] 1-3. The app is installed and opens. (2026-12-21; seen in the log)
- [ ] 4. Pull the list down.

**Part B. Another town**

- [ ] 5. Search for this town and tap the first result.
  ```
  Kyiv, Ukraine
  ```
  You see: the forecast of Kyiv, with seven days.
- [ ] 6. Turn the phone to the side.
  You see: the week as a chart.
- [ ] 7. Tap **Share**.
  You see: the share sheet of the phone, with a picture of the chart.
- [ ] 8. Tap **Cancel**.
- [ ] 9. Close the app.

**Done when:** steps 4 to 9 work.

<details><summary>Why and history</summary>

The old forecast had five days, and users asked for the weekend.

</details>";

const PROJECTS: [(&str, &[Task]); 3] = [
    (
        "acme-shop",
        &[
            (
                "Paste the Stripe test key (about 2 minutes)",
                "Ready",
                "Open the Stripe dashboard, copy the test key and set it for the shop.",
            ),
            (
                "Try the checkout with a test card (about 5 minutes)",
                "Wait: the Stripe test key",
                "Pay for one order with the test card and look at the receipt mail.",
            ),
            (
                "Choose the shipping partner (about 10 minutes)",
                "Ready",
                "Two partners fit. Pick the one that delivers on Saturdays.",
            ),
        ],
    ),
    (
        "weather-api",
        &[
            (
                "Approve the new rate limit (about 2 minutes)",
                "Ready",
                "How many requests a minute may one key make?\n\n**Options**\n\n\
                 - **Sixty a minute** (recommended): no customer needs more today.\n\
                 - **Two hundred a minute**: safe for the server, and nobody asks again soon.\n\
                 - **No limit**: one broken script can stop the service for everyone.",
            ),
            (
                "Test the forecast on the phone (about 5 minutes)",
                "Ready to test, on version 1.4",
                PHONE,
            ),
        ],
    ),
    (
        "invoice-bot",
        &[(
            "Send ten real invoices to the sample folder (about 10 minutes)",
            "Ready",
            "The reader needs ten more samples to learn the layout of the new supplier.",
        )],
    ),
];

/// What `weather-api` has besides, for the scenes of the window's two
/// parts: tasks of every kind, and two that wait.
const MORE: [Task; 6] = [
    (
        "Look at the new map colours (about 3 minutes)",
        "Ready",
        "Say which of the two maps reads better.",
    ),
    (
        "Try the alerts with the sound off (about 10 minutes)",
        "Ready",
        "Turn the sound off and wait for one alert.",
    ),
    (
        "Renew the certificate of the test server",
        "Wait: until 15 Jan",
        "The old one runs until the end of the month.",
    ),
    (
        "Read the two pages about the storage (about 15 minutes)",
        "Ready",
        "They end with one question.",
    ),
    (
        "Test the forecast in the car (about 20 minutes)",
        "Wait: the next release",
        "Open the page in the car's browser.",
    ),
    (
        "Answer the mail of the map provider (about 5 minutes)",
        "Ready",
        "They ask how many maps we load a day.",
    ),
];

fn root() -> PathBuf {
    store::path().with_file_name("demo-projects")
}

/// The projects read as the tab reads them, with no file.
#[cfg(test)]
pub fn parsed(more: bool) -> Vec<super::super::tasks::read::Project> {
    use super::super::tasks::{parse, read::Project};
    let now = std::time::SystemTime::now();
    let today = crate::core::clock::local_iso(now);
    let checked = format!("{}, 21:23", &today[..10]);
    let project = |(name, tasks): (&str, Vec<Task>)| {
        let path = PathBuf::from(format!("C:\\code\\{name}"));
        Project {
            checked: Some(checked.clone()),
            name: name.to_string(),
            file: path.join(FILE),
            path,
            modified: now - std::time::Duration::from_secs(12 * 60 + 5),
            tasks: std::sync::Arc::new(parse::tasks(&text(&tasks))),
            chat: None,
            chat_at: 0,
            files: std::sync::Arc::default(),
            gone: std::sync::Arc::default(),
        }
    };
    lists(more).into_iter().map(project).collect()
}

fn lists(more: bool) -> Vec<(&'static str, Vec<Task>)> {
    let list = |(name, tasks): (&'static str, &[Task])| {
        let mut tasks = tasks.to_vec();
        if more && name == "weather-api" {
            tasks.extend(MORE);
        }
        (name, tasks)
    };
    PROJECTS.into_iter().map(list).collect()
}

/// The folders the invented chats run in, and where their projects are.
pub fn homes() -> Homes {
    let home = |(name, _): (&str, &[Task])| {
        let chats = PathBuf::from(format!("C:\\code\\{name}"));
        (read::key(&chats), root().join(name))
    };
    Homes::new(PROJECTS.into_iter().map(home).collect())
}

/// Writes the files when they are missing; returns the root to read.
/// `more`: for a scene of the window's two parts.
pub fn roots(more: bool) -> Vec<String> {
    let root = root();
    for (name, tasks) in lists(more) {
        let file = root.join(name).join(FILE);
        if file.is_file() {
            continue;
        }
        let Some(folder) = file.parent() else {
            continue;
        };
        if std::fs::create_dir_all(folder).is_ok() {
            let _ = std::fs::write(&file, text(&tasks));
        }
    }
    if more {
        super::roadmap::write(&root.join(super::roadmap::PROJECT));
    }
    vec![root.to_string_lossy().into_owned()]
}

fn text(tasks: &[Task]) -> String {
    let mut out = format!("# Tasks on me\n\nNext number: {}\n\n", tasks.len() + 1);
    for (at, (title, state, body)) in tasks.iter().enumerate() {
        let test = ["Test", "Try", "Look"]
            .iter()
            .any(|word| title.starts_with(word));
        let kind = if test { "test" } else { "decision" };
        out.push_str(&format!(
            "### {}. {title}\n\n**State:** {state}\n**Kind:** {kind} \u{b7} **Added:** 2026-12-15\n\n{body}\n\n",
            at + 1
        ));
    }
    out.push_str("## Done\n");
    out
}
