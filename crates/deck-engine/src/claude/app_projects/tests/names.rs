//! Where a thread's name comes from.

use super::made_up::*;
use super::writers::{log, text, J};

const ID: &str = "cmsg_01Thread1";

fn name_of(row: J, chat: Vec<J>) -> String {
    let app = App::new();
    let session = coordinator("Garden shop website", "idle", "", "");
    let value = value(1.0, vec![session], vec![row], chat);
    app.put("000001.log", &log(&[database(), entry(2, GARDEN, &value)]));
    found(app.reader().read())[0].threads[0].name.clone()
}

fn row(body: &str) -> J {
    thread(ID, "working", "2026-01-02T10:00:00Z", body)
}

fn message(at: &str, kind: &str, field: &str, title: &str) -> J {
    let body = format!(r#"{{"kind":"{kind}","{field}":"{ID}","title":"{title}","text":"hi"}}"#);
    said(at, &body)
}

#[test]
fn the_bound_sessions_title_is_first() {
    let mut bound = row("Body");
    if let J::Object(properties) = &mut bound {
        properties[5].1 = J::Array(vec![
            J::Object(vec![("title", text(""))]),
            J::Object(vec![("title", text("Fix the checkout"))]),
        ]);
    }
    let chat = vec![message(
        "2026-01-01T00:00:00Z",
        "thread_started",
        "thread_root_id",
        "Other",
    )];
    assert_eq!(name_of(bound, chat), "Fix the checkout");
}

#[test]
fn then_the_title_of_a_message_about_the_thread() {
    let link = said("2026-01-05T00:00:00Z", &format!("See [the link](#{ID})"));
    let started = message(
        "2026-01-01T00:00:00Z",
        "thread_started",
        "thread_root_id",
        "Seed list",
    );
    assert_eq!(
        name_of(row("Body"), vec![started, link.clone()]),
        "Seed list"
    );
    let folder = message(
        "2026-01-01T00:00:00Z",
        "device_folder_thread",
        "thread_id",
        "Photos",
    );
    assert_eq!(name_of(row("Body"), vec![folder, link]), "Photos");
}

#[test]
fn then_the_words_of_the_newest_link() {
    let chat = vec![
        said(
            "2026-01-03T00:00:00Z",
            &format!("Now [the [spring] sale](#{ID})."),
        ),
        said(
            "2026-01-02T00:00:00Z",
            &format!("See [the old words](#{ID})"),
        ),
        said(
            "2026-01-01T00:00:00Z",
            &format!(r#"{{"kind":"onboarding","text":"[oldest](#{ID})"}}"#),
        ),
    ];
    assert_eq!(name_of(row("Body"), chat), "the [spring] sale");
    let json = said(
        "2026-01-04T00:00:00Z",
        &format!(r#"{{"kind":"message_routed","text":"Sent to [\"prices\"](#{ID})"}}"#),
    );
    assert_eq!(name_of(row("Body"), vec![json]), "\"prices\"");
}

#[test]
fn then_the_first_line_of_its_message() {
    assert_eq!(
        name_of(
            row("[Local: C:/made/up [1]]\n\n  Sort the orders \nand more"),
            Vec::new()
        ),
        "Sort the orders"
    );
    let long = "Write the autumn newsletter about rye bread, sourdough starters and the new \
                oven that arrives in October";
    let name = name_of(row(long), Vec::new());
    assert_eq!(
        name,
        "Write the autumn newsletter about rye bread, sourdough starters and the new…"
    );
    assert!(name.chars().count() <= 80);
    let one_word = "я".repeat(100);
    assert_eq!(
        name_of(row(&one_word), Vec::new()),
        format!("{}…", "я".repeat(79))
    );
}

#[test]
fn and_at_last_it_is_a_thread() {
    assert_eq!(name_of(row(""), Vec::new()), "Thread");
    assert_eq!(name_of(row("[Local: C:/made/up]"), Vec::new()), "Thread");
}
