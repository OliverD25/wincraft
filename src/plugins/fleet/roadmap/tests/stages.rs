//! Reading a roadmap and a goal plan: every shape real files have, and
//! broken ones.

use super::super::forms::board;
use super::super::goal::{self, State};
use super::super::read::LARGEST;
use super::super::stages::{read, Roadmap, Stage, Status};
use super::super::text::{date, fields, plain, tasks_named};
use super::{BARE, PLAIN, TRACKS};

fn ids(roadmap: &Roadmap) -> Vec<String> {
    let track = |track: &super::super::stages::Track| {
        let ids: Vec<&str> = track.stages.iter().map(|stage| &stage.id[..]).collect();
        format!(
            "{}: {}",
            track.name.as_deref().unwrap_or("-"),
            ids.join(" ")
        )
    };
    roadmap.tracks.iter().map(track).collect()
}

fn stage<'a>(roadmap: &'a Roadmap, id: &str) -> &'a Stage {
    roadmap.stages().find(|stage| stage.id == id).expect(id)
}

#[test]
fn one_track_goes_from_the_oldest_finished_stage_to_what_comes() {
    let roadmap = read(PLAIN);
    assert_eq!(ids(&roadmap), ["-: 1 2 3 4 5"]);
    assert_eq!(
        roadmap.board.as_deref(),
        Some("https://claude.ai/artifact/Abc123")
    );
    let updated = date("2026-12-17").map(|(when, _)| when);
    assert_eq!(roadmap.updated, updated);
    let now = stage(&roadmap, "3");
    assert_eq!(now.name, "Booking by phone");
    assert_eq!(now.status, Status::Current);
    let goal = "A person books a bike with a phone, without a call.";
    assert_eq!(now.goal.as_deref(), Some(goal));
    assert_eq!((now.met, now.total), (1, 3));
    let words: Vec<&str> = now.points.iter().map(|point| &point.words[..]).collect();
    assert_eq!(
        words,
        [
            "The page shows the free bikes",
            "The form takes a name and a day and says when a day is full",
            "One real booking arrives (owner task 12)",
        ]
    );
    assert_eq!(now.points[2].tasks, [12]);
    assert_eq!(stage(&roadmap, "4").status, Status::Planned);
    assert_eq!(stage(&roadmap, "5").status, Status::Draft);
    let prices = stage(&roadmap, "2");
    assert_eq!((prices.met, prices.total), (2, 2));
    assert_eq!(prices.points[1].words, "A week costs less");
    assert_eq!(prices.delivered.as_deref(), Some("prices for all bikes."));
    assert_eq!(stage(&roadmap, "1").status, Status::Done);
}

#[test]
fn a_finished_stage_goes_to_the_track_of_its_letters() {
    let roadmap = read(TRACKS);
    assert_eq!(
        ids(&roadmap),
        ["The oven: T0 T1 T2 T3", "The shop: M1 M0 M2"]
    );
    assert_eq!(roadmap.board, None);
    assert_eq!(stage(&roadmap, "M0").status, Status::Dropped);
    let night = stage(&roadmap, "T2");
    assert_eq!(night.status, Status::Current);
    assert_eq!(night.goal.as_deref(), Some("Bread is ready at six."));
    assert_eq!((night.met, night.total), (1, 2));
    let cakes = stage(&roadmap, "T3");
    let said = "built; a taste test is open".to_string();
    assert_eq!(cakes.status, Status::Other(said), "the file's own words");
    assert_eq!(cakes.points[0].words, "a cake is sold");
    let hours = stage(&roadmap, "M1");
    assert_eq!((hours.met, hours.total), (1, 2), "a numbered list");
}

#[test]
fn an_id_alone_is_a_stage_when_one_of_its_kind_has_a_status() {
    let roadmap = read(BARE);
    assert_eq!(ids(&roadmap), ["-: K0 K1 K2 K3"], "Q1 has none");
    let setup = stage(&roadmap, "K0");
    assert_eq!((&setup.name[..], &setup.status), ("Setup", &Status::Done));
    assert_eq!((setup.met, setup.total), (2, 2));
    let paper = stage(&roadmap, "K1");
    assert_eq!((&paper.name[..], paper.total), ("Paper", 1));
    assert_eq!(paper.points[0].words, "The paper is cut.");
    let flight = stage(&roadmap, "K2");
    assert_eq!(flight.status, Status::Current);
    assert_eq!((flight.met, flight.total), (1, 2));
    let tail = stage(&roadmap, "K3");
    assert_eq!(tail.name, "A longer tail");
    let said = "two metres first; more after a test".to_string();
    assert_eq!(tail.status, Status::Other(said));
}

#[test]
fn phases_and_nested_lists_are_read_too() {
    let text = "# Map\n\n## The seasons\n\n### Y1 Seeds (done 2026-09-03)\n\n### Y2 Garden (now, all week)\n\n\
        Goal: more.\n\n- Needs: V2\n- **Done when** (said 2026-09-05) both are true:\n  1. One.\n  2. Two.\n\
        - More comes later.\n\n### Y3 Market (next; V7 is begun)\n\n## Track V: Vegetables\n\n### Open stages\n\n\
        #### V2: Carrots (bed 4)\n\nStatus: **current** since May\nDone when:\n- [ ] All\n\n### Finished stages\n\n\
        #### V1: Beans\n\nStatus: done (2026-08-20)\n\n## Dropped stages\n\n#### V3: Corn\n\nStatus: dropped\n";
    let roadmap = read(text);
    assert_eq!(
        ids(&roadmap),
        ["The seasons: Y1 Y2 Y3", "Vegetables: V1 V2 V3"]
    );
    let build = stage(&roadmap, "Y2");
    assert_eq!((&build.name[..], build.total), ("Garden", 2));
    assert_eq!(build.status, Status::Current);
    assert_eq!(stage(&roadmap, "Y3").status, Status::Planned);
    assert_eq!(stage(&roadmap, "V2").name, "Carrots (bed 4)");
    assert_eq!(stage(&roadmap, "V2").status, Status::Current);
}

#[test]
fn done_when_can_have_a_word_before_its_colon() {
    let text =
        "## Stage 1: A\nStatus: current\n\n- Done when, the first half: a cake is\n  sold.\n\
        - Done when, the rest: the shop\n  is full.\n- Goes on after that.\n";
    let roadmap = read(text);
    let points = &stage(&roadmap, "1").points;
    let words: Vec<&str> = points.iter().map(|point| &point.words[..]).collect();
    let expected = [
        "the first half: a cake is sold.",
        "the rest: the shop is full.",
    ];
    assert_eq!(words, expected);
}

#[test]
fn the_head_line_names_the_stage_of_now_when_no_stage_does() {
    let text =
        "Current stage: 5 'Flowers' (planned today)\n\n## Stage 5: Flowers\nStatus: planned\n\n\
        ## Stage 6: Trees\nStatus: draft\n";
    assert_eq!(stage(&read(text), "5").status, Status::Current);
    let done = text.replace("Status: planned", "Status: done");
    assert_eq!(stage(&read(&done), "5").status, Status::Done);
}

#[test]
fn a_section_of_the_block_can_hold_the_points() {
    let text = "## Stage 1: Tea\n\nStatus: current\n\n### Why\n- it is cold\n\n### Done when\n\n- [x] Hot\n- [ ] Sweet\n\n\
        ### Q2: sugar\n- brown\n\n## Stage 2: Milk\nStatus: draft\n";
    let roadmap = read(text);
    assert_eq!(ids(&roadmap), ["-: 1 2"]);
    let tea = stage(&roadmap, "1");
    assert_eq!((tea.met, tea.total), (1, 2));
}

#[test]
fn done_stages_stand_by_their_days_and_letters() {
    let text = "## Track C: Cakes\n### C9: Now\nStatus: current\n### D7: Guest\nStatus: draft\n\
        ### Finished stages\n### C1: A\nStatus: done (2026-10-01)\n### C2: B\nStatus: done, 2026-10-02\n\
        ## Track D: Dough\n### D5: E\nStatus: draft\n### D6: F\nStatus: draft\n\
        ### Finished stages\n### D1: G\nStatus: done 2026-10-03\n";
    assert_eq!(ids(&read(text)), ["Cakes: C1 C2 C9 D7", "Dough: D1 D5 D6"]);
}

#[test]
fn windows_line_ends_change_nothing() {
    for text in [PLAIN, TRACKS, BARE] {
        let windows = text.replace('\n', "\r\n");
        assert_eq!(read(&windows), read(text));
        assert_eq!(read(&format!("\u{feff}{text}")), read(text));
    }
}

/// Pseudo-random numbers, the same in each run.
fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn a_cut_or_broken_file_never_panics() {
    let plan =
        "# Goal plan G3 'A'\n> **\u{1f7e1} Active** \u{b7} **1 of 2 tasks done**\n> **Goal:** x\n";
    let queue = "## Queue\n### Q1. A\n- State: held by x since 2026-12-01 10:00\n| # | Task | State |\n| Q2 | b | free |\n## Done\n- Q3. c, 2026-12-01\n";
    let all = |text: &str| {
        read(text);
        goal::read(text);
        super::super::queue::read(text);
        super::super::queue::log(text);
    };
    for text in [PLAIN, TRACKS, BARE, plan, queue] {
        let letters: Vec<char> = text.chars().collect();
        for end in 0..letters.len() {
            all(&letters[..end].iter().collect::<String>());
        }
        // The same letters in a wrong order, and other ones among them.
        let mut seed = 0x9e37_79b9_7f4a_7c15;
        for _ in 0..300 {
            let mut mixed = letters.clone();
            for _ in 0..20 {
                let at = random(&mut seed) as usize % mixed.len();
                let to = random(&mut seed) as usize % mixed.len();
                mixed.swap(at, to);
                let odd = char::from_u32(random(&mut seed) as u32 % 0x3000);
                mixed[at] = odd.unwrap_or('#');
            }
            all(&mixed.iter().collect::<String>());
        }
        let bytes: Vec<u8> = (0..20_000).map(|_| random(&mut seed) as u8).collect();
        all(&String::from_utf8_lossy(&bytes));
        let signs = b"#*[]()`|:- \n\t>Q1x.G,2026";
        let bytes = (0..20_000).map(|_| signs[random(&mut seed) as usize % signs.len()]);
        all(&String::from_utf8(bytes.collect()).expect("letters"));
    }
}

#[test]
fn a_huge_file_is_read_in_a_moment_or_not_at_all() {
    let point = "- [ ] a point (task 7) with `code`, **bold** and [a link](x.md) in it\n";
    let count = LARGEST as usize / point.len();
    let text = format!(
        "## Stage 1: A\nStatus: current\nDone when:\n{}",
        point.repeat(count)
    );
    let start = std::time::Instant::now();
    let roadmap = read(&text);
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    let stage = stage(&roadmap, "1");
    assert_eq!((stage.total, stage.points.len()), (count, 100));
    let many: String = (0..400)
        .map(|at| format!("## Stage {at}: A\nStatus: draft\n"))
        .collect();
    assert_eq!(read(&many), Roadmap::default(), "no roadmap has so many");
    let one_line = "- [ ] ".repeat(LARGEST as usize / 6);
    read(&format!("## Stage 1: A\nDone when:\n{one_line}"));
    goal::read(&"[".repeat(200_000));
    plain(&"[a](".repeat(200_000));
}

#[test]
fn only_a_page_of_claude_is_a_board() {
    let same = [
        "https://claude.ai/artifact/a1",
        "https://www.claude.ai/x?y#z",
    ];
    for link in same {
        assert_eq!(board(link).as_deref(), Some(link));
        assert_eq!(board(&format!("[board]({link})")).as_deref(), Some(link));
    }
    assert!(board("https://claude.ai").is_some());
    for odd in [
        "none",
        "",
        "http://claude.ai/a",
        "claude.ai/a",
        "https://claude.ai.example.com/a",
        "https://notclaude.ai/a",
        "https://claude.ai:8443/a",
        "https://me@claude.ai/a",
        "https://claude.ai@example.com/a",
        "https://example.com/claude.ai",
        "https://example.com\\@claude.ai/a",
        "https://.claude.ai/a",
        "https://cl\u{430}ude.ai/a",
        "https:///claude.ai",
        "file:///c:/a",
    ] {
        assert_eq!(board(odd), None, "{odd}");
    }
}

#[test]
fn a_plan_says_its_goal_and_how_far_it_is() {
    let text = "# Goal plan G2 'First bookings'\n\n<!-- > **Paused** -->\n\n\
        > **\u{26d4} Active** \u{b7} **3 of 7 tasks done** \u{b7} `##` 43%\n> **Goal:** ten people book a bike.\n\
        > **Now:** nothing\n\n## Tasks\n\n| | Task | State |\n|---|---|---|\n| \u{2705} | **Q1** a | done |\n\n\
        ## Waits for you\n\n- [12 One real booking](../my-tasks.md) \u{b7} blocks Q4\n- [the plan](x.md)\n- task 9: a word\n";
    let plan = goal::read(text);
    assert_eq!((&plan.id[..], &plan.name[..]), ("G2", "First bookings"));
    assert_eq!(plan.state, Some(State::Active));
    assert_eq!(plan.done, Some((3, 7)));
    assert_eq!(plan.words.as_deref(), Some("ten people book a bike."));
    assert_eq!(plan.waits, [12, 9]);
    let no_count = text.replace("3 of 7 tasks done", "it goes on");
    assert_eq!(goal::read(&no_count).done, Some((1, 1)), "the table's rows");
    let odd = text.replace("3 of 7", "9 of 7");
    assert_ne!(goal::read(&odd).done, Some((9, 7)));
    let rests = text.replace("Active", "Finished 2026-12-01");
    let day = date("2026-12-01").map(|(when, _)| when.day);
    assert_eq!(goal::read(&rests).state, Some(State::Finished(day)));
    assert_eq!(goal::read("# Notes\n\ntext").state, None);
}

#[test]
fn the_roadmaps_own_list_names_the_active_plan() {
    let line = read(PLAIN).goal.expect("the second line");
    assert_eq!(
        (&line.id[..], line.file.as_deref()),
        ("G2", Some("2026-12-01-g2.md"))
    );
    let plan = goal::of_line(&line);
    assert_eq!(
        (&plan.name[..], plan.done),
        ("First bookings", Some((3, 7)))
    );
    assert_eq!(plan.words.as_deref(), Some("ten people book a bike"));
    assert_eq!(read(TRACKS).goal, None);
}

#[test]
fn the_small_helpers() {
    let of = |line: &str| -> Vec<(String, String)> {
        let found = fields(line).into_iter();
        found
            .map(|(name, value)| (name, value.to_string()))
            .collect()
    };
    let field = |name: &str, value: &str| (name.to_string(), value.to_string());
    assert_eq!(of("- Size: S"), [field("size", "S")]);
    assert_eq!(
        of("- **Stage:** 4 'A' \u{b7} **Size:** S \u{b7} **State:** ready"),
        [
            field("stage", "4 'A'"),
            field("size", "S"),
            field("state", "ready")
        ]
    );
    assert!(of("see https://example.com").is_empty());
    assert!(of("a word: b").is_empty());
    let (when, at) = date("on 2026-12-23, 14:05 and").expect("a date");
    assert_eq!((when.minute, at), (Some(845), 3..20));
    for odd in [
        "2026-13-01",
        "12026-12-01",
        "2026-12-011",
        "2026-1-1",
        "-",
        "2026-12",
    ] {
        assert_eq!(date(odd), None, "{odd}");
    }
    assert_eq!(plain("**a** `b` [c](d) * e [f] ~~g~~"), "a b c * e [f] g");
    assert_eq!(
        tasks_named("my-task 12, task Q9, Tasks 3 and task"),
        [12, 3]
    );
}
