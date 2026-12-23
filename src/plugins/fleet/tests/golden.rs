//! The list as the window builds it, as text, against a file in the
//! repository: a change that moves code must not change what is shown.
//! To accept a wanted change, run the test once with
//! `WINCRAFT_UPDATE_GOLDEN=1` and read the diff of `golden.txt`.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use std::sync::Arc;

use deck_engine::agent::{Agent, AgentChat};
use deck_engine::claude::{Claude, Places};
use deck_engine::engine::Engine;
use serde_json::json;

use crate::core::agents::Pc;
use crate::core::claude_windows::ChatWindow;
use crate::plugins::fleet::labels::time_label;
use crate::plugins::fleet::model::{lines, Archived, Line, View};
use crate::plugins::fleet::servers::Aliases;
use crate::plugins::fleet::status::Seen;
use crate::plugins::fleet::{demo, store};

use super::agents::Plain;
use super::picture;

const NOW: u64 = 1_800_000_000_000;
const MIN: u64 = 60_000;
const HOUR: u64 = 60 * MIN;
const DAY: u64 = 24 * HOUR;

/// The lines of the list, one row of text each.
fn dump(into: &mut String, list: &[Line]) {
    for line in list {
        match line {
            Line::Group(g) => writeln!(
                into,
                "group {} | chats {} | {:?} | {}",
                g.name,
                g.chats,
                g.roll,
                time_label(g.roll_since, NOW)
            ),
            Line::Chat(c) => writeln!(
                into,
                "{}chat {} | {:?} | {} | {}",
                "  ".repeat(c.depth + 1),
                c.chat.title,
                c.chat.mark,
                c.chat.text.as_deref().unwrap_or("-"),
                time_label(c.chat.since, NOW)
            ),
            Line::Cold(c) => writeln!(into, "cold {} | {:?} | open {}", c.chats, c.days, c.open),
            Line::Hidden(h) => writeln!(into, "hidden {h:?}"),
            Line::Add(a) => writeln!(into, "add {} | open {}", a.chats, a.open),
            Line::Space(space) => writeln!(into, "space {space:?}"),
            Line::Outside(o) => writeln!(into, "outside {} | open {}", o.chats, o.open),
            Line::Forgotten(f) => writeln!(into, "forgotten {} | open {}", f.chats, f.open),
            Line::Sub(s) => writeln!(into, "sub {}", s.line.chat.title),
        }
        .unwrap();
    }
}

/// The list in its main forms: everything, with the cold chats folded, and
/// only the open windows.
fn both_views(
    into: &mut String,
    name: &str,
    chats: &[crate::plugins::fleet::model::Chat],
    archived: &Archived,
    saved: &store::Saved,
    favorites: &[String],
) {
    let forms = [
        ("all", false, false),
        ("cold folded", false, true),
        ("open windows", true, true),
    ];
    for (what, only_open, fold_cold) in forms {
        let view = View {
            only_open,
            fold_cold,
            saved: saved.clone(),
            favorites: favorites.to_vec(),
            ..View::default()
        };
        writeln!(into, "== {name}, {what}").unwrap();
        dump(into, &lines(chats, archived, &view, NOW));
    }
}

fn demo_scene(into: &mut String) {
    let (chats, saved, favorites) = demo::scene(NOW, View::default().cold_ms);
    both_views(into, "demo", &chats, &Archived::new(), &saved, &favorites);
}

fn assistant(at: &str, block: serde_json::Value) -> String {
    format!(
        r#"{{"parentUuid":"p","isSidechain":false,"message":{{"model":"claude-sonnet-5","type":"message","role":"assistant","content":[{block}]}},"requestId":"r","type":"assistant","uuid":"a","timestamp":"{at}"}}"#
    )
}

fn said(at: &str, text: &str) -> String {
    assistant(at, json!({"type":"text","text":text}))
}

fn tool(at: &str, name: &str, input: serde_json::Value) -> String {
    assistant(
        at,
        json!({"type":"tool_use","id":"toolu_1","name":name,"input":input}),
    )
}

fn typed(at: &str, text: &str) -> String {
    format!(
        r#"{{"parentUuid":"p","isSidechain":false,"promptId":"x","type":"user","message":{{"role":"user","content":{}}},"uuid":"u","timestamp":"{at}"}}"#,
        json!(text)
    )
}

/// One made-up chat: its session file's fields and its transcript.
struct Made {
    id: &'static str,
    title: &'static str,
    project: &'static str,
    /// Minutes before `NOW`: the user's message, the turn's last edge, the
    /// last activity.
    ago: (u64, u64, u64),
    parent: Option<&'static str>,
    transcript: Vec<String>,
}

fn made() -> Vec<Made> {
    let early = "2027-01-15T07:30:00.000Z";
    let late = "2027-01-15T07:55:00.000Z";
    let chat = |id, title, project, ago, transcript| Made {
        id,
        title,
        project,
        ago,
        parent: None,
        transcript,
    };
    let mut all = vec![
        chat(
            "asks",
            "Ask about the schema",
            "shop",
            (10, 2, 2),
            vec![
                typed(early, "plan it"),
                tool(
                    late,
                    "AskUserQuestion",
                    json!({"questions":[{"question":"Which database should it use?"}]}),
                ),
            ],
        ),
        chat(
            "approve",
            "Deploy the site",
            "shop",
            (10, 3, 3),
            vec![
                typed(early, "deploy"),
                tool(late, "Bash", json!({"command":"npm run deploy"})),
            ],
        ),
        chat(
            "working",
            "Write the tests",
            "shop",
            (4, 4, 1),
            vec![
                typed(late, "write tests"),
                tool(late, "Edit", json!({"file_path":"a.rs"})),
            ],
        ),
        chat(
            "background",
            "Run the long build",
            "tools",
            (20, 15, 15),
            vec![
                typed(early, "build"),
                format!(
                    r#"{{"type":"user","timestamp":"{early}","toolUseResult":{{"stdout":"","backgroundTaskId":"b1","backgroundCwdHint":"x"}}}}"#
                ),
                said(late, "The build runs. I will wait."),
            ],
        ),
        chat(
            "server",
            "Check the server",
            "tools",
            (5, 5, 1),
            vec![
                typed(late, "check"),
                tool(late, "Bash", json!({"command":"ssh rdehome2 'uptime'"})),
            ],
        ),
        chat(
            "unseen",
            "Rename the module",
            "tools",
            (30, 20, 20),
            vec![
                typed(early, "rename"),
                said(early, "Renamed the module. All tests pass."),
            ],
        ),
        chat(
            "stopped",
            "Try another layout",
            "blog",
            (50, 40, 40),
            vec![
                typed(early, "try it"),
                typed(early, "[Request interrupted by user]"),
            ],
        ),
        chat(
            "failed",
            "Summarise the log",
            "blog",
            (60, 45, 45),
            vec![
                typed(early, "summarise"),
                format!(
                    r#"{{"parentUuid":"p","isSidechain":false,"message":{{"model":"<synthetic>","type":"message","role":"assistant","content":[{{"type":"text","text":"API Error: 529 Overloaded"}}]}},"isApiErrorMessage":true,"type":"assistant","uuid":"a","timestamp":"{early}"}}"#
                ),
            ],
        ),
        chat(
            "cooling",
            "Draft the post",
            "blog",
            (5 * 60, 4 * 60 + 50, 4 * 60 + 50),
            vec![said(
                "2027-01-15T03:10:00.000Z",
                "The draft is ready. Read it.",
            )],
        ),
        chat(
            "frozen",
            "Old idea",
            "attic",
            (9 * 24 * 60, 9 * 24 * 60 - 5, 9 * 24 * 60 - 5),
            Vec::new(),
        ),
    ];
    all.push(Made {
        parent: Some("asks"),
        ..chat(
            "fork",
            "Ask again in a fork",
            "shop",
            (90, 80, 80),
            vec![said(early, "Done.")],
        )
    });
    all.push(Made {
        parent: Some("gone"),
        ..chat(
            "orphan",
            "Fork of a lost chat",
            "blog",
            (90, 80, 80),
            Vec::new(),
        )
    });
    all
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// What the adapter tells about the files under `root`, in the order of
/// `made`: the reader's own order changes from run to run.
fn read(root: &Path) -> Vec<AgentChat> {
    let places = Places {
        app: Some(root.to_path_buf()),
        projects: Some(root.join("projects")),
        ..Places::default()
    };
    let claude = Claude::new(places, Arc::new(Pc));
    claude.read_now();
    let ids: Vec<String> = made().iter().map(|m| format!("local_{}", m.id)).collect();
    claude.watch(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    claude.read_transcripts();
    let mut known = claude.chats(NOW);
    known.sort_by_key(|chat| ids.iter().position(|id| chat.record.id == *id));
    known
}

/// The made-up chats through the real readers: session files and
/// transcripts on disk.
fn files_scene(into: &mut String, root: &Path) {
    let before = |minutes: u64| NOW - minutes * MIN;
    for chat in made() {
        let file = json!({
            "sessionId": format!("local_{}", chat.id),
            "cliSessionId": format!("cli-{}", chat.id),
            "title": chat.title,
            "originCwd": format!("C:\\made\\{}", chat.project),
            "branch": "main",
            "model": "claude-sonnet-5",
            "createdAt": NOW - 30 * DAY,
            "latestUserFrameAt": before(chat.ago.0),
            "lastTurnEdgeAt": before(chat.ago.1),
            "lastActivityAt": before(chat.ago.2),
            "forkedFromSessionId": chat.parent.map(|p| format!("local_{p}")),
        });
        write(
            &root.join(format!("claude-code-sessions/a/b/local_{}.json", chat.id)),
            &file.to_string(),
        );
        let text: String = chat.transcript.iter().map(|l| format!("{l}\n")).collect();
        write(
            &root.join(format!("projects/made/cli-{}.jsonl", chat.id)),
            &text,
        );
    }
    let known = read(root);
    let window = |hwnd, id: &str, waiting: Option<u64>, approval| ChatWindow {
        hwnd,
        session_id: format!("local_{id}"),
        waiting_since: waiting.map(before),
        approval,
    };
    let windows = [
        window(1, "asks", Some(2), false),
        window(2, "approve", Some(3), true),
        window(3, "working", None, false),
    ];
    let mut seen = Seen::default();
    seen.note(&[], None, NOW - HOUR);
    let aliases = Aliases::build(&["rdehome2".to_string()], None);
    let cold_ms = View::default().cold_ms;
    let engine = Engine::new(vec![Arc::new(Plain {
        name: deck_engine::claude::AGENT,
        chats: known,
    })]);
    let (shown, _) = picture(&engine, (&windows, &seen), &aliases, (NOW, cold_ms));
    let archived = Archived::from([("local_gone".to_string(), "The lost chat".to_string())]);
    both_views(into, "files", &shown.chats, &archived, &shown.saved, &[]);
}

#[test]
fn the_list_shows_what_the_file_in_the_repository_says() {
    let root = std::env::temp_dir().join(format!("wincraft-golden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut shown = String::new();
    demo_scene(&mut shown);
    files_scene(&mut shown, &root);
    let _ = std::fs::remove_dir_all(&root);
    let golden =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/plugins/fleet/tests/golden.txt");
    if std::env::var_os("WINCRAFT_UPDATE_GOLDEN").is_some() {
        write(&golden, &shown);
    }
    let kept = std::fs::read_to_string(&golden).unwrap_or_default();
    assert_eq!(shown, kept.replace("\r\n", "\n"));
}
