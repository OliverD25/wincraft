//! The forms that words of a roadmap have: an id, a status, "Done when:",
//! the board's link. What `stages` puts together.

use super::goal;
use super::stages::{GoalLine, Status};
use super::text::{self, date, item, plain};

/// A point without what proves it: "It works (met 2026-12-04: PR 7)" is "It
/// works".
pub fn without_proof(words: &str) -> String {
    let proof = |after: &str| {
        let after = after.trim_start_matches(['(', ' ']);
        let starts = ["met ", "met:", "proof", "done ", "PR ", "task "];
        starts.iter().any(|start| after.starts_with(start))
            || date(after).is_some_and(|(_, at)| at.start < 12)
    };
    let mut places = words.match_indices(" (");
    let end = places.find(|(at, _)| *at > 0 && proof(&words[at + 1..]));
    end.map_or(words, |(at, _)| &words[..at]).trim().to_string()
}

/// "Done when", also in a list and in bold: what follows its colon.
pub fn done_when(words: &str) -> Option<&str> {
    let words = words.trim_start_matches(['*', '_']);
    let start = words.get(..9)?;
    if !start.eq_ignore_ascii_case("done when") {
        return None;
    }
    let rest = words[9..].trim_start_matches(['*', '_']);
    if !(rest.is_empty() || rest.starts_with([':', ' ', ','])) {
        return None;
    }
    let rest = rest.trim();
    Some(match rest.strip_prefix(':') {
        Some(after) => after.trim_matches(['*', '_', ' ']),
        // "Done when (all three hold):", or words that only go on.
        None if rest.is_empty() || rest.ends_with(':') => "",
        // "Done when, the first half: it works" is a point of its own.
        None => rest.trim_start_matches([',', ' ']),
    })
}

/// "Track 1: Name (main)" as "Name".
pub fn track_name(words: &str) -> Option<String> {
    let words = plain(words);
    let rest = words.strip_prefix("Track ")?;
    let (which, name) = rest.split_once([':', '\u{2014}', '\u{2013}'])?;
    let one = which.trim();
    let name = name.trim().trim_end_matches("(main)").trim();
    (!name.is_empty() && !one.is_empty() && one.len() <= 4).then(|| name.to_string())
}

/// The id a text starts with, "PL5b", and what follows it.
pub fn id(words: &str) -> Option<(&str, &str)> {
    let bytes = words.as_bytes();
    let count =
        |from: usize, is: fn(&u8) -> bool| bytes[from..].iter().take_while(|b| is(b)).count();
    let letters = count(0, u8::is_ascii_uppercase);
    let digits = count(letters, u8::is_ascii_digit);
    if letters > 3 || !(1..=4).contains(&digits) {
        return None;
    }
    let mut end = letters + digits;
    if bytes.get(end).is_some_and(u8::is_ascii_lowercase) {
        end += 1;
    }
    let next = bytes.get(end);
    let ends = next.is_none_or(|b| !b.is_ascii_alphanumeric() && !b".-_/".contains(b));
    let ends = ends || bytes.get(end..end + 2) == Some(&b". "[..]);
    ends.then(|| words.split_at(end))
}

/// The name after an id; whether a colon or a dash stands between them.
pub fn name_of(rest: &str) -> Option<(bool, &str)> {
    let words = rest.trim_start();
    let marks = [':', '.', '\u{2014}', '\u{2013}', '-', '\u{b7}'];
    let gap = words.starts_with(marks);
    let name = words.trim_start_matches(marks).trim();
    (!name.is_empty()).then_some((gap, name))
}

/// The end of a heading that can hold the status: "Name (done 2026-12-10)"
/// or "Name — done 2026-12-10", as the name and those words.
pub fn tail(name: &str) -> Option<(String, String)> {
    let split = |at: usize, said: &str| {
        let before = name[..at]
            .trim()
            .trim_end_matches(['\u{2014}', '\u{2013}', '-']);
        (!before.is_empty()).then(|| (before.trim().to_string(), said.trim().to_string()))
    };
    if let Some(inside) = name.strip_suffix(')') {
        let at = inside.rfind(" (")?;
        return split(at, &inside[at + 2..]);
    }
    let mut dashes = [" \u{2014} ", " \u{2013} ", " - "].into_iter();
    dashes.find_map(|dash| {
        let at = name.rfind(dash)?;
        let said = &name[at + dash.len()..];
        known(said)?;
        split(at, said)
    })
}

/// The status a text starts with, when it is one of the known words.
pub fn known(words: &str) -> Option<Status> {
    let lower = words.to_lowercase();
    let lower = lower.trim_start_matches(|c: char| !c.is_alphanumeric());
    let first: String = lower.chars().take_while(|c| c.is_alphabetic()).collect();
    Some(match first.as_str() {
        "done" | "finished" | "complete" | "completed" => Status::Done,
        "current" | "now" | "active" => Status::Current,
        "planned" | "next" | "approved" => Status::Planned,
        "draft" | "later" | "idea" | "proposed" => Status::Draft,
        "dropped" | "cancelled" | "canceled" | "closed" | "retired" => Status::Dropped,
        _ if lower.starts_with("in progress") || lower.starts_with("in work") => Status::Current,
        _ => return None,
    })
}

/// The start of a status that is none of the known words.
pub fn first_words(words: &str) -> String {
    let end = words.find(['(', '.', ':', ',']).unwrap_or(words.len());
    text::cut(words[..end].trim(), 60)
}

pub fn is_finished(words: &str) -> bool {
    let words = plain(words).to_lowercase();
    words.starts_with("finished") || words.starts_with("dropped") || words.starts_with("done")
}

/// The board's address, when it is a page of claude.ai and nothing else: no
/// user name, no port, no other spelling of the host.
pub fn board(value: &str) -> Option<String> {
    let start = value.to_ascii_lowercase().find("https://")?;
    let end = |c: char| c.is_whitespace() || matches!(c, ')' | '>' | '"' | ',' | '`' | '*');
    let link = value[start..].split(end).next()?;
    let host = link[8..].split(['/', '?', '#']).next()?;
    let own = host.to_ascii_lowercase();
    let is_claude = own == "claude.ai" || own.ends_with(".claude.ai");
    let safe = link.is_ascii() && !link.contains(['\\', '@']);
    let plain_host = own
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b));
    (is_claude && safe && plain_host && !own.starts_with('.')).then(|| link.to_string())
}

/// "1. (yellow mark) **G3 'Photos'** ... [plan](goal-plans/file.md)", or
/// "Last closed: (check mark) G1 'Feeds' ...", when it says the plan's state.
pub fn goal_line(line: &str) -> Option<GoalLine> {
    let line = line.trim();
    let listed = item(line);
    let words = listed.unwrap_or(line).trim_start_matches(['*', '_']);
    let closed = words.strip_prefix("Last closed:");
    let words = match closed {
        Some(rest) => rest.trim_start_matches(['*', '_', ' ']),
        None => listed?,
    };
    let state = goal::state_of_line(words, closed.is_some())?;
    let bare = words.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
    let (id, _) = id(bare)?;
    let file = words.split("](").skip(1).find_map(|rest| {
        let target = rest.split(')').next()?;
        let name = target.rsplit(['/', '\\']).next()?;
        let folder = target.contains("goal-plans/") && name.ends_with(".md");
        folder.then(|| name.to_string())
    });
    Some(GoalLine {
        id: id.to_string(),
        words: words.to_string(),
        file,
        state,
    })
}

/// The ids that "T2 (oven), M1 (shop) and M3" names. A second one counts
/// only where nothing but an end, a bracket, a quote or a colon follows it,
/// so "5: Tea, 2 cups" is stage 5 alone.
pub fn ids(words: &str) -> Vec<String> {
    let start = |words: &str| {
        let words = words.trim_start();
        let bare = words
            .strip_prefix("Stages ")
            .or_else(|| words.strip_prefix("Stage "));
        bare.unwrap_or(words).to_string()
    };
    let words = start(&plain(words));
    let Some((first, _)) = id(&words) else {
        return Vec::new();
    };
    let lettered = |id: &str| id.starts_with(|c: char| c.is_ascii_uppercase());
    let mut all = vec![first.to_string()];
    let outside = outside(&words).replace(" and ", ",");
    for part in outside.split([',', ';', '+', '&', '\u{b7}']).skip(1) {
        let part = start(part);
        let Some((own, rest)) = id(&part) else {
            continue;
        };
        let rest = rest.trim();
        let ends = rest.is_empty() || rest.starts_with(['(', ':']);
        if ends && lettered(own) == lettered(first) && !all.iter().any(|id| id == own) {
            all.push(own.to_string());
        }
    }
    all
}

/// The words with "(" in place of everything in brackets or quotes.
fn outside(words: &str) -> String {
    let mut out = String::new();
    let mut closes: Vec<char> = Vec::new();
    let mut before = ' ';
    for letter in words.chars() {
        let opens = match letter {
            '(' => Some(')'),
            '\u{201c}' => Some('\u{201d}'),
            '\u{ab}' => Some('\u{bb}'),
            // Inside a word it is an apostrophe.
            '\'' | '"' if before.is_whitespace() => Some(letter),
            _ => None,
        };
        if closes.last() == Some(&letter) {
            closes.pop();
        } else if let Some(close) = opens {
            if closes.is_empty() {
                out.push('(');
            }
            closes.push(close);
        } else if closes.is_empty() {
            out.push(letter);
        }
        before = letter;
    }
    out
}
