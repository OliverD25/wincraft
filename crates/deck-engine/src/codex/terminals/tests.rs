//! Codex sessions in terminals: made-up hook events, a made-up `.codex`
//! folder and made-up processes, through the same hook the app runs.

use serde_json::{json, Value};

use super::*;
use crate::agent::{Agent, Open};
use crate::chats::{Ask, Doing};
use crate::codex::tests::{finished, meta, soon, started, Home, ONE, TWO};
use crate::codex::{Codex, Places};
use crate::hold::{answer, dir_in, read_request, write_request, Reply, Request, Sent};
use crate::hook::{App, Hook};
use crate::host::fake::Fake;
use crate::terminal::{dir_in as terminals_in, Process, Seen};

const CODEX: Process = Process {
    pid: 40,
    started: 400,
};

/// The running app: what it was told, and an answer it gives to a hold.
#[derive(Default)]
struct Card {
    told: Vec<String>,
    reply: Option<Reply>,
    folder: std::path::PathBuf,
}

impl App for Card {
    fn waits(&mut self, session: &str, ask: Ask) {
        self.told.push(format!("waits {session} {ask:?}"));
    }
    fn answered(&mut self, session: &str) {
        self.told.push(format!("answered {session}"));
    }
    fn hold(&mut self, id: &str) -> u64 {
        let folder = dir_in(&self.folder);
        let request = read_request(&folder, id).unwrap();
        assert_eq!((request.agent(), request.approval), (AGENT, true));
        let Some(reply) = &self.reply else {
            return 0;
        };
        assert_eq!(answer(&folder, id, reply), Sent::Taken);
        5
    }
    fn denied(&self) -> &str {
        "The user said no."
    }
}

struct Made {
    home: Home,
    host: Arc<Fake>,
    card: Card,
}

impl Made {
    fn new(name: &str) -> Made {
        let home = Home::new(name);
        let host = Arc::new(Fake::default());
        *host.now.lock().unwrap() = soon();
        let shell = Process { pid: 9, started: 9 };
        *host.parents.lock().unwrap() = vec![
            (shell, "pwsh.exe", "pwsh -Command x"),
            (CODEX, r"C:\npm\codex.exe", "codex"),
        ];
        let card = Card {
            folder: home.0.clone(),
            ..Card::default()
        };
        Made { home, host, card }
    }

    fn codex(&self) -> Codex {
        let places = Places {
            home: Some(self.home.0.clone()),
            terminals: vec![terminals_in(&self.home.0)],
        };
        Codex::new(places, self.host.clone())
    }

    fn event(&mut self, session: &str, name: &str, more: Value) -> Option<String> {
        let mut input = json!({
            "session_id": session,
            "transcript_path": self.home.path(session),
            "cwd": "/work/shop",
            "hook_event_name": name,
            "model": "gpt-6-luna",
        });
        for (key, value) in more.as_object().unwrap() {
            input[key] = value.clone();
        }
        let codex = Codex::new(Places::default(), self.host.clone());
        let hook = Hook {
            agent: &codex,
            host: &*self.host,
            folder: &self.home.0,
        };
        hook.run(&input.to_string(), &mut self.card)
    }

    fn approval(&mut self) -> Option<String> {
        let input = json!({ "command": "echo hi > a.txt", "description": "why" });
        let more = json!({ "tool_name": "Bash", "tool_input": input });
        self.event(ONE, "PermissionRequest", more)
    }
}

/// What `codex` writes first in a terminal.
fn first(source: &str) -> String {
    let who = match source {
        "cli" => "codex-tui",
        "exec" => "codex_exec",
        _ => "codex_vscode",
    };
    meta(who, &format!(r#","source":"{source}""#))
}

/// The same since Codex 0.179, which runs its sessions in a service.
fn served() -> String {
    let more = r#","source":"vscode","thread_source":"user""#;
    meta("codex-tui", more)
}

#[test]
fn a_session_in_a_terminal_is_a_row_with_its_terminal() {
    let mut made = Made::new("terminal");
    let codex = made.codex();
    made.event(ONE, "SessionStart", json!({}));
    codex.read_now();
    assert!(codex.terminals().is_empty(), "no file yet, so not known");

    made.home.write(ONE, &[first("cli"), started(1)]);
    made.event(ONE, "UserPromptSubmit", json!({ "prompt": "Go" }));
    codex.read_now();
    let chats = codex.chats(soon());
    assert_eq!(chats[0].record.id.key(), format!("agent:codex:{ONE}"));
    assert_eq!(chats[0].told.terminal.as_deref(), Some("/work/shop"));
    assert_eq!(chats[0].told.activity.doing, Some(Doing::Working));
    let running = codex.terminals().remove(0);
    assert_eq!((running.id.as_str(), running.session.as_str()), (ONE, ONE));
    assert_eq!(running.console.process, CODEX);
    assert_eq!(codex.open(ONE), Some(Open::Terminal(running.console)));

    // Killed in the middle of a turn: no end was written.
    made.host.parents.lock().unwrap().clear();
    codex.read_now();
    let chats = codex.chats(soon());
    assert_eq!(chats[0].told.terminal, None);
    assert_eq!(chats[0].told.activity.doing, Some(Doing::Idle));
    assert!(matches!(codex.open(ONE), Some(Open::Run(_))));
}

#[test]
fn a_run_without_a_person_is_in_no_terminal() {
    let mut made = Made::new("exec");
    let codex = made.codex();
    made.home.write(ONE, &[first("exec"), started(1)]);
    made.home.write(TWO, &[first("vscode"), started(1)]);
    for session in [ONE, TWO] {
        made.event(session, "UserPromptSubmit", json!({}));
    }
    codex.read_now();
    assert!(codex.terminals().is_empty());
}

#[test]
fn an_old_session_that_runs_again_is_listed() {
    let mut made = Made::new("old");
    let later = soon() + crate::codex::LISTED_MS + 1;
    *made.host.now.lock().unwrap() = later;
    let codex = made.codex();
    made.home
        .write(ONE, &[first("cli"), started(1), finished(2)]);
    codex.read_now();
    assert!(codex.chats(later).is_empty());
    made.event(ONE, "SessionStart", json!({ "source": "resume" }));
    codex.read_now();
    assert_eq!(codex.chats(later).len(), 1);
    made.event(ONE, "SessionEnd", json!({ "reason": "other" }));
    codex.read_now();
    assert!(codex.chats(later).is_empty(), "it left again");
}

#[test]
fn an_approval_is_answered_on_the_card() {
    let mut made = Made::new("approval");
    assert_eq!(made.approval(), None, "nobody holds it: Codex asks itself");
    let waits = format!("waits {ONE} Approval");
    assert_eq!(made.card.told, std::slice::from_ref(&waits));

    for (reply, word) in [(Reply::Allow, "allow"), (Reply::Deny, "deny")] {
        made.card.reply = Some(reply);
        let printed: Value = serde_json::from_str(&made.approval().unwrap()).unwrap();
        let decision = &printed["hookSpecificOutput"]["decision"];
        assert_eq!(decision["behavior"], word);
    }
    made.card.reply = Some(Reply::PASS);
    assert_eq!(made.approval(), None);

    // The command ran, or the user stopped the turn in the terminal.
    made.card.told.clear();
    made.event(ONE, "PostToolUse", json!({ "tool_name": "Bash" }));
    made.card.reply = None;
    made.approval();
    made.event(ONE, "Interrupt", json!({}));
    let answered = format!("answered {ONE}");
    assert_eq!(made.card.told, [answered.clone(), waits, answered]);
}

#[test]
fn a_reply_that_ends_with_a_question_waits() {
    let mut made = Made::new("asks");
    let said = json!({ "last_assistant_message": "Done.\n\nShall I push?" });
    made.event(ONE, "Stop", said);
    assert_eq!(made.card.told, [format!("waits {ONE} Question")]);
}

#[test]
fn the_card_says_what_a_tool_call_wants() {
    let codex = Codex::new(Places::default(), Arc::new(Fake::default()));
    let shell = codex.wants("Bash", &json!({ "command": ["rm", "-rf", "x"] }));
    assert_eq!((shell.text.as_str(), shell.shell), ("rm -rf x", true));
    let patch = codex.wants("apply_patch", &json!({ "command": "*** Begin Patch" }));
    assert!(!patch.shell);
    assert_eq!(codex.wants("Other", &Value::Null).text, "Other");
    let long = codex.wants("Other", &json!({ "text": "x".repeat(900) }));
    assert!(long.text.ends_with('\u{2026}'));
}

#[test]
fn the_program_is_codex_or_its_node_package() {
    let is = |path, command| is_program(&Program { path, command });
    assert!(is(r"C:\npm\node_modules\x\codex.exe", ""));
    assert!(is(
        "node.exe",
        r"node C:\npm\node_modules\@openai\codex\bin\codex.js"
    ));
    assert!(!is("node.exe", "node server.js"));
    assert!(!is("pwsh.exe", "pwsh -Command codex"));
}

const SERVICE: Process = Process {
    pid: 50,
    started: 410,
};
const EXE: &str = r"C:\npm\codex.exe";
const SERVES: &str = r#""\\?\C:\daemon\bin\codex.exe" app-server --listen unix://"#;

/// 2027-01-15T07:50:00Z, when `meta` says a session was created.
const CREATED: u64 = 1_799_999_400_000;

fn seen(pid: u32, parent: u32, begun: u64, title: &str) -> Seen {
    Seen {
        process: Process {
            pid,
            started: begun,
        },
        parent,
        begun,
        title: title.to_string(),
    }
}

/// The hook stands under the service; these terminals are open.
fn with_service(name: &str, terminals: Vec<Seen>) -> Made {
    let made = Made::new(name);
    *made.host.parents.lock().unwrap() = vec![(SERVICE, EXE, SERVES), (CODEX, EXE, "codex")];
    let others = terminals.into_iter().map(|one| (one, EXE, "codex"));
    *made.host.others.lock().unwrap() = others.collect();
    made
}

fn message(made: &mut Made, session: &str) -> Option<Process> {
    made.home.write(session, &[served(), started(1)]);
    made.event(session, "UserPromptSubmit", json!({ "prompt": "Go" }));
    let codex = made.codex();
    codex.read_now();
    let running = codex.terminals();
    let found = running.iter().find(|one| one.session == session)?;
    Some(found.console.process)
}

#[test]
fn a_session_in_the_service_is_a_row_until_its_terminal_ends() {
    // The node package, the program it started, and one in another folder.
    let mut made = with_service(
        "served",
        vec![
            seen(60, 9, CREATED - 9_000, "shop"),
            seen(61, 60, CREATED - 8_000, "shop"),
            seen(70, 9, CREATED - 3_000, "Fix it | blog"),
        ],
    );
    let node = r"node C:\npm\node_modules\@openai\codex\bin\codex.js";
    made.host.others.lock().unwrap()[0].1 = "node.exe";
    made.host.others.lock().unwrap()[0].2 = node;
    assert_eq!(message(&mut made, ONE).map(|p| p.pid), Some(61));
    let codex = made.codex();
    codex.read_now();
    let running = codex.terminals().remove(0);
    assert_eq!(codex.open(ONE), Some(Open::Terminal(running.console)));

    // `/quit`: the service goes on, the terminal's program does not.
    made.host.others.lock().unwrap().remove(1);
    codex.read_now();
    assert!(codex.terminals().is_empty());
}

#[test]
fn two_terminals_of_one_service_keep_their_own_sessions() {
    // The same folder: the first was open when the session was created, the
    // second started later.
    let terminals = vec![
        seen(61, 9, CREATED - 8_000, "shop"),
        seen(62, 9, CREATED + 60_000, "shop"),
    ];
    let mut made = with_service("two", terminals);
    assert_eq!(message(&mut made, ONE).map(|p| p.pid), Some(61));
    assert_eq!(message(&mut made, TWO).map(|p| p.pid), Some(62), "is free");
    assert_eq!(message(&mut made, ONE).map(|p| p.pid), Some(61), "stays");

    // A new session in the only terminal takes the place of the old one.
    let mut made = with_service("new", vec![seen(61, 9, CREATED - 8_000, "")]);
    assert_eq!(message(&mut made, ONE).map(|p| p.pid), Some(61));
    *made.host.now.lock().unwrap() += 1_000;
    assert_eq!(message(&mut made, TWO).map(|p| p.pid), Some(61));
    assert_eq!(message(&mut made, ONE), None, "one session at a time");
}

#[test]
fn codex_in_an_editor_or_its_own_app_is_in_no_terminal() {
    let mut made = with_service("editor", vec![seen(61, 9, 1, "shop")]);
    for who in ["codex_vscode", "Codex Desktop", "codex_exec"] {
        let head = meta(who, r#","source":"vscode","thread_source":"user""#);
        made.home.write(ONE, &[head, started(1)]);
        made.event(ONE, "UserPromptSubmit", json!({}));
        let codex = made.codex();
        codex.read_now();
        assert!(codex.terminals().is_empty(), "{who}");
    }
}

#[test]
fn a_service_and_a_run_without_a_window_are_no_terminal() {
    let is = |command| is_program(&Program { path: EXE, command });
    assert!(is("codex"));
    assert!(is(r#""C:\my tools\codex.exe" "explain exec to me""#));
    assert!(is(r"codex resume --last"));
    assert!(!is(SERVES));
    assert!(!is("codex exec hello"));
    assert!(!is("codex app-server daemon pid-update-loop"));
}

/// An approval that waits in another process of the hook.
fn waiting_approval(made: &Made, session: &str, id: &str, pid: u32) {
    let request = Request {
        id: id.into(),
        asks: AGENT.into(),
        session: session.into(),
        approval: true,
        tool_name: "Bash".into(),
        tool_input: Value::Null,
        cwd: String::new(),
        pid,
        at: soon(),
        prints: true,
    };
    write_request(&*made.host, &dir_in(&made.home.0), &request).unwrap();
}

fn runs(made: &Made, pid: u32) {
    let program = (seen(pid, 9, 0, ""), "fleet.exe", "fleet.exe --codex-hook");
    made.host.others.lock().unwrap().push(program);
}

/// Seen with Codex 0.179 on 2026-12-22: after 30 s it put the command in the
/// background and ended its turn, and the card went away with nobody able
/// to answer for ten minutes.
#[test]
fn a_waiting_approval_outlives_the_turn_and_everything_but_a_stop() {
    let mut made = Made::new("outlives");
    assert_eq!(made.approval(), None);
    made.card.told.clear();
    waiting_approval(&made, ONE, "one", 77);
    runs(&made, 77);
    made.event(
        ONE,
        "Stop",
        json!({ "last_assistant_message": "Approval is pending." }),
    );
    made.event(ONE, "Stop", json!({ "last_assistant_message": "May I?" }));
    made.event(ONE, "PostToolUse", json!({ "tool_name": "Bash" }));
    made.event(ONE, "UserPromptSubmit", json!({ "prompt": "go on" }));
    assert!(made.card.told.is_empty(), "{:?}", made.card.told);
    made.event(TWO, "UserPromptSubmit", json!({ "prompt": "hi" }));
    assert_eq!(made.card.told, [format!("answered {TWO}")], "another chat");
    made.card.told.clear();
    made.event(ONE, "Interrupt", json!({}));
    assert_eq!(
        made.card.told,
        [format!("answered {ONE}")],
        "the user stopped it"
    );
}

#[test]
fn a_request_left_by_a_stopped_hook_holds_nothing_up() {
    let mut made = Made::new("left-behind");
    assert_eq!(made.approval(), None);
    made.card.told.clear();
    waiting_approval(&made, ONE, "one", 77);
    made.event(ONE, "Stop", json!({ "last_assistant_message": "Done." }));
    assert_eq!(made.card.told, [format!("answered {ONE}")]);
}

#[test]
fn an_answer_on_the_card_clears_the_mark_unless_another_approval_waits() {
    let mut made = Made::new("clears");
    made.card.reply = Some(Reply::Deny);
    assert!(made.approval().is_some());
    let waits = format!("waits {ONE} Approval");
    assert_eq!(made.card.told, [waits.clone(), format!("answered {ONE}")]);
    made.card.told.clear();
    waiting_approval(&made, ONE, "two", 78);
    runs(&made, 78);
    assert!(made.approval().is_some());
    assert!(made.card.told.is_empty(), "{:?}", made.card.told);
}

#[test]
fn answer_in_the_app_keeps_the_mark_and_the_card_names_no_shell() {
    let mut made = Made::new("in-the-app");
    made.card.reply = Some(Reply::PASS);
    assert_eq!(made.approval(), None);
    assert_eq!(made.card.told, [format!("waits {ONE} Approval")]);
    let codex = made.codex();
    assert_eq!(codex.shown_tool("Bash"), "Command");
    assert_eq!(codex.shown_tool("apply_patch"), "apply_patch");
}
