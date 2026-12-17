//! The invented projects of the Tasks tab: a folder per project under the
//! test instance's own data folder, each with a `docs/my-tasks.md`, so the
//! tab reads them with its normal code. Only the scene writes them.

use std::path::PathBuf;

use super::super::store;

const FILE: &str = "docs\\my-tasks.md";

/// A task: its title, its state line and its text.
type Task = (&'static str, &'static str, &'static str);

const PROJECTS: [(&str, &[Task]); 3] = [
    (
        "acme-shop",
        &[
            (
                "Paste the Stripe test key",
                "Ready",
                "Open the Stripe dashboard, copy the test key and set it for the shop.",
            ),
            (
                "Try the checkout with a test card",
                "Wait: the Stripe test key",
                "Pay for one order with the test card and look at the receipt mail.",
            ),
            (
                "Choose the shipping partner",
                "Ready",
                "Two partners fit. Pick the one that delivers on Saturdays.",
            ),
        ],
    ),
    (
        "weather-api",
        &[
            (
                "Approve the new rate limit",
                "Ready",
                "Sixty requests a minute for each key. Say yes or give another number.",
            ),
            (
                "Test the forecast on the phone",
                "Ready",
                "Open the demo page on a phone and check that the map loads in two seconds.",
            ),
        ],
    ),
    (
        "invoice-bot",
        &[(
            "Send ten real invoices to the sample folder",
            "Ready",
            "The reader needs ten more samples to learn the layout of the new supplier.",
        )],
    ),
];

fn root() -> PathBuf {
    store::path().with_file_name("demo-projects")
}

/// Writes the files when they are missing; returns the root to read.
pub fn roots() -> Vec<String> {
    let root = root();
    for (name, tasks) in PROJECTS {
        let file = root.join(name).join(FILE);
        if file.is_file() {
            continue;
        }
        let Some(folder) = file.parent() else {
            continue;
        };
        if std::fs::create_dir_all(folder).is_ok() {
            let _ = std::fs::write(&file, text(tasks));
        }
    }
    vec![root.to_string_lossy().into_owned()]
}

fn text(tasks: &[Task]) -> String {
    let mut out = format!("# Tasks on me\n\nNext number: {}\n\n", tasks.len() + 1);
    for (at, (title, state, body)) in tasks.iter().enumerate() {
        out.push_str(&format!(
            "### {}. {title}\n\n**State:** {state}\n**Kind:** decision \u{b7} **Added:** 2026-12-15\n\n{body}\n\n",
            at + 1
        ));
    }
    out.push_str("## Done\n");
    out
}
