use super::*;
use crate::chats::Doing;
use crate::claude::sessions::Lineage;
use crate::claude::turns::{Branch, Context, End};

const NOW: u64 = 1_800_000_000_000;
const MIN: u64 = 60_000;

fn session() -> Session {
    Session {
        id: "local_a".into(),
        cli_session_id: "0f3a".into(),
        last_activity: Some(NOW - MIN),
        last_turn_edge: Some(NOW - 2 * MIN),
        latest_user: Some(NOW - 5 * MIN),
        lineage: Lineage {
            cwd: Some("C:/work".into()),
            last_focused: Some(NOW - 3 * MIN),
            ..Lineage::default()
        },
        ..Session::default()
    }
}

#[test]
fn a_session_and_its_turn_are_told_in_neutral_words() {
    let turn = Turn {
        end: End::ToolCalled,
        text: Some("I read it first.".into()),
        tool: Some("Read".into()),
        context: Context {
            tokens: Some(40_000),
            ..Context::default()
        },
        ..Turn::default()
    };
    let told = told(&session(), Some(turn), (2, Some(7)), Some(100_000), NOW);
    assert_eq!(told.activity.doing, Some(Doing::Background));
    assert_eq!((told.activity.jobs, told.activity.since), (2, Some(7)));
    assert_eq!(told.asked_at, Some(NOW - 5 * MIN));
    assert_eq!(told.turned_at, Some(NOW - 2 * MIN));
    assert_eq!(told.focused_at, Some(NOW - 3 * MIN));
    assert_eq!(told.context.map(|c| (c.tokens, c.limit)), {
        Some((40_000, 100_000))
    });
    assert_eq!(told.fork.expect("a clean id").session, "0f3a");
    let last = told.last.expect("the turn was read");
    assert_eq!(last.end, End::ToolCalled);
    assert_eq!(last.tool.expect("a tool").doing, "Reading a file");
}

#[test]
fn a_transcript_not_read_yet_is_not_known() {
    let told = told(&session(), None, (0, None), None, NOW);
    assert_eq!(told.activity.doing, Some(Doing::Idle));
    assert!(told.last.is_none() && told.context.is_none());
}

#[test]
fn only_the_desktop_apps_chats_are_here_and_have_a_link() {
    let claude = Claude::new(
        Default::default(),
        Arc::new(crate::host::fake::Fake::default()),
    );
    for (id, here) in [
        ("local_a", true),
        ("home2/-home-x/0f3a", false),
        ("fork/0f3a", false),
    ] {
        assert_eq!(claude.is_here(id), here, "{id}");
        assert_eq!(claude.open(id).is_some(), here, "{id}");
    }
    assert_eq!(claude.short_model("claude-opus-5-5"), "opus-5-5");
    assert_eq!(claude.short_model("other"), "other");
}

/// The app's file keeps the branch the chat started on (seen on 2026-12-24
/// in 32 of 150 chats).
#[test]
fn the_branch_of_the_transcript_wins_over_the_one_the_chat_started_on() {
    let mut session = session();
    session.lineage.branch = Some("claude/first".into());
    let branch = |turn: Option<&Turn>| record(&session, turn).branch.unwrap();
    assert_eq!(branch(None), "claude/first");
    let mut turn = Turn::default();
    assert_eq!(branch(Some(&turn)), "claude/first");
    turn.branches = vec![Branch {
        folder: r"C:\work".into(),
        name: "work/now".into(),
    }];
    assert_eq!(branch(Some(&turn)), "work/now");
}
