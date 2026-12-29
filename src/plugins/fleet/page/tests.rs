//! What the page says and when it reads, without the window.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::SystemTime;

use deck_engine::agent::session::{Day, Step, StepState, Stretch};
use deck_engine::agent::tokens::{ChatUse, Snapshot, Span, Tokens as Used};

use super::view::{build, done, Activity, Context, Piece, Plan, Used as Spent};
use super::*;
use crate::core::app::app;
use crate::core::{claude_usage, clock};
use crate::plugins::fleet::model::Fill;
use crate::plugins::fleet::stats::split::Hue;
use crate::plugins::fleet::tasks::parse::Task;
use crate::plugins::fleet::tasks::read::Project;
use crate::plugins::fleet::tasks::TasksUi;

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;

/// A Tuesday at 15:40 local time, wherever the test runs.
fn now() -> u64 {
    let noon = 1_797_940_800_000;
    let time = clock::local(noon / 1000).expect("local time");
    let minutes = i64::from(time.hour) * 60 + i64::from(time.minute);
    (noon + (15 * 60 + 40 - minutes) * MINUTE as i64) as u64
}

pub(super) fn chat(folder: &str) -> Chat {
    Chat {
        away: None,
        server: None,
        id: "agent:demo:one".into(),
        title: "One".into(),
        folder: Some(folder.into()),
        branch: Some("main".into()),
        model: Some("claude-opus-4-7".into()),
        parent: None,
        created: now() - 40 * 24 * HOUR,
        mark: Mark::AsksYou,
        since: Some(now() - 4 * MINUTE),
        jobs: 0,
        window: None,
        text: Some("Which one?".into()),
        full: Some("Which one of the two?".into()),
        fork: None,
        terminal: None,
        news: false,
        job_on: None,
        focused_at: None,
        context: Some(Fill {
            tokens: 318_000,
            limit: 500_000,
            compactions: 1,
        }),
    }
}

fn task(number: u32, ready: bool, state: &str) -> Task {
    Task {
        raw: String::new(),
        number,
        title: format!("Task {number}"),
        kind: Some("test".into()),
        state: Some(state.into()),
        added: None,
        ready,
        line: number as usize * 10,
        text: String::new(),
    }
}

fn project(path: &str, tasks: Vec<Task>) -> Project {
    let path = PathBuf::from(path);
    Project {
        checked: None,
        name: path.file_name().unwrap().to_string_lossy().into_owned(),
        file: path.join("docs\\my-tasks.md"),
        path,
        modified: SystemTime::now(),
        tasks: Arc::new(tasks),
        chat: None,
        chat_at: 0,
        files: Arc::default(),
        gone: Arc::default(),
    }
}

struct Page {
    chat: Chat,
    knows: bool,
    stats: Option<SessionStats>,
    usage: Option<Snapshot>,
    tasks: TasksUi,
}

impl Page {
    fn new() -> Self {
        Page {
            chat: chat(r"E:\code\shop"),
            knows: true,
            stats: Some(SessionStats::default()),
            usage: Some(Snapshot::default()),
            tasks: TasksUi::default(),
        }
    }

    fn view(&mut self) -> View {
        let of = [("s1", "agent:demo:one"), ("s2", "agent:demo:one")];
        let chat_of = of.map(|(s, c)| (s.to_string(), c.to_string())).into();
        let given = Given {
            chat: &self.chat,
            knows: self.knows,
            stats: self.stats.clone().map(Arc::new),
            usage: self.usage.clone().map(Arc::new),
            chat_of: &chat_of,
            now: now(),
            desk: None,
        };
        build(&given, &mut self.tasks, &Engine::new(Vec::new()))
    }
}

fn about(view: &View, label: &str) -> Option<String> {
    let mut rows = view.about.iter();
    rows.find(|(l, _)| *l == label).map(|(_, v)| v.clone())
}

#[test]
fn the_state_the_question_and_the_context_come_from_the_list() {
    let view = Page::new().view();
    assert_eq!(view.state, "Asks you \u{b7} 4 min");
    assert!(view.asks);
    assert_eq!(view.text.as_deref(), Some("Which one of the two?"));
    let Context::Known { left, .. } = &view.context else {
        panic!("the list knows the context");
    };
    assert_eq!(left, "182k left before it compacts \u{b7} compacted 1 time");
    assert_eq!(about(&view, words::PROJECT).as_deref(), Some("shop"));
    assert_eq!(about(&view, words::BRANCH).as_deref(), Some("main"));
    assert_eq!(view.branch.as_deref(), Some("main"));
    assert_eq!(about(&view, words::MESSAGES).as_deref(), Some("0 today"));
}

#[test]
fn every_block_has_words_when_nothing_is_known() {
    let mut page = Page::new();
    page.chat.context = None;
    // The agent tells, but the chat's file is not on this PC.
    let missing = SessionStats {
        missing: true,
        ..SessionStats::default()
    };
    for (knows, stats) in [(false, None), (true, Some(missing))] {
        page.knows = knows;
        page.stats = stats;
        let view = page.view();
        assert_eq!(view.plan, Plan::Words(words::NOT_KNOWN));
        assert_eq!(view.context, Context::Words(words::NOT_KNOWN));
        assert_eq!(view.used, Spent::NotKnown);
        assert_eq!(view.activity, Activity::Words(words::NOT_KNOWN));
        assert!(view.week.is_none());
        assert_eq!(about(&view, words::MESSAGES), None);
    }
}

#[test]
fn while_the_file_is_read_the_known_numbers_show() {
    let mut page = Page::new();
    page.usage = Some(usage());
    for stats in [
        None,
        Some(SessionStats {
            counting: true,
            ..SessionStats::default()
        }),
    ] {
        page.stats = stats;
        let view = page.view();
        assert_eq!(view.plan, Plan::Words(words::READING));
        assert_eq!(
            view.activity,
            Activity::Words(app().list_label(words::FIRST_READ))
        );
        assert!(view.week.is_none());
        let Spent::Known { rows, .. } = &view.used else {
            panic!("today and 7 days are known");
        };
        assert_eq!(rows[0].1, "2.1M \u{b7} about $2");
        assert_eq!(rows[1].1, "9.4M \u{b7} about $8");
        assert_eq!(rows[2].1, "counting\u{2026}");
    }
    page.usage = None;
    let Spent::Known { rows, .. } = page.view().used else {
        panic!("the rows show while everything is counted");
    };
    assert!(rows.iter().all(|(_, words)| words == words::COUNTING));
}

/// Two sessions of the chat and one of another chat.
fn usage() -> Snapshot {
    let used = |session: &str, tokens: u64, weight: f64| ChatUse {
        session: session.into(),
        tokens: Used {
            output: tokens,
            ..Used::default()
        },
        weight,
        models: vec![("claude-opus-4-7".into(), weight)],
        ..ChatUse::default()
    };
    Snapshot {
        today_span: Span {
            chats: vec![used("s1", 2_100_000, 1.6), used("other", 9, 900.0)],
            ..Span::default()
        },
        week: Span {
            chats: vec![used("s1", 9_000_000, 7.0), used("s2", 400_000, 1.2)],
            ..Span::default()
        },
        ..Snapshot::default()
    }
}

#[test]
fn numbers_the_list_counted_show_for_an_agent_with_no_reader() {
    let mut page = Page::new();
    page.knows = false;
    page.stats = None;
    page.usage = Some(usage());
    let Spent::Known { rows, models, .. } = page.view().used else {
        panic!("7 days are known");
    };
    assert_eq!(rows[2].1, "not known");
    assert_eq!(models.len(), 1);
}

#[test]
fn the_versions_of_a_model_are_one_piece() {
    let mut page = Page::new();
    page.stats = Some(SessionStats {
        all_time: Used {
            read: 1_240_000_000,
            ..Used::default()
        },
        all_time_cost: 1_083.0,
        models: vec![
            ("sonnet-4-6".into(), 140.0),
            ("opus-5-6".into(), 500.0),
            ("opus-4-7".into(), 320.0),
            ("haiku-4-5".into(), 40.0),
        ],
        subagents_cost: 249.0,
        ..SessionStats::default()
    });
    let Spent::Known {
        rows,
        models,
        subagents,
        ..
    } = page.view().used
    else {
        panic!("all is known");
    };
    assert_eq!(rows[2].1, "1.24B \u{b7} about $1,080");
    let shown: Vec<(&str, Hue)> = models.iter().map(|m| (m.words.as_str(), m.hue)).collect();
    assert_eq!(
        shown,
        [
            ("Opus 82%", Hue::Accent),
            ("Sonnet 14%", Hue::Success),
            ("Haiku 4%", Hue::Warning)
        ]
    );
    assert_eq!(subagents.as_deref(), Some("Subagents 23%"));
}

#[test]
fn the_plan_counts_what_is_done() {
    let mut page = Page::new();
    assert_eq!(page.view().plan, Plan::Words(words::NO_PLAN));
    let step = |state| Step {
        text: "A step".into(),
        state,
    };
    let steps = vec![
        step(StepState::Done),
        step(StepState::Now),
        step(StepState::Next),
    ];
    assert_eq!(done(&steps), 1);
    page.stats = Some(SessionStats {
        // The plan can be there before the sums are.
        counting: true,
        plan: Some(steps.clone()),
        ..SessionStats::default()
    });
    assert_eq!(page.view().plan, Plan::Steps(steps));
}

#[test]
fn today_starts_with_the_first_work_and_the_week_at_eight() {
    let today = claude_usage::local_slot(now()).0;
    let at =
        |hour: u64, minute: u64| now() - 15 * HOUR - 40 * MINUTE + hour * HOUR + minute * MINUTE;
    let stretch = |from, to, worked| Stretch {
        from_ms: from,
        to_ms: to,
        worked,
    };
    let day = Day {
        day: today,
        worked_ms: 4 * HOUR,
        waited_ms: HOUR,
        stretches: vec![
            stretch(at(9, 40), at(13, 40), true),
            stretch(at(14, 40), at(15, 40), false),
        ],
    };
    let empty = Day {
        day: today - 1,
        ..Day::default()
    };
    let mut page = Page::new();
    page.stats = Some(SessionStats {
        days: vec![empty.clone(), day.clone()],
        answer_ms: Some(20 * MINUTE),
        ..SessionStats::default()
    });
    let view = page.view();
    let Activity::Today {
        pieces,
        from,
        to,
        worked,
        waited,
        idle,
        answers,
    } = &view.activity
    else {
        panic!("there was work today");
    };
    assert_eq!((from.as_str(), to.as_str()), ("09:40", "15:40"));
    assert_eq!(pieces[0].from, 0.0);
    assert_eq!(pieces[1].to, 1.0);
    assert_eq!(worked, "Worked 4 h 00 min");
    assert_eq!(waited, "Waited for you 1 h 00 min");
    assert_eq!(idle, "Idle 1 h 00 min");
    assert_eq!(answers.as_deref(), Some("after 20 min, usually"));
    let week = view.week.expect("the days");
    assert_eq!(week.total, "4 h 00 min");
    assert_eq!(week.hours, ["08:00", "16:00", "24:00"]);
    assert_eq!(week.days[0].2, "0 min");
    let (name, line, time) = &week.days[1];
    assert_eq!((name.as_str(), time.as_str()), ("Today", "4 h 00 min"));
    let first = Piece {
        from: 100.0 / 960.0,
        to: 340.0 / 960.0,
        worked: true,
    };
    assert_eq!(line[0], first);

    let mut early = day;
    early.stretches[0].from_ms = at(5, 10);
    page.stats = Some(SessionStats {
        days: vec![early],
        ..SessionStats::default()
    });
    let week = page.view().week.expect("the days");
    assert_eq!(week.hours, ["04:00", "14:00", "24:00"], "an early start");

    page.stats = Some(SessionStats {
        days: vec![empty],
        ..SessionStats::default()
    });
    assert_eq!(
        page.view().activity,
        Activity::Words(words::NO_ACTIVITY),
        "nothing today"
    );
}

#[test]
fn ready_tasks_come_first_and_hidden_ones_stay_away() {
    let mut page = Page::new();
    let reading = page.view().tasks;
    assert!(reading.reading && reading.rows.is_empty());
    let hidden = task(4, true, "Ready");
    let tasks = vec![
        task(1, false, "Wait: until 15 Feb"),
        task(2, true, "Ready"),
        task(3, false, "Waiting"),
        hidden.clone(),
        task(5, true, "Ready"),
    ];
    let shop = project(r"E:\code\shop", tasks);
    page.tasks.hidden.hide_task(&shop.path, &hidden);
    page.tasks.set_projects(vec![shop]);
    let tasks = page.view().tasks;
    let rows: Vec<(u32, &str)> = tasks
        .rows
        .iter()
        .map(|t| (t.number, t.side.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            (2, "test"),
            (5, "test"),
            (1, "until 15 Feb"),
            (3, "waiting")
        ]
    );
    assert_eq!(tasks.project, "shop");
    assert_eq!(words::split(&tasks.rows), "2 ready \u{b7} 2 waiting");
    page.chat.folder = Some(r"E:\code\other".into());
    let none = page.view().tasks;
    assert!(!none.reading && none.rows.is_empty() && none.path.is_none());
    assert_eq!(none.project, "other");
}

#[test]
fn a_task_has_its_time_and_the_totals_count_every_task_that_is_not_hidden() {
    let timed = |number: u32, ready: bool, title: &str| Task {
        title: title.to_string(),
        ..task(number, ready, if ready { "Ready" } else { "Wait: a day" })
    };
    let hidden = timed(8, true, "Hidden (about 50 minutes)");
    let mut tasks: Vec<_> = (1..=6)
        .map(|number| timed(number, true, "Try it (about 5 minutes)"))
        .collect();
    tasks.push(timed(7, false, "Ask (the second time)"));
    tasks.push(hidden.clone());
    let shop = project(r"E:\code\shop", tasks);
    let mut page = Page::new();
    page.tasks.hidden.hide_task(&shop.path, &hidden);
    page.tasks.set_projects(vec![shop]);
    let tasks = page.view().tasks;
    assert_eq!(tasks.rows[0].words, "1. Try it");
    assert_eq!(tasks.rows[0].minutes, Some(5));
    assert_eq!(tasks.rows[6].words, "7. Ask (the second time)");
    assert_eq!(tasks.rows[6].minutes, None);
    assert_eq!(
        words::tasks(&tasks.project, &tasks.rows),
        "Your tasks in shop \u{b7} 7 tasks, about 30 min"
    );
    assert_eq!(
        words::split(&tasks.rows),
        "6 ready, about 30 min \u{b7} 1 waiting \u{b7} 1 without a time"
    );
}

#[test]
fn a_chat_in_a_subfolder_or_a_worktree_has_its_projects_tasks() {
    let mut tasks = TasksUi::default();
    tasks.set_projects(vec![
        project(r"E:\code\shop", Vec::new()),
        project(r"E:\code\shop\tools", Vec::new()),
    ]);
    let homes = [(
        r"e:\code\wt-shop".to_string(),
        PathBuf::from(r"E:\code\shop"),
    )];
    tasks.set_homes(Arc::new(homes.into()));
    let name = |folder: &str| tasks.project_of(folder).map(|p| p.name.clone());
    assert_eq!(name(r"E:\code\shop").as_deref(), Some("shop"));
    assert_eq!(name(r"E:/Code/Shop/web/").as_deref(), Some("shop"));
    assert_eq!(name(r"E:\code\shop\tools\x").as_deref(), Some("tools"));
    assert_eq!(name(r"E:\code\wt-shop").as_deref(), Some("shop"));
    assert_eq!(name(r"E:\code\shopping"), None);
}

#[test]
fn all_tasks_show_where_there_is_room_else_five() {
    assert_eq!(work::fits(8, Some(300.0), 40.0), 8);
    assert_eq!(work::fits(8, Some(270.0), 40.0), 5);
    assert_eq!(work::fits(8, None, 40.0), 5, "one column that scrolls");
    assert_eq!(work::fits(4, None, 40.0), 4);
    assert_eq!(work::fits(5, Some(-20.0), 40.0), 5);
}

/// Notes what was looked at, and answers once told to.
#[derive(Default)]
struct Reader {
    looked: Mutex<Vec<String>>,
    answer: Mutex<Option<Arc<SessionStats>>>,
}

impl SessionBook for Reader {
    fn look(&self, session: &str) {
        self.looked.lock().unwrap().push(session.to_string());
    }

    fn latest(&self, _session: &str) -> Option<Arc<SessionStats>> {
        self.answer.lock().unwrap().clone()
    }
}

#[test]
fn a_pick_is_read_once_it_rested() {
    let reader = Arc::new(Reader::default());
    let mut page = PageUi {
        book: Some(Book {
            agent: "demo".into(),
            sessions: Some(reader.clone()),
        }),
        ..PageUi::default()
    };
    let engine = Engine::new(Vec::new());
    let looked = || reader.looked.lock().unwrap().clone();
    // An arrow key held down: each chat for less than the rest.
    for (at, id) in ["agent:demo:a", "agent:demo:b", "agent:demo:c"]
        .iter()
        .enumerate()
    {
        let at = at as f64 * 0.05;
        page.follow(Some(&Pick::Chat(id.to_string())), None, at);
        let (knows, again) = page.read(&(*id).into(), &engine, at);
        assert!(knows);
        assert!(again.is_some_and(|again| again <= Duration::from_millis(150)));
    }
    assert!(looked().is_empty());
    let c = ChatId::from("agent:demo:c");
    let (_, again) = page.read(&c, &engine, 0.3);
    assert_eq!(looked(), ["c"]);
    assert_eq!(again, Some(COUNTING_EVERY), "nothing was read yet");
    let counting = SessionStats {
        counting: true,
        ..SessionStats::default()
    };
    *reader.answer.lock().unwrap() = Some(Arc::new(counting));
    assert_eq!(page.read(&c, &engine, 0.8).1, Some(COUNTING_EVERY));
    *reader.answer.lock().unwrap() = Some(Arc::new(SessionStats::default()));
    assert_eq!(page.read(&c, &engine, 1.3).1, None, "no busy loop");
    assert_eq!(looked(), ["c"; 3], "a page that stays open goes on looking");
    // The same pick again, or a group, changes nothing.
    page.follow(Some(&Pick::Chat("agent:demo:c".into())), None, 2.0);
    page.follow(Some(&Pick::Group("g".into())), None, 2.0);
    assert!(page.stats.is_some());
    page.let_go();
    assert!(page.book.is_none(), "nothing is read for a hidden page");
}
