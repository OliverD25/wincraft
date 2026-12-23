//! What the project's files have in common: lines outside code blocks and
//! comments, headings, list items, "Name: value" fields, dates, and words
//! without their markdown. Pure, and safe on any text.

use deck_engine::time::day_number;

/// Longer words are cut: nothing on the page shows more.
const LONGEST: usize = 600;

/// The lines that are read, each with its number from 1. Code blocks and
/// comments are left out: the template of a roadmap has stages in both.
pub fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut fence: Option<(char, usize)> = None;
    let mut comment = false;
    let text = text.trim_start_matches('\u{feff}');
    text.lines().enumerate().filter_map(move |(at, line)| {
        let trimmed = line.trim();
        if comment {
            comment = !line.contains("-->");
            return None;
        }
        if let Some((mark, long)) = fence {
            let same = trimmed.chars().take_while(|c| *c == mark).count();
            if same >= long && same == trimmed.chars().count() {
                fence = None;
            }
            return None;
        }
        if let Some(mark) = trimmed.chars().next().filter(|c| matches!(c, '`' | '~')) {
            let long = trimmed.chars().take_while(|c| *c == mark).count();
            if long >= 3 && !(mark == '`' && trimmed[long..].contains('`')) {
                fence = Some((mark, long));
                return None;
            }
        }
        if let Some((before, after)) = line.split_once("<!--") {
            comment = !after.contains("-->");
            if before.trim().is_empty() {
                return None;
            }
        }
        Some((at + 1, line))
    })
}

/// "## Words" as its level and its words.
pub fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    let rest = &line[level..];
    ((1..=6).contains(&level) && rest.starts_with([' ', '\t'])).then(|| (level, rest.trim()))
}

/// How far a line is moved to the right.
pub fn indent(line: &str) -> usize {
    let mut far = 0;
    for letter in line.chars() {
        match letter {
            ' ' => far += 1,
            '\t' => far += 4,
            _ => break,
        }
    }
    far
}

/// The words of a list item: "- a", "* a", "+ a", "1. a" or "1) a".
pub fn item(trimmed: &str) -> Option<&str> {
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    let rest = if digits == 0 {
        trimmed.strip_prefix(['-', '*', '+'])?
    } else if digits < 4 {
        trimmed[digits..].strip_prefix(['.', ')'])?
    } else {
        return None;
    };
    (rest.is_empty() || rest.starts_with([' ', '\t'])).then(|| rest.trim_start())
}

/// Words without bold marks, code marks and links, on one line.
pub fn plain(words: &str) -> String {
    let mut out = String::new();
    let mut rest = words.trim();
    while let Some(at) = rest.find(['*', '`', '[', '~']) {
        if out.len() + at > LONGEST {
            break;
        }
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix("**").or_else(|| rest.strip_prefix("~~")) {
            rest = after;
        } else if let Some(after) = rest.strip_prefix('`') {
            rest = after;
        } else if let Some((named, after)) = link(rest) {
            out.extend(named.chars().filter(|c| !matches!(c, '*' | '`')));
            rest = after;
        } else {
            let first = rest.chars().next().map_or(1, char::len_utf8);
            out.push_str(&rest[..first]);
            rest = &rest[first..];
        }
    }
    out.push_str(rest);
    cut(out.trim(), LONGEST)
}

/// "[words](address) rest" as its words and the rest.
fn link(rest: &str) -> Option<(&str, &str)> {
    let near = |text: &str| -> usize {
        let mut end = text.len().min(LONGEST);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        end
    };
    let inside = rest.strip_prefix('[')?;
    let end = inside[..near(inside)].find(']')?;
    let address = inside[end + 1..].strip_prefix('(')?;
    let close = address[..near(address)].find(')')?;
    Some((&inside[..end], &address[close + 1..]))
}

/// At most `most` bytes, whole letters, with a sign that it was cut.
pub fn cut(words: &str, most: usize) -> String {
    if words.len() <= most {
        return words.to_string();
    }
    let mut end = most;
    while !words.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\u{2026}", words[..end].trim_end())
}

/// The "Name: value" fields of a line, also "**Stage:** 4 \u{b7} **Size:** S".
pub fn fields(line: &str) -> Vec<(String, &str)> {
    let trimmed = line.trim();
    let words = item(trimmed).unwrap_or(trimmed);
    if words.starts_with("**") {
        let mut found = bold_fields(words);
        if found.is_empty() {
            found.extend(one_field(words));
        }
        return found;
    }
    one_field(words).into_iter().collect()
}

fn one_field(words: &str) -> Option<(String, &str)> {
    let (name, value) = words.split_once(':')?;
    let name = name.trim_matches(['*', '_', ' ']);
    let value = value.trim_start_matches("**");
    let is_name = name.len() <= 40
        && name.chars().next().is_some_and(char::is_uppercase)
        && name.split(' ').count() <= 4
        && !name.contains(['`', '[', '(', '.', ',', '/'])
        && (value.is_empty() || value.starts_with([' ', '\t']));
    is_name.then(|| (name.to_lowercase(), value.trim()))
}

fn bold_fields(words: &str) -> Vec<(String, &str)> {
    let mut found: Vec<(String, &str)> = Vec::new();
    let mut rest = words;
    while let Some(from) = rest.strip_prefix("**") {
        let Some((name, after)) = from.split_once(":**") else {
            break;
        };
        if name.contains("**") || name.len() > 40 {
            break;
        }
        // The value ends where the next bold name begins.
        let next = after.match_indices("**").find(|(at, _)| {
            let named = &after[at + 2..];
            let end = named.find("**");
            end.is_some_and(|end| end > 1 && named[..end].ends_with(':'))
        });
        let end = next.map_or(after.len(), |(at, _)| at);
        let value = after[..end].trim_matches([' ', '\u{b7}', '\t']);
        found.push((name.trim().to_lowercase(), value));
        rest = &after[end..];
    }
    found
}

/// A day, as a number that grows by one a day, and the minute in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct When {
    pub day: i32,
    pub minute: Option<u16>,
}

/// The first "2026-12-23" of a text with the "14:10" after it, and where
/// it stands.
pub fn date(words: &str) -> Option<(When, std::ops::Range<usize>)> {
    let bytes = words.as_bytes();
    let number = |from: usize, long: usize| -> Option<u32> {
        let digits = bytes.get(from..from + long)?;
        let all = digits.iter().all(u8::is_ascii_digit);
        all.then(|| digits.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
    };
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    let mut from = 0;
    loop {
        let dash = from + bytes.get(from..)?.iter().position(|b| *b == b'-')?;
        from = dash + 1;
        let Some(start) = dash.checked_sub(4) else {
            continue;
        };
        if start > 0 && digit(start - 1) || bytes.get(dash + 3) != Some(&b'-') || digit(dash + 6) {
            continue;
        }
        let read = (number(start, 4), number(dash + 1, 2), number(dash + 4, 2));
        let (Some(year), Some(month @ 1..=12), Some(day @ 1..=31)) = read else {
            continue;
        };
        let end = dash + 6;
        let gap = bytes[end..]
            .iter()
            .take_while(|b| b", ".contains(b))
            .count();
        let clock = end + gap;
        let time = match (number(clock, 2), bytes.get(clock + 2), number(clock + 3, 2)) {
            (Some(hour @ 0..=23), Some(b':'), Some(minute @ 0..=59)) if gap > 0 => {
                Some((hour * 60 + minute) as u16)
            }
            _ => None,
        };
        let when = When {
            day: day_number(year as i32, month, day),
            minute: time,
        };
        let end = if time.is_some() { clock + 5 } else { end };
        return Some((when, start..end));
    }
}

/// A mark at the start of a point or a row: whether it says "done", and
/// the words after it. None when there is no mark.
pub fn mark(words: &str) -> Option<(bool, &str)> {
    const DONE: [&str; 6] = ["[x]", "[X]", "\u{2705}", "\u{2714}", "\u{2611}", "\u{2713}"];
    const OPEN: [&str; 12] = [
        "[ ]",
        "[]",
        "\u{2b1c}",
        "\u{2610}",
        "\u{274c}",
        "\u{2716}",
        "\u{26d4}",
        "\u{23f3}",
        "\u{23f8}",
        "\u{1f7e1}",
        "\u{1f7e0}",
        "\u{1f534}",
    ];
    let of = |marks: &[&str]| {
        let mut all = marks.iter();
        all.find_map(|mark| words.strip_prefix(mark))
    };
    let (done, rest) = of(&DONE)
        .map(|rest| (true, rest))
        .or_else(|| of(&OPEN).map(|rest| (false, rest)))?;
    Some((done, rest.trim_start_matches(['\u{fe0f}', ' ', '\t'])))
}

/// The number in "task 12" or "my-task 12", when it is the user's.
pub fn tasks_named(words: &str) -> Vec<u32> {
    let lower = words.to_lowercase();
    let mut found = Vec::new();
    for (at, _) in lower.match_indices("task") {
        let rest = lower[at + 4..].trim_start_matches(['s', ' ', '#', '\u{a0}']);
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if let Ok(number) = rest[..digits].parse() {
            if !found.contains(&number) {
                found.push(number);
            }
        }
    }
    found
}
