//! Which emoji a row shows, and how long an emoji is kept.

use super::*;
use crate::list::icons::{shown_for, Slot};

const CRAB: &str = "\u{1f980}";
const TOOLS: &str = "\u{1f6e0}\u{fe0f}";
const ART: &str = "\u{1f3a8}";

/// p and its fork f and q in Alpha, r in Beta.
fn family() -> Vec<Chat> {
    let mut f = fork("f", "p", 2);
    f.folder = Some(r"E:\a\Alpha".into());
    vec![
        chat("p", Some(r"E:\a\Alpha"), 1),
        f,
        chat("q", Some(r"E:\a\Alpha"), 3),
        chat("r", Some(r"E:\b\Beta"), 4),
    ]
}

/// The family's lines with p's crab and Alpha's tools.
fn with_icons(chats: &[Chat]) -> (Vec<Line>, Saved) {
    let mut saved = all_subs(chats, grouped(chats));
    saved.icons.insert("p".into(), CRAB.into());
    for group in saved.groups.iter_mut().filter(|g| g.name == "Alpha") {
        group.icon = Some(TOOLS.into());
    }
    let view = View {
        saved: saved.clone(),
        ..View::default()
    };
    (lines(chats, &Archived::new(), &view, NOW), saved)
}

#[test]
fn a_chat_shows_its_own_emoji_else_its_parents_else_its_groups_faded() {
    let chats = family();
    let (got, saved) = with_icons(&chats);
    assert_eq!(chat_line(&got, "p").icon, Slot::Own(CRAB.into()));
    assert_eq!(
        chat_line(&got, "f").icon,
        Slot::Inherited(CRAB.into()),
        "a fork shows its chat's emoji, as on the design page, not the group's"
    );
    assert_eq!(chat_line(&got, "q").icon, Slot::Inherited(TOOLS.into()));
    assert_eq!(
        chat_line(&got, "r").icon,
        Slot::Empty,
        "no emoji anywhere above it: an empty place keeps the names in line"
    );
    assert!(chat_line(&got, "q").icon.faded());
    assert!(!chat_line(&got, "p").icon.faded());
    let alpha = got.iter().find_map(|line| match line {
        Line::Group(group) if group.name == "Alpha" => Some(group),
        _ => None,
    });
    assert_eq!(alpha.unwrap().icon.as_deref(), Some(TOOLS));
    assert_eq!(
        shown_for("f", &chats, &saved),
        Some((CRAB.to_string(), true))
    );

    let mut own = saved.clone();
    own.icons.insert("f".into(), ART.into());
    let view = View {
        saved: own,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        chat_line(&got, "f").icon,
        Slot::Own(ART.into()),
        "its own wins"
    );
}

#[test]
fn a_list_without_any_emoji_keeps_no_place_for_one() {
    let view = View {
        saved: all_subs(&family(), Saved::default()),
        ..View::default()
    };
    let got = lines(&family(), &Archived::new(), &view, NOW);
    for id in ["p", "f", "q", "r"] {
        assert_eq!(chat_line(&got, id).icon, Slot::Off, "{id}");
    }
}

#[test]
fn icons_are_kept_with_the_chat_and_go_30_days_after_it_like_a_note() {
    let live = vec![chat("a", Some(r"E:\a\Alpha"), 1)];
    let mut saved = grouped(&live);
    for id in ["a", "b", "k", "young"] {
        saved.icons.insert(id.into(), CRAB.into());
    }
    saved.kept.insert("k".into(), "Kept".into());
    saved.gone.insert("b".into(), NOW - 31 * DAY_MS);
    saved.gone.insert("k".into(), NOW - 31 * DAY_MS);
    saved.gone.insert("young".into(), NOW - 10 * DAY_MS);
    let after = arrange(&saved, &live, NOW);
    assert!(after.icons.contains_key("a"), "a listed chat keeps it");
    assert!(
        after.icons.contains_key("k"),
        "an always kept chat keeps it"
    );
    assert!(after.icons.contains_key("young"), "gone for 10 days: kept");
    assert!(!after.icons.contains_key("b"), "gone for 31 days: dropped");
    // A chat that only has an emoji is still watched for going away.
    let later = arrange(&after, &live, NOW + DAY_MS);
    assert!(later.gone.contains_key("young"));
}
