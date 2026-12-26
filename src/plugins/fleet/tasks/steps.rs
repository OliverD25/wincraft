//! One task's text as steps the user can walk through (stage D10). Pure:
//! text in, blocks out; what it does not know stays readable text, and it
//! never panics. Both layouts of the my-tasks format are read: steps with
//! boxes (`- [ ] 1. ...`) and plain numbered steps (`1. ...`).

use std::collections::HashMap;

use super::files::Files;
use super::hide::title_hash;
use lines::{Item, Kind, Part};

mod inline;
pub(super) mod lines;

/// A piece of a line, drawn in its own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A line break in it starts a paragraph or a bullet inside a step.
    Text(String),
    Bold(String),
    /// `code` in a line: it can be copied.
    Code(String),
    /// A code that names a file or a folder of the project: it opens too.
    File(String),
    /// A fenced block: it can be copied as a whole.
    Fence(String),
    Link {
        words: String,
        url: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Known by its words, not its number: an agent may renumber the steps.
    /// Two steps of a task with the same words get "#2", "#3" at the end.
    pub key: String,
    /// "9", "1-4", or "" for a step with no number.
    pub label: String,
    /// The box in the file: None when the step has none.
    pub ticked: Option<bool>,
    /// The line it starts on in the file, from 1, and that line as written.
    pub line: usize,
    pub first_line: String,
    /// What to do.
    pub words: Vec<Piece>,
    /// After the last "You see:", "Expect:" or "You should see": what shows
    /// when it worked. Without that lead. Empty when the step only says
    /// what to expect; then `words` has it all, as written.
    pub see: Vec<Piece>,
    /// The brackets at the end of a ticked step: the date and the proof.
    pub proof: Option<String>,
}

/// An option of a decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Its bold name, without "(recommended)".
    pub name: String,
    pub recommended: bool,
    pub words: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// "Part B. Codex" and other bold lines that stand alone, and a short
    /// line that ends with a colon, without the colon.
    Heading(String),
    Text(Vec<Piece>),
    Step(Step),
    Choice(Choice),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub you_do: Option<String>,
    /// In the order of the file, from the first heading, step or option on.
    pub blocks: Vec<Block>,
    pub done_when: Vec<Piece>,
    /// The fold "Why and history", or a `Why:` line of the old layout, and
    /// the lines at the top that Fleet does not know ("Check first:"). Each
    /// keeps its bold lead.
    pub why: Vec<Vec<Piece>>,
}

impl Body {
    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Step(step) => Some(step),
            _ => None,
        })
    }

    pub fn choices(&self) -> impl Iterator<Item = &Choice> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Choice(choice) => Some(choice),
            _ => None,
        })
    }

    pub fn each_text(&self, mut look: impl FnMut(&[Piece])) {
        for block in &self.blocks {
            match block {
                Block::Heading(_) => {}
                Block::Text(words) => look(words),
                Block::Step(step) => {
                    look(&step.words);
                    look(&step.see);
                }
                Block::Choice(choice) => look(&choice.words),
            }
        }
        look(&self.done_when);
        self.why.iter().for_each(|words| look(words));
    }

    /// Tells the codes that name a file from the others.
    pub fn mark_files(&mut self, files: &Files) {
        let mark = |pieces: &mut Vec<Piece>| {
            for piece in pieces {
                match piece {
                    Piece::Code(words) if files.contains(words) => {
                        *piece = Piece::File(std::mem::take(words));
                    }
                    Piece::File(words) if !files.contains(words) => {
                        *piece = Piece::Code(std::mem::take(words));
                    }
                    _ => {}
                }
            }
        };
        for block in &mut self.blocks {
            match block {
                Block::Heading(_) => {}
                Block::Text(words) => mark(words),
                Block::Step(step) => {
                    mark(&mut step.words);
                    mark(&mut step.see);
                }
                Block::Choice(choice) => mark(&mut choice.words),
            }
        }
        mark(&mut self.done_when);
        self.why.iter_mut().for_each(mark);
    }
}

/// `raw`: the lines under the task's heading as written; `heading`: that
/// heading's line in the file, from 1.
pub fn read(raw: &str, heading: usize) -> Body {
    let lines: Vec<&str> = raw.lines().collect();
    let items = lines::items(&lines, heading + 1);
    let mut reader = Reader {
        numbers: Numbers::of(&items),
        ..Reader::default()
    };
    for item in items {
        reader.take(item);
    }
    reader.body
}

/// The lines of a card that are for agents, or that Fleet does itself.
const LEFT_OUT: [&str; 8] = [
    "state",
    "next",
    "kind",
    "added",
    "wait",
    "report",
    "how to answer",
    "agent can check",
];
/// A longer line that ends with a colon is a sentence, not a heading.
const HEADING_CHARS: usize = 80;
/// A key is at most this many letters of the step and a code of all.
const KEY_CHARS: usize = 60;

/// Where in the card the reader is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Section {
    /// The lines under the heading: State, You do, Kind.
    #[default]
    Top,
    Steps,
    Options,
    Other,
}

/// Which plain numbered lines are steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Numbers {
    #[default]
    Steps,
    /// Only the ones after the line "**Steps**".
    AfterSteps,
    /// The task has boxes, or options: they are text.
    Text,
}

impl Numbers {
    fn of(items: &[Item]) -> Self {
        let has = |name: &str| items.iter().any(|item| section_name(item) == name);
        let boxes = items.iter().any(|i| matches!(i.kind, Kind::Box { .. }));
        if boxes {
            Numbers::Text
        } else if has("steps") {
            Numbers::AfterSteps
        } else if has("options") {
            Numbers::Text
        } else {
            Numbers::Steps
        }
    }
}

/// "steps" for the line `**Steps**` or `**Steps:**`.
fn section_name(item: &Item) -> String {
    let words = match item.kind {
        Kind::Title | Kind::Para => plain(&inline::pieces(item.text())),
        _ => return String::new(),
    };
    words.trim().trim_end_matches(':').to_lowercase()
}

#[derive(Default)]
struct Reader {
    body: Body,
    section: Section,
    numbers: Numbers,
    steps_seen: bool,
    keys: HashMap<String, usize>,
}

impl Reader {
    fn take(&mut self, item: Item) {
        match &item.kind {
            Kind::Fold(inside) => self.body.why.extend(inside.iter().map(pieces_of)),
            Kind::Box { ticked } => self.step(&item, Some(*ticked)),
            Kind::Number | Kind::Bullet if self.section == Section::Options => {
                self.body.blocks.push(Block::Choice(choice(&item)));
            }
            Kind::Number if self.is_step() => self.step(&item, None),
            Kind::Fence | Kind::Number => self.text(pieces_of(&item)),
            Kind::Title => self.heading(&item),
            Kind::Bullet | Kind::Para => self.line(&item),
        }
    }

    fn is_step(&self) -> bool {
        match self.numbers {
            Numbers::Steps => true,
            Numbers::AfterSteps => self.steps_seen,
            Numbers::Text => false,
        }
    }

    fn text(&mut self, pieces: Vec<Piece>) {
        self.body.blocks.push(Block::Text(pieces));
    }

    fn heading(&mut self, item: &Item) {
        match section_name(item).as_str() {
            "steps" => {
                self.section = Section::Steps;
                self.steps_seen = true;
            }
            "options" => self.section = Section::Options,
            _ => {
                self.section = Section::Other;
                let words = plain(&inline::pieces(item.text()));
                let words = words.trim().trim_end_matches(':');
                self.body.blocks.push(Block::Heading(words.to_string()));
            }
        }
    }

    /// A paragraph or a bullet: a known line of the card, a heading, or
    /// text.
    fn line(&mut self, item: &Item) {
        let text = item.text();
        let bullet = item.kind == Kind::Bullet;
        if let Some((label, value)) = lines::lead(text) {
            let label = label.trim().to_lowercase();
            match label.as_str() {
                "you do" => {
                    let words = plain(&inline::pieces(value));
                    self.body.you_do.get_or_insert(words);
                    return;
                }
                "done when" => {
                    self.section = Section::Other;
                    let mut pieces = pieces_of(item);
                    pieces.remove(0);
                    trim_start(&mut pieces);
                    self.body.done_when.append(&mut pieces);
                    return;
                }
                "why" => return self.body.why.push(pieces_of(item)),
                _ if LEFT_OUT.contains(&label.as_str()) => {
                    if self.section != Section::Top {
                        self.section = Section::Other;
                    }
                    return;
                }
                _ if bullet && self.section == Section::Top => {
                    return self.body.why.push(pieces_of(item));
                }
                _ if value.is_empty() && !bullet && item.parts.len() == 1 => {
                    return self.heading(item);
                }
                _ => {}
            }
        }
        let mut pieces = pieces_of(item);
        if bullet {
            match pieces.first_mut() {
                Some(Piece::Text(text)) => text.insert_str(0, BULLET),
                _ => pieces.insert(0, Piece::Text(BULLET.to_string())),
            }
            return self.text(pieces);
        }
        let short = item.rows == 1 && text.chars().count() <= HEADING_CHARS;
        let wrapped_title = matches!(pieces[..], [Piece::Bold(_)]);
        if wrapped_title || (short && text.ends_with(':')) {
            self.heading(item);
        } else {
            self.text(pieces);
        }
    }

    fn step(&mut self, item: &Item, ticked: Option<bool>) {
        let (label, first) = match lines::label(item.text()) {
            Some((label, rest)) => (label, rest),
            None => (String::new(), item.text()),
        };
        let mut texts: Vec<Part> = Vec::new();
        for (at, part) in item.parts.iter().enumerate() {
            texts.push(match part {
                Part::Text(_) if at == 0 => Part::Text(first.to_string()),
                Part::Text(text) => Part::Text(text.clone()),
                Part::Fence(text) => Part::Fence(text.clone()),
            });
        }
        let all = pieces_of_parts(&texts);
        let mut proof = None;
        if let Some(Part::Text(text)) = texts.last_mut() {
            if let Some((before, inside)) = dated_end(text) {
                proof = Some(plain(&inline::pieces(inside)));
                *text = before.to_string();
            }
        }
        let bare = pieces_of_parts(&texts);
        let key = self.key(&plain(&bare));
        if ticked != Some(true) {
            proof = None;
        }
        let (words, see) = split_see(if proof.is_some() { bare } else { all });
        self.body.blocks.push(Block::Step(Step {
            key,
            label,
            ticked,
            line: item.line,
            first_line: item.first_line.clone(),
            words,
            see,
            proof,
        }));
    }

    fn key(&mut self, words: &str) -> String {
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut key: String = words.chars().take(KEY_CHARS).collect();
        if key.len() < words.len() {
            key = format!("{}~{}", key.trim_end(), title_hash(&words));
        }
        let seen = self.keys.entry(key.clone()).or_default();
        *seen += 1;
        if *seen > 1 {
            key = format!("{key}#{seen}");
        }
        key
    }
}

const BULLET: &str = "\u{2022} ";

fn pieces_of(item: &Item) -> Vec<Piece> {
    pieces_of_parts(&item.parts)
}

fn pieces_of_parts(parts: &[Part]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for part in parts {
        match part {
            Part::Text(text) => pieces.append(&mut inline::pieces(text)),
            Part::Fence(text) => pieces.push(Piece::Fence(text.clone())),
        }
    }
    pieces
}

/// The words of the pieces with no marks.
pub fn plain(pieces: &[Piece]) -> String {
    let mut text = String::new();
    for piece in pieces {
        match piece {
            Piece::Text(words) | Piece::Bold(words) | Piece::Code(words) | Piece::File(words) => {
                text.push_str(words)
            }
            Piece::Link { words, .. } => text.push_str(words),
            Piece::Fence(words) => {
                text.push('\n');
                text.push_str(words);
                text.push('\n');
            }
        }
    }
    text.trim().to_string()
}

/// "It opens (2026-12-22; your word)" as ("It opens", "2026-12-22; your
/// word"). Brackets with no date belong to the words.
fn dated_end(text: &str) -> Option<(&str, &str)> {
    let whole = text.trim_end().trim_end_matches('.');
    let inside = whole.strip_suffix(')')?;
    let mut depth = 1usize;
    let (start, _) = inside.char_indices().rev().find(|(_, letter)| {
        match letter {
            ')' => depth += 1,
            '(' => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    let (before, inside) = (&inside[..start], &inside[start + 1..]);
    let fits = has_date(inside) && !before.trim().is_empty() && !before.ends_with(']');
    fits.then(|| (before.trim_end(), inside.trim()))
}

fn has_date(text: &str) -> bool {
    text.as_bytes().windows(10).any(super::parse::is_date)
}

/// Cuts the pieces at the last lead that has something to do before it.
fn split_see(pieces: Vec<Piece>) -> (Vec<Piece>, Vec<Piece>) {
    const LEADS: [&str; 3] = ["You see:", "Expect:", "You should see"];
    for at in (0..pieces.len()).rev() {
        let (Piece::Text(text) | Piece::Bold(text)) = &pieces[at] else {
            continue;
        };
        let mut leads: Vec<(usize, usize)> = Vec::new();
        for lead in LEADS {
            leads.extend(text.match_indices(lead).map(|(pos, _)| (pos, lead.len())));
        }
        leads.sort_unstable();
        for (pos, len) in leads.into_iter().rev() {
            let cut = |part: &str| match &pieces[at] {
                Piece::Bold(_) => Piece::Bold(part.to_string()),
                _ => Piece::Text(part.to_string()),
            };
            let mut words = pieces[..at].to_vec();
            words.push(cut(&text[..pos]));
            trim_end(&mut words);
            if plain(&words).trim_matches(['\u{2022}', ' ']).is_empty() {
                continue;
            }
            let mut see = vec![cut(&text[pos + len..])];
            see.extend_from_slice(&pieces[at + 1..]);
            trim_start(&mut see);
            return (words, see);
        }
    }
    (pieces, Vec::new())
}

/// Takes the empty start away, and a colon left there by a lead.
fn trim_start(pieces: &mut Vec<Piece>) {
    while let Some(Piece::Text(text) | Piece::Bold(text)) = pieces.first_mut() {
        *text = text.trim_start_matches([' ', '\n', ':']).to_string();
        if !text.is_empty() {
            break;
        }
        pieces.remove(0);
    }
}

fn trim_end(pieces: &mut Vec<Piece>) {
    while let Some(Piece::Text(text) | Piece::Bold(text)) = pieces.last_mut() {
        text.truncate(text.trim_end_matches([' ', '\n', '\u{2022}']).len());
        if !text.is_empty() {
            break;
        }
        pieces.pop();
    }
}

/// `- **Name** (recommended): words`, also with the brackets in the bold
/// part. An option with no bold name is named by its words up to the colon.
fn choice(item: &Item) -> Choice {
    let text = item.text();
    let text = lines::label(text).map_or(text, |(_, rest)| rest);
    let (name, rest) = match inline::bold_part(text) {
        Some((name, len)) => (name, &text[len..]),
        None => text.split_once(": ").unwrap_or((text, "")),
    };
    const MARK: &str = "(recommended)";
    let mut recommended = false;
    let mut without = |text: &str| match text.to_ascii_lowercase().find(MARK) {
        Some(at) => {
            recommended = true;
            format!("{}{}", text[..at].trim_end(), &text[at + MARK.len()..])
        }
        None => text.to_string(),
    };
    let name = without(plain(&inline::pieces(name)).trim_end_matches(':'));
    let start = rest.trim_start_matches([' ', ':']);
    let rest = if start.to_ascii_lowercase().starts_with(MARK) {
        without(start)
    } else {
        start.to_string()
    };
    let mut words = inline::pieces(&rest);
    words.extend(pieces_of_parts(&item.parts[1..]));
    trim_start(&mut words);
    Choice {
        name: name.trim_end_matches(':').trim().to_string(),
        recommended,
        words,
    }
}

/// What can be copied from a step, in its order: codes and fences. Keys to
/// press ("`Win+Alt+X`") are written as code too, but nobody pastes them.
pub fn copies(step: &Step) -> Vec<&str> {
    let pieces = step.words.iter().chain(&step.see);
    pieces
        .filter_map(|piece| match piece {
            Piece::Code(text) if !is_keys(text) => Some(text.as_str()),
            Piece::Fence(text) | Piece::File(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// Keys to press, one after the other: `Ctrl+K Ctrl+S`, `Page Down`, `W`.
fn is_keys(code: &str) -> bool {
    let one = code.replace("Page ", "Page");
    !one.trim().is_empty() && one.split_whitespace().all(is_key)
}

fn is_key(code: &str) -> bool {
    const HELD: [&str; 5] = ["ctrl", "alt", "shift", "win", "windows"];
    const KEYS: [&str; 21] = [
        "enter",
        "esc",
        "escape",
        "space",
        "tab",
        "up",
        "down",
        "left",
        "right",
        "home",
        "end",
        "delete",
        "del",
        "backspace",
        "insert",
        "pageup",
        "pagedown",
        "\u{2191}",
        "\u{2193}",
        "\u{2190}",
        "\u{2192}",
    ];
    // A capital letter alone is a key cap; a small one is typed.
    if code.len() == 1 && code.starts_with(|sign: char| sign.is_ascii_uppercase()) {
        return true;
    }
    let code = code.to_lowercase();
    let mut keys = code.split('+').map(str::trim);
    let last = keys.next_back().unwrap_or_default();
    let held: Vec<&str> = keys.collect();
    let function = last.strip_prefix('f');
    let named = KEYS.contains(&last)
        || HELD.contains(&last)
        || function.is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)));
    let one_sign = last.chars().count() <= 1;
    held.iter().all(|key| HELD.contains(key)) && (named || !held.is_empty() && one_sign)
}

#[cfg(test)]
mod tests;
