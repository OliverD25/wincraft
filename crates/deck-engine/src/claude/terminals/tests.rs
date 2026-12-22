//! Sessions in a terminal next to the desktop app's: what the hook wrote
//! and a transcript on disk, through the adapter and the snapshot.

use std::path::PathBuf;
use std::sync::Arc;

use super::*;
use crate::agent::{Agent, End, Open};
use crate::chats::{Ask, ChatId, Doing, Wait};
use crate::claude::{Claude, Places};
use crate::engine::Engine;
use crate::host::fake::Fake;
use crate::list::status::Seen;
use crate::list::store::Saved;
use crate::snapshot::{Given, Shown};
use crate::terminal::{Console, Process};

const MIN: u64 = 60_000;

struct Made {
    root: PathBuf,
    host: Arc<Fake>,
    claude: Arc<Claude>,
    now: u64,
}

impl Made {
    fn new(name: &str) -> Made {
        let root = std::env::temp_dir().join(format!("deck-listed-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["app/claude-code-sessions/a/b", "projects/p", "terminals"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        let host = Arc::new(Fake::default());
        let places = Places {
            app: Some(root.join("app")),
            projects: Some(root.join("projects")),
            terminals: Some(root.join("terminals")),
            ..Places::default()
        };
        let claude = Arc::new(Claude::new(places, host.clone()));
        Made {
            root,
            host,
            claude,
            now: crate::time::now_ms(),
        }
    }

    /// A session whose hook told these minutes ago: the user's message and
    /// the turn's end.
    fn session(&self, id: &str, asked: Option<u64>, turned: Option<u64>, transcript: &str) {
        let process = Process {
            pid: id.bytes().map(u32::from).sum(),
            started: 1,
        };
        self.host
            .parents
            .lock()
            .unwrap()
            .push((process, "claude", ""));
        let path = self.root.join(format!("projects/p/{id}.jsonl"));
        if !transcript.is_empty() {
            std::fs::write(&path, transcript).unwrap();
        }
        let terminal = Terminal {
            agent: AGENT.into(),
            session: id.into(),
            folder: Some(r"C:\work\shop\.claude\worktrees\wt".into()),
            transcript: Some(path),
            model: Some("claude-opus-5-6[1m]".into()),
            process,
            console: 77,
            first: self.now - 90 * MIN,
            last: self.now - MIN,
            asked: asked.map(|ago| self.now - ago * MIN),
            turned: turned.map(|ago| self.now - ago * MIN),
        };
        let file = self.root.join(format!("terminals/{id}.json"));
        std::fs::write(file, serde_json::to_string(&terminal).unwrap()).unwrap();
    }

    fn app_chat(&self, id: &str, cli: &str) {
        let file = self
            .root
            .join(format!("app/claude-code-sessions/a/b/local_{id}.json"));
        let text = format!(
            r#"{{"sessionId":"local_{id}","cliSessionId":"{cli}","title":"App {id}","cwd":"C:\\work\\shop"}}"#
        );
        std::fs::write(file, text).unwrap();
    }

    fn read(&self) {
        self.claude.read_now();
        let ids: Vec<String> = self
            .claude
            .terminals
            .running()
            .into_iter()
            .map(|r| r.id)
            .collect();
        self.claude
            .watch(&ids.iter().map(String::as_str).collect::<Vec<_>>());
        self.claude.read_transcripts();
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn user(text: &str, at: &str) -> String {
    format!(
        "{{\"parentUuid\":null,\"isSidechain\":false,\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"{text}\"}},\"gitBranch\":\"feat/cart\",\"timestamp\":\"{at}\"}}\n"
    )
}

fn reply(text: &str, at: &str) -> String {
    format!(
        "{{\"parentUuid\":\"p\",\"isSidechain\":false,\"message\":{{\"model\":\"claude-opus-5-6\",\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"{text}\"}}]}},\"type\":\"assistant\",\"gitBranch\":\"feat/cart\",\"timestamp\":\"{at}\"}}\n"
    )
}

const OLD: &str = "2026-01-01T00:00:00.000Z";

/// The list as it is drawn: one line per chat, in the arrangement's order.
fn picture(made: &Made, shown: &[Shown]) -> Vec<String> {
    let engine = Engine::new(vec![made.claude.clone()]);
    let snapshot = engine.snapshot(
        Given {
            shown,
            seen: &Seen::watching_since(made.now - 30 * MIN),
            saved: &Saved::default(),
            times: (made.now, 24 * 60 * MIN),
        },
        &mut (),
    );
    let mut lines: Vec<String> = snapshot
        .chats
        .iter()
        .map(|chat| {
            format!(
                "{} | {} | {:?} | {} | {} | {} | {}",
                chat.id,
                chat.title,
                chat.mark,
                chat.text.as_deref().unwrap_or("-"),
                chat.folder.as_deref().unwrap_or("-"),
                chat.branch.as_deref().unwrap_or("-"),
                chat.model.as_deref().unwrap_or("-"),
            )
        })
        .collect();
    lines.sort();
    lines
}

#[test]
fn sessions_in_a_terminal_are_listed_next_to_the_apps_chats() {
    let made = Made::new("list");
    made.app_chat("a", "both");
    let named = "{\"type\":\"custom-title\",\"customTitle\":\"Cart rules\"}\n";
    made.session("both", Some(5), None, &user("Hidden twin", OLD));
    made.session(
        "asks",
        Some(20),
        Some(10),
        &(user("First words", OLD) + named + &reply("Which one?", OLD)),
    );
    made.session("busy", Some(3), Some(9), &user("**Fix** the cart", OLD));
    made.session(
        "done",
        Some(20),
        Some(8),
        &(user("Add a test", OLD) + &reply("It is added.", OLD)),
    );
    made.session("empty", None, None, "");
    made.read();
    let wait = Wait {
        ask: Ask::Question,
        text: None,
        since: made.now - 10 * MIN,
    };
    let shown = [Shown {
        chat: "terminal/asks".into(),
        window: Some(9isize.into()),
        wait: Some(wait),
    }];
    let shop = r"C:\work\shop | feat/cart | claude-opus-5-6[1m]";
    assert_eq!(
        picture(&made, &shown),
        [
            r"local_a | App a | Unknown | - | C:\work\shop | - | -".to_string(),
            format!("terminal/asks | Cart rules | AsksYou | Which one? | {shop}"),
            format!("terminal/busy | Fix the cart | Working | Thinking | {shop}"),
            format!("terminal/done | Add a test | DoneNotSeen | It is added. | {shop}"),
            r"terminal/empty | New chat | Idle(Fresh) | - | C:\work\shop | - | claude-opus-5-6[1m]"
                .to_string(),
        ]
    );
}

#[test]
fn a_terminal_chat_has_all_a_row_needs() {
    let made = Made::new("row");
    let text = user("Fix it", OLD) + &reply("Done.", OLD);
    made.session("0f3a", Some(20), Some(10), &text);
    made.read();
    let chat = made.claude.chats(made.now).pop().expect("the session");
    assert_eq!(chat.told.activity.doing, Some(Doing::Idle));
    assert_eq!(chat.told.last.expect("its last turn").end, End::Replied);
    let fork = chat.told.fork.expect("it can be forked");
    assert_eq!(fork.session, "0f3a");
    assert!(fork.folder.ends_with("wt"), "the folder it runs in");
    assert!(chat.told.terminal.is_some());
    let id = made.claude.chat_of("0f3a");
    assert_eq!(id.as_deref(), Some("terminal/0f3a"));
    let process = Process {
        pid: 298,
        started: 1,
    };
    let console = Console {
        process,
        window: 77,
    };
    assert_eq!(
        made.claude.open("terminal/0f3a"),
        Some(Open::Terminal(console))
    );
    assert_eq!(made.claude.open("terminal/none"), None);
    assert_eq!(
        made.claude
            .find(&|id| id == "terminal/0f3a", made.now)
            .len(),
        1
    );
    let engine = Engine::new(vec![made.claude.clone()]);
    let terminals = engine.terminals();
    assert_eq!(terminals[0].0, ChatId::from("terminal/0f3a"));
    assert_eq!(terminals[0].1.console, console);
}

#[test]
fn an_ended_session_leaves_the_list_with_its_file() {
    let made = Made::new("ends");
    made.session("one", Some(5), None, "");
    made.read();
    assert_eq!(made.claude.terminals.all().len(), 1);
    made.host.parents.lock().unwrap().clear();
    made.read();
    assert!(made.claude.terminals.all().is_empty());
    assert!(!made.root.join("terminals/one.json").exists());
}

#[test]
fn a_turn_of_a_second_is_over() {
    let made = Made::new("short");
    made.session("s", Some(5), Some(5), &reply("Yes.", OLD));
    made.read();
    let line = &picture(&made, &[])[0];
    assert!(line.contains("| DoneNotSeen | Yes."), "{line}");
}

#[test]
fn a_stopped_turn_is_not_working_though_the_hook_heard_no_end() {
    let made = Made::new("stopped");
    let later = "2099-01-01T00:00:00.000Z";
    let text = user("Fix it", OLD) + &user("[Request interrupted by user]", later);
    made.session("s", Some(5), None, &text);
    made.read();
    let line = &picture(&made, &[])[0];
    assert!(line.contains("| Stopped |"), "{line}");
}

#[test]
fn the_name_is_the_users_then_claudes_then_the_first_typed_message() {
    let mut words = Words::default();
    assert_eq!(words.title(), "New chat");
    for line in [
        r#"{"type":"user","isMeta":true,"message":{"content":"Caveat"}}"#,
        r#"{"type":"user","message":{"content":"<command-name>/model</command-name>"}}"#,
        r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"x"}]}}"#,
    ] {
        words.line(line);
    }
    assert_eq!(words.title(), "New chat", "nothing was typed yet");
    words.line(r#"{"type":"user","message":{"content":[{"type":"text","text":"Fix the cart"}]}}"#);
    words.line(r#"{"type":"user","message":{"content":"And the menu"}}"#);
    assert_eq!(words.title(), "Fix the cart");
    words.line(r#"{"type":"ai-title","aiTitle":"Cart repair"}"#);
    assert_eq!(words.title(), "Cart repair");
    words.line(r#"{"type":"custom-title","customTitle":"Mine"}"#);
    words.line(r#"{"type":"ai-title","aiTitle":"Another"}"#);
    assert_eq!(words.title(), "Mine");
}

#[test]
fn a_node_install_is_known_by_its_package() {
    let program = |path, command| is_program(&Program { path, command });
    assert!(program(r"C:\Users\x\.local\bin\claude.exe", ""));
    let package = r"node C:\npm\node_modules\@anthropic-ai\claude-code\cli.js";
    assert!(program(r"C:\nodejs\node.exe", package));
    assert!(!program(r"C:\nodejs\node.exe", "node server.js"));
    assert!(!program(r"C:\Windows\cmd.exe", "cmd /c claude-code"));
}

#[test]
fn only_a_session_a_person_uses_in_a_terminal_is_in_a_terminal() {
    let told = |entrypoint: &str, kind: Option<&str>| {
        in_terminal(&|name| match name {
            "CLAUDE_CODE_ENTRYPOINT" => Some(entrypoint.to_string()),
            "CLAUDE_CODE_SESSION_KIND" => kind.map(str::to_string),
            _ => None,
        })
    };
    assert!(told("cli", None));
    assert!(!told("cli", Some("bg")), "it runs in the background");
    for other in [
        "sdk-cli",
        "sdk-ts",
        "claude-desktop",
        "claude-vscode",
        "local-agent",
        "",
    ] {
        assert!(!told(other, None), "{other}");
    }
    assert!(!in_terminal(&|_| None));
}
