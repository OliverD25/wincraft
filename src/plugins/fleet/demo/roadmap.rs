//! The invented roadmap of `weather-api`, for the page Roadmap: a goal, two
//! tracks, the agents' queue and what they finished. The page reads it with
//! its normal code.

use std::path::Path;

use crate::core::clock;

pub const PROJECT: &str = "weather-api";

const ROADMAP: &str = "# Roadmap: Weather API

Project: Weather API
Current stage: W4 (the app), A2 (agents)
Board: https://claude.ai/artifact/0000demo0000
Updated: {today}

## Goal plans

1. \u{1f7e1} **G3 'The forecast is on every phone'** \u{b7} 9 of 12 tasks done \u{b7} [plan](goal-plans/g3-phones.md)

# Track 1: The app (main)

## Stage W4: Forecast on the phone

Status: current
Goal: A person sees the week ahead without a computer.
Done when:
- \u{2705} The week shows within two seconds (met: measured on three phones)
- \u{2705} The colours read well in the sun
- The forecast turns with the phone (task 2)
- The page works in the car's browser

## Stage W5: Alerts

Status: draft
Goal: The phone tells you before the rain starts.
Done when:
- An alert comes 30 minutes before the rain
- It can be switched off for the night
- It makes no sound in a meeting

## Stage W6: Maps for boats

Status: draft
Goal: Wind and waves on one map.
Done when:
- The map shows the wind of today

# Track 2: Agents do the daily work

## Stage A2: Changes

Status: current
Goal: An agent changes a limit, with a check.
Done when:
- [x] A dry run says what would change
- [ ] Every change has a line in the log
- [ ] A change can be taken back

## Stage A3: Risky steps ask you

Status: planned
Goal: They wait for your yes.
Done when:
- [ ] A deleted key waits for a yes
- [ ] The list of open questions is on one page
- [ ] A question names what it changes
- [ ] No answer in a day means no

## Stage A4: Night runs

Status: draft

## Finished stages

## Stage W3: Seven days

Status: done, 2026-12-10
Done when:
- \u{2705} Seven days in one answer
- \u{2705} The old address still works
- \u{2705} The answer is under 20 kB

## Stage A1: Reads

Status: done, 2026-12-08
Done when:
- [x] An agent reads every page
- [x] The answers are JSON
- [x] A test compares both

## Stage W2: Towns

Status: done, 2026-12-01
Done when:
- \u{2705} A town is found by its name
- \u{2705} And by its postcode
- \u{2705} Small typing mistakes do not matter
- \u{2705} The last five towns are kept
- \u{2705} A town can be a favorite

## Stage W1: First forecast

Status: done, 2026-11-20
Done when:
- \u{2705} One town shows its weather
- \u{2705} It is new every hour
- \u{2705} A wrong town says so
- \u{2705} The page works on a slow line
";

const HISTORY: &str = "# Roadmap history: Weather API

## v4 \u{2014} 2026-12-12

## v3 \u{2014} 2026-12-01
";

const GOAL: &str = "# Goal plan G3 'The forecast is on every phone'

> **\u{1f7e1} Active** \u{b7} **9 of 12 tasks done**
> **Goal:** The week ahead is on the phone, it turns with it, and it works in the car.

## Waits for you

- [2 Test the forecast on the phone](../my-tasks.md) \u{b7} blocks Q15
";

const QUEUE: &str = "# Agents tasks queue: Weather API

Updated {today} \u{b7} roadmap v4

## Queue

### Q12. The week turns with the phone
- Stage: W4 'Forecast on the phone'
- State: held by Weather app since {since}
- Size: M

### Q13. The log of every change
- Stage: A2 'Changes'
- State: held by Agent door since {later}
- Size: S

### Q14. Larger letters for the week
- Stage: W4 'Forecast on the phone'
- State: ready
- Size: S

### Q15. The page in the car's browser
- Stage: W4 'Forecast on the phone'
- State: waits: my-task 2
- Size: M

### Q16. Take a change back
- Stage: A2 'Changes'
- State: ready
- Size: S

### Q17. A line of text for each day
- Stage: W4 'Forecast on the phone'
- State: ready
- Size: S

### Q18. Fewer requests in the night
- Stage: none (small fix)
- State: ready
- Size: S

### Q19. The colours of the wind
- Stage: W4 'Forecast on the phone'
- State: ready
- Size: M

### Q20. One place for the limits
- Stage: A2 'Changes'
- State: ready
- Size: S
";

const LOG: &str = "# Agents tasks log: Weather API

### Q9. The test compares both answers \u{b7} done {before} 09:12
- Result: merged

### Q10. The week in the dark theme \u{b7} done {yesterday} 16:40
- Result: merged

### Q11. A dry run for limits \u{b7} done {today} 08:05
- Result: merged
";

/// The files by their names in `docs`, with the dates of `now`.
fn files(now: u64) -> [(String, String); 5] {
    const MINUTE: u64 = 60_000;
    let at = |back: u64| {
        let then = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now - back * MINUTE);
        clock::local_iso(then)
    };
    let day = |days: u64| at(days * 24 * 60)[..10].to_string();
    let minute = |back: u64| at(back)[..16].replace('T', " ");
    let filled = |text: &str| {
        text.replace("{today}", &day(0))
            .replace("{yesterday}", &day(1))
            .replace("{before}", &day(3))
            .replace("{since}", &minute(40))
            .replace("{later}", &minute(12))
    };
    let log = format!("agents-tasks-log\\{}.md", &day(0)[..7]);
    [
        ("roadmap.md".into(), filled(ROADMAP)),
        ("roadmap-history.md".into(), HISTORY.into()),
        ("goal-plans\\g3-phones.md".into(), GOAL.into()),
        ("agents-tasks-queue.md".into(), filled(QUEUE)),
        (log, filled(LOG)),
    ]
}

/// Writes the files into a project's folder when it has no roadmap yet.
pub fn write(project: &Path) {
    let docs = project.join("docs");
    if docs.join("roadmap.md").is_file() {
        return;
    }
    // The roadmap comes last: with it the page shows.
    for (name, text) in files(clock::now_ms()).into_iter().rev() {
        let file = docs.join(name);
        let folder = file.parent().unwrap_or(&docs);
        if std::fs::create_dir_all(folder).is_ok() {
            let _ = std::fs::write(&file, text);
        }
    }
}

/// The same read as the page reads it, with no file: the folder of the
/// project's chats, and what the page is made of.
#[cfg(test)]
pub fn loaded(now: u64) -> (String, super::super::roadmap::read::Loaded) {
    use super::super::roadmap::read::{Loaded, Texts};
    let folder = format!("C:\\code\\{PROJECT}");
    let [roadmap, _, goal, queue, log] = files(now).map(|(_, text)| text);
    let texts = Texts {
        roadmap: &roadmap,
        version: Some(4),
        goal: Some(&goal),
        queue: Some(&queue),
        log: Some(&log),
    };
    let modified = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);
    let loaded = Loaded::of(Path::new(&folder), &texts, modified);
    (folder, loaded)
}
