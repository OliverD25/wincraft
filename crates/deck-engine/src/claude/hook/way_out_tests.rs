//! A card of four questions that ends before the last answer: the first two
//! are answered, the third is picked but not sent. For each way out, what
//! the board sends through the hook's own files and what the hook prints
//! for Claude.

use std::sync::Arc;

use serde_json::Value;

use super::super::{Claude, Places};
use super::output;
use super::table_tests::{run, scratch, Made};
use crate::agent::hook::Asks;
use crate::card::form::{Done, Focus, Key};
use crate::card::held::{Asked, Board, End, Held, Press};
use crate::chats::BARE_AGENT;
use crate::hold::{self, away_releases, dir_in, releases, Front, Release, Reply};
use crate::host::fake::Fake;

const FOUR: &str = r#"{"hook_event_name":"PreToolUse","session_id":"s-1","tool_name":"AskUserQuestion","tool_use_id":"toolu_4","tool_input":{"questions":[
{"question":"One?","options":[{"label":"Red"},{"label":"Blue"}]},
{"question":"Two?","options":[{"label":"Small"},{"label":"Large"}]},
{"question":"Three?","options":[{"label":"Early"},{"label":"Late"}]},
{"question":"Four?","options":[{"label":"Left"},{"label":"Right"}]}]}}"#;

const NOW: u64 = 1_000_000;
const HOLD_S: u64 = 120;

fn prints(_agent: &str, asks: &Asks, reply: &Reply) -> Option<String> {
    Some(output(asks, reply, "Denied.").unwrap_or_default())
}

/// The card as the user left it: "Early" is marked on the third question,
/// with Space, which picks and does not go on.
fn picked(board: &mut Board, id: &str) {
    let held = board.get_mut(id).unwrap();
    held.press(Press::Option(1));
    held.press(Press::Option(0));
    held.key(Key::Tab);
    held.key(Key::Space);
    assert_eq!(held.step(), 2, "the third one shows");
    assert_eq!(held.focus(), Focus::Option(0));
    let Asked::Question(form) = &held.asked else {
        panic!("a question card");
    };
    assert_eq!(form.picks[2].chosen, [0], "picked and not sent");
}

/// Runs the hook on the four questions; `leave` is the way out. Returns how
/// the card ended and what the hook printed. `own_text`: the app writes the
/// text, as it does for a hook of this version.
fn left(
    name: &str,
    own_text: bool,
    leave: impl Fn(&mut Board, &str) -> Option<End>,
) -> (Option<End>, Option<String>) {
    let dir = scratch(&format!("out-{name}-{own_text}"));
    let folder = dir_in(&dir);
    let mut end = None;
    let mut made = Made {
        holds: Some(Box::new(|id| {
            let request = hold::read_request(&folder, id).expect("the hook's request");
            let claude = Claude::new(Places::default(), Arc::new(Fake::default()));
            let asked = Asked::of(&claude, &request, true).expect("a question card");
            let chat = ("Chat".to_string(), Some("local_a".to_string()));
            let mut board = Board::new(folder.clone());
            if own_text {
                board = board.printing(prints);
            }
            board.add(Held::new(&request, asked, chat, NOW, HOLD_S));
            picked(&mut board, id);
            end = leave(&mut board, id);
            1
        })),
        ..Made::default()
    };
    let out = run(&dir, &[FOUR], &mut made).remove(0);
    drop(made);
    let _ = std::fs::remove_dir_all(&dir);
    (end, out)
}

fn pass(board: &mut Board, id: &str) -> Option<End> {
    board.finish(id, Done::Reply(Reply::PASS), NOW)
}

/// As the app does it when a window or the empty chair lets questions go.
fn let_go(board: &mut Board, release: &Release) -> Option<End> {
    let ids = board.released(release, BARE_AGENT);
    assert_eq!(ids.len(), 1, "{release:?} lets the question go");
    pass(board, &ids[0])
}

/// Claude is told the two sent answers, and the chat asks the other two.
fn two_answers_reached_claude(way: &str, out: Option<String>) {
    let out = out.unwrap_or_else(|| panic!("{way}: the hook printed nothing"));
    let value: Value = serde_json::from_str(&out).unwrap();
    let specific = &value["hookSpecificOutput"];
    assert_eq!(specific["permissionDecision"], "ask", "{way}");
    let left = specific["updatedInput"]["questions"].as_array().unwrap();
    let left: Vec<&str> = left
        .iter()
        .filter_map(|one| one["question"].as_str())
        .collect();
    assert_eq!(
        left,
        ["Question 3 of 4: Three?", "Question 4 of 4: Four?"],
        "{way}"
    );
    let told = specific["additionalContext"].as_str().unwrap();
    assert!(
        told.ends_with(r#"{"One?":"Blue","Two?":"Small"}"#),
        "{way}: {told}"
    );
    assert!(
        !told.contains("Early"),
        "{way}: the shown pick was not sent"
    );
}

#[test]
fn every_way_out_takes_the_sent_answers_along() {
    type Way = fn(&mut Board, &str) -> Option<End>;
    let ways: [(&str, Way, End); 7] = [
        (
            "link",
            |board, id| {
                let done = board.get_mut(id)?.press(Press::InApp);
                board.finish(id, done, NOW)
            },
            End::InApp,
        ),
        (
            "ctrl-enter",
            |board, id| {
                let done = board.get_mut(id)?.key(Key::InApp);
                board.finish(id, done, NOW)
            },
            End::InApp,
        ),
        ("close", pass, End::InApp),
        (
            "chat-in-front",
            |board, _| {
                let shows = Some("local_a".to_string());
                let_go(board, &releases(Front::OtherChat, shows, true))
            },
            End::InApp,
        ),
        (
            "app-in-front",
            |board, _| let_go(board, &releases(Front::AgentApp, None, true)),
            End::InApp,
        ),
        (
            "left-alone",
            |board, _| let_go(board, &away_releases(true)),
            End::InApp,
        ),
        (
            "time",
            |board, id| {
                board.tick(NOW + HOLD_S * 1000 - 1000, |_| true, |_, _| false);
                Some(board.get(id)?.end?.0)
            },
            End::TimedOut,
        ),
    ];
    for (way, leave, wanted) in ways {
        for own_text in [true, false] {
            let (end, out) = left(way, own_text, leave);
            assert_eq!(end, Some(wanted), "{way}");
            two_answers_reached_claude(way, out);
        }
    }
}

/// Answered in the chat itself: nothing is sent, and Claude has the answers
/// from there.
#[test]
fn a_question_answered_in_the_chat_gets_nothing_from_the_card() {
    let (end, out) = left("in-chat", true, |board, id| {
        board.tick(NOW + 1000, |_| true, |_, _| true);
        Some(board.get(id)?.end?.0)
    });
    assert_eq!(end, Some(End::AnsweredInApp));
    assert_eq!(out, None);
}
