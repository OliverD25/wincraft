//! A task's lines as items: a step, a bullet, a paragraph, a fenced block,
//! the fold. Wrapped and indented lines belong to the item above them, as
//! in markdown.

use super::inline;

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Box {
        ticked: bool,
    },
    /// "1. ..." with no box; its number stays in the text.
    Number,
    Bullet,
    Para,
    /// A line that is a heading by itself.
    Title,
    Fence,
    /// `<details>`, with the items in it.
    Fold(Vec<Item>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Part {
    /// Its lines joined by spaces; a line break starts a bullet inside it.
    Text(String),
    Fence(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: Kind,
    /// The line it starts on in the file, from 1, and that line as written.
    pub line: usize,
    pub first_line: String,
    pub parts: Vec<Part>,
    /// How many lines of text it has.
    pub rows: usize,
    indent: usize,
}

impl Item {
    fn new(kind: Kind, line: usize, first_line: &str, text: &str) -> Self {
        Item {
            kind,
            line,
            first_line: first_line.to_string(),
            parts: vec![Part::Text(text.trim().to_string())],
            rows: 1,
            indent: indent(first_line),
        }
    }

    /// Its first text, "" when it starts with a fenced block.
    pub fn text(&self) -> &str {
        match self.parts.first() {
            Some(Part::Text(text)) => text,
            _ => "",
        }
    }

    fn is_list(&self) -> bool {
        matches!(self.kind, Kind::Box { .. } | Kind::Number | Kind::Bullet)
    }

    fn holds(&self, indent: usize) -> bool {
        self.is_list() && indent >= self.indent + 2
    }

    fn add(&mut self, between: &str, text: &str) {
        self.rows += 1;
        match self.parts.last_mut() {
            Some(Part::Text(all)) => {
                all.push_str(between);
                all.push_str(text);
            }
            _ => self.parts.push(Part::Text(text.to_string())),
        }
    }
}

/// `first`: the number of the first line in the file, from 1.
pub fn items(lines: &[&str], first: usize) -> Vec<Item> {
    let mut found: Vec<Item> = Vec::new();
    // Whether the last item can still take lines.
    let mut open = false;
    let mut blank = false;
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        let number = first + at;
        let text = line.trim();
        at += 1;
        if text.is_empty() {
            blank = true;
            continue;
        }
        let after_blank = std::mem::take(&mut blank);
        if let Some(fence) = fence_of(text) {
            let end = lines[at..].iter().position(|line| closes(line, fence));
            let end = end.map_or(lines.len(), |more| at + more);
            let depth = indent(line);
            let inside: Vec<&str> = lines[at..end].iter().map(|l| outdent(l, depth)).collect();
            let block = Part::Fence(inside.join("\n"));
            at = (end + 1).min(lines.len());
            match found.last_mut().filter(|item| open && item.holds(depth)) {
                Some(item) => item.parts.push(block),
                None => {
                    let mut item = Item::new(Kind::Fence, number, line, "");
                    item.parts = vec![block];
                    found.push(item);
                    open = false;
                }
            }
            continue;
        }
        if text.starts_with("<details") {
            let end = lines[at..].iter().position(|l| l.contains("</details>"));
            let end = end.map_or(lines.len(), |more| at + more);
            let fold = items(&lines[at..end], first + at);
            found.push(Item::new(Kind::Fold(fold), number, line, ""));
            at = (end + 1).min(lines.len());
            open = false;
            continue;
        }
        if is_skipped(text) {
            open = false;
            continue;
        }
        if let Some((ticked, words)) = boxed(text) {
            found.push(Item::new(Kind::Box { ticked }, number, line, words));
            open = true;
            continue;
        }
        let last = found.last_mut().filter(|_| open);
        if let Some(item) = last {
            let nested = item.holds(indent(line));
            if nested {
                match bullet(text) {
                    Some(words) => item.add("\n\u{2022} ", words),
                    None if after_blank || counts_on(text, item) => item.add("\n", text),
                    None => item.add(" ", text),
                }
                continue;
            }
            let starts = bullet(text).is_some()
                || is_title(text)
                || is_lead(text)
                || text.starts_with('|')
                || label(text).is_some_and(|(label, _)| item.is_list() || label == "1");
            if !after_blank && !starts {
                item.add(" ", text);
                continue;
            }
        }
        let (kind, words) = if is_title(text) {
            (Kind::Title, text.trim_start_matches('#'))
        } else if let Some(words) = bullet(text) {
            (Kind::Bullet, words)
        } else if label(text).is_some() {
            (Kind::Number, text)
        } else {
            (Kind::Para, text)
        };
        open = kind != Kind::Title;
        found.push(Item::new(kind, number, line, words));
    }
    found
}

/// A numbered line inside an item: "1." starts a list there, and the next
/// numbers go on with it. Any other number is the wrapped end of a sentence.
fn counts_on(text: &str, item: &Item) -> bool {
    let number = label(text).and_then(|(label, _)| label.parse::<u32>().ok());
    match (number, item.parts.last()) {
        (Some(1), _) => true,
        (Some(number @ 2..), Some(Part::Text(all))) => all.contains(&format!("\n{}", number - 1)),
        _ => false,
    }
}

fn indent(line: &str) -> usize {
    line.chars()
        .take_while(|c| c.is_whitespace())
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum()
}

/// The line without the indent of the fence it stands in.
fn outdent(line: &str, depth: usize) -> &str {
    let mut left = depth;
    let cut = line.find(|c: char| {
        let width = if c == '\t' { 4 } else { 1 };
        let keep = !c.is_whitespace() || left == 0;
        left = left.saturating_sub(width);
        keep
    });
    &line[cut.unwrap_or(line.len())..]
}

/// The backticks or tildes a fenced block opens with.
fn fence_of(text: &str) -> Option<&str> {
    let mark = text.chars().next().filter(|c| "`~".contains(*c))?;
    let len = text.len() - text.trim_start_matches(mark).len();
    // "```code```" on one line is code in a text.
    (len >= 3 && !text[len..].contains('`')).then(|| &text[..len])
}

fn closes(line: &str, fence: &str) -> bool {
    let text = line.trim();
    let mark = &fence[..1];
    text.starts_with(fence) && text.trim_start_matches(mark).is_empty()
}

/// Anchors, comments, rules and leftover tags: nothing to read.
fn is_skipped(text: &str) -> bool {
    let rule = |mark: char| text.len() >= 3 && text.chars().all(|c| c == mark);
    text.starts_with("<a id=")
        || text.starts_with("<a name=")
        || text.starts_with("<!--")
        || text.starts_with("<summary")
        || text.starts_with("</")
        || rule('-')
        || rule('*')
        || rule('_')
}

pub fn bullet(text: &str) -> Option<&str> {
    text.strip_prefix(['-', '*', '+', '\u{2022}'])
        .filter(|rest| rest.starts_with(char::is_whitespace))
        .map(str::trim_start)
}

/// `- [x] words` as (true, words).
fn boxed(text: &str) -> Option<(bool, &str)> {
    let inside = bullet(text)?.strip_prefix('[')?;
    let ticked = match inside.chars().next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let rest = inside[1..].strip_prefix(']')?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| (ticked, rest.trim_start()))
}

/// Where the letter in the box of a step's line stands, in bytes.
pub fn box_at(line: &str) -> Option<usize> {
    boxed(line.trim())?;
    Some(line.find('[')? + 1)
}

/// "9. Open it" as ("9", "Open it"), "1-4) ..." as ("1-4", ...). At most
/// three digits: "2026." is a year.
pub fn label(text: &str) -> Option<(String, &str)> {
    let digits =
        |text: &str| text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let first = digits(text);
    let mut rest = &text[first..];
    let mut label = text[..first].to_string();
    if !(1..=3).contains(&first) {
        return None;
    }
    if let Some(more) = rest.strip_prefix(['-', '\u{2013}', '\u{2014}']) {
        let second = digits(more);
        if !(1..=3).contains(&second) {
            return None;
        }
        label = format!("{label}-{}", &more[..second]);
        rest = &more[second..];
    }
    let rest = rest.strip_prefix(['.', ')'])?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| (label, rest.trim_start()))
}

/// The bold words with a colon a line starts with, and what follows:
/// "**Done when:** it works" as ("Done when", "it works").
pub fn lead(text: &str) -> Option<(&str, &str)> {
    let (inside, len) = inline::bold_part(text)?;
    let after = &text[len..];
    match inside.trim_end().strip_suffix(':') {
        Some(label) => Some((label, after.trim_start())),
        None => Some((inside, after.strip_prefix(':')?.trim_start())),
    }
}

fn is_lead(text: &str) -> bool {
    lead(text).is_some()
}

/// `#### ...`, or a bold line that stands alone: "**Part B. Codex**", also
/// with words after it when it is a part or they stand in brackets.
fn is_title(text: &str) -> bool {
    if text.starts_with('#') {
        let rest = text.trim_start_matches('#');
        return rest.starts_with(char::is_whitespace) && !rest.trim().is_empty();
    }
    let Some((inside, len)) = inline::bold_part(text) else {
        return false;
    };
    let after = text[len..].trim();
    let whole = after.matches('(').count() == after.matches(')').count();
    let brackets = after.starts_with('(') && after.trim_end_matches('.').ends_with(')');
    after.is_empty() && !inside.trim_end().ends_with(':')
        || whole && !after.starts_with(':') && (is_part(inside) || brackets)
}

/// "Part B. Codex", but not "Part of it".
pub fn is_part(words: &str) -> bool {
    let mut words = words.split_whitespace();
    let first = words
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("part"));
    let second = words.next().unwrap_or_default();
    let name = second.trim_end_matches(['.', ':', ',', ')']);
    first
        && (1..=3).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit())
}
