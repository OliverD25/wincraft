//! The pieces of one text: bold, code and links. What does not close stays
//! as written.

use super::Piece;

pub fn pieces(text: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    walk(text, false, &mut found);
    found
}

fn walk(text: &str, bold: bool, found: &mut Vec<Piece>) {
    let mut at = 0;
    let mut before = None;
    while let Some(letter) = text[at..].chars().next() {
        let rest = &text[at..];
        let taken = match letter {
            '`' => code(rest).map(|(piece, len)| {
                found.push(piece);
                len
            }),
            '*' if !bold => bold_part(rest).map(|(inner, len)| {
                walk(inner, true, found);
                len
            }),
            '[' => link(rest).map(|(piece, len)| {
                found.push(piece);
                len
            }),
            '!' if rest.starts_with("![") => link(&rest[1..]).map(|(piece, len)| {
                found.push(piece);
                len + 1
            }),
            '<' => angle_url(rest).map(|(piece, len)| {
                found.push(piece);
                len
            }),
            'h' if !before.is_some_and(char::is_alphanumeric) => bare_url(rest).map(|url| {
                found.push(url_piece(url));
                url.len()
            }),
            _ => None,
        };
        let len = taken.unwrap_or_else(|| {
            push_letter(letter, bold, found);
            letter.len_utf8()
        });
        before = text[at..at + len].chars().next_back();
        at += len;
    }
}

fn push_letter(letter: char, bold: bool, found: &mut Vec<Piece>) {
    match (found.last_mut(), bold) {
        (Some(Piece::Bold(text)), true) | (Some(Piece::Text(text)), false) => text.push(letter),
        (_, true) => found.push(Piece::Bold(letter.to_string())),
        (_, false) => found.push(Piece::Text(letter.to_string())),
    }
}

fn url_piece(url: &str) -> Piece {
    Piece::Link {
        words: url.to_string(),
        url: url.to_string(),
    }
}

/// `code` in as many backticks as it opens with.
fn code(rest: &str) -> Option<(Piece, usize)> {
    let len = code_len(rest)?;
    let ticks = ticks(rest);
    let inside = rest[ticks..len - ticks].trim();
    (!inside.is_empty()).then(|| (Piece::Code(inside.to_string()), len))
}

fn ticks(text: &str) -> usize {
    text.len() - text.trim_start_matches('`').len()
}

/// How long the code at the start is, with its backticks.
fn code_len(rest: &str) -> Option<usize> {
    let open = ticks(rest);
    let mut at = open;
    while let Some(next) = rest[at..].find('`') {
        at += next;
        let run = ticks(&rest[at..]);
        at += run;
        if run == open {
            return Some(at);
        }
    }
    None
}

/// What stands between `**` and `**`, and the length with both.
pub fn bold_part(rest: &str) -> Option<(&str, usize)> {
    let inside = rest.strip_prefix("**")?;
    if inside.starts_with(char::is_whitespace) {
        return None;
    }
    let mut at = 0;
    while at < inside.len() {
        let here = &inside[at..];
        if here.starts_with("**") {
            return (at > 0).then(|| (&inside[..at], at + 4));
        }
        at += match here.starts_with('`').then(|| code_len(here)).flatten() {
            Some(len) => len,
            None => here.chars().next()?.len_utf8(),
        };
    }
    None
}

/// `[words](url)`, also with brackets inside either.
fn link(rest: &str) -> Option<(Piece, usize)> {
    let words = balanced(rest, '[', ']')?;
    let after = &rest[words.len()..];
    let target = balanced(after, '(', ')')?;
    let url = target[1..target.len() - 1].split_whitespace().next()?;
    let inner = &words[1..words.len() - 1];
    let piece = Piece::Link {
        words: super::plain(&pieces(inner)),
        url: url.trim_matches(['<', '>']).to_string(),
    };
    (!inner.trim().is_empty()).then(|| (piece, words.len() + target.len()))
}

/// The start of the text up to the bracket that closes its first one.
fn balanced(text: &str, open: char, close: char) -> Option<&str> {
    if !text.starts_with(open) {
        return None;
    }
    let mut depth = 0usize;
    for (at, letter) in text.char_indices() {
        if letter == open {
            depth += 1;
        } else if letter == close {
            depth -= 1;
            if depth == 0 {
                return Some(&text[..at + close.len_utf8()]);
            }
        }
    }
    None
}

/// `<https://...>`.
fn angle_url(rest: &str) -> Option<(Piece, usize)> {
    let inside = &rest[1..rest.find('>')?];
    let url = bare_url(inside)?;
    (url.len() == inside.len()).then(|| (url_piece(url), inside.len() + 2))
}

/// An address that stands in the text, without the punctuation after it.
fn bare_url(rest: &str) -> Option<&str> {
    let scheme = ["https://", "http://"]
        .into_iter()
        .find(|scheme| rest.starts_with(scheme))?;
    let ends = |c: char| c.is_whitespace() || "<>\"`*|\u{ab}\u{bb}\u{201c}\u{201d}".contains(c);
    let mut url = &rest[..rest.find(ends).unwrap_or(rest.len())];
    loop {
        let closes = |c: char| url.matches(c).count();
        let cut = url.ends_with(['.', ',', ';', ':', '!', '?', '\'', '\u{2026}'])
            || (url.ends_with(')') && closes(')') > closes('('))
            || (url.ends_with(']') && closes(']') > closes('['));
        if !cut {
            break;
        }
        url = &url[..url.len() - url.chars().next_back().map_or(0, char::len_utf8)];
    }
    (url.len() > scheme.len()).then_some(url)
}
