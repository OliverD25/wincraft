//! A card kept in the notes of a login or a secure note: the number (13 to
//! 19 digits that pass the Luhn check), and the expiry, the security code
//! and the cardholder's name when the notes hold them. Nothing is kept: the
//! notes are read again for each row, copy or Show window.

use super::card::{self, Full};
use super::secret::Secret;

/// Labels before a security code, longest first so "cvv2" wins over "cvv".
const CODE_LABELS: [&str; 9] = [
    "security code",
    "cvv2",
    "cvc2",
    "cvv",
    "cvc",
    "cid",
    "csc",
    "code",
    "\u{43a}\u{43e}\u{434}", // "код"
];

/// Labels at the start of a line before the cardholder's name.
const NAME_LABELS: [&str; 10] = [
    "cardholder name",
    "card holder name",
    "holder name",
    "cardholder",
    "card holder",
    "holder",
    "name",
    "\u{456}\u{43c}'\u{44f}",                            // "ім'я"
    "\u{456}\u{43c}\u{2019}\u{44f}",                     // "ім’я"
    "\u{432}\u{43b}\u{430}\u{441}\u{43d}\u{438}\u{43a}", // "власник"
];

/// Words that make a "code" label something else: a PIN is not a CVV.
const NOT_A_CODE: [&str; 3] = ["pin", "\u{43f}\u{456}\u{43d}", "\u{43f}\u{438}\u{43d}"];

/// The card in `notes`; None when they hold no valid card number.
pub fn find(notes: &str) -> Option<Full> {
    let (number, span) = number(notes)?;
    let expiry = expiry(notes, &span);
    let mut taken = vec![span];
    if let Some((_, at)) = &expiry {
        taken.push(at.clone());
    }
    let code = labelled_code(notes).or_else(|| lone_code(notes, &taken));
    Some(Full {
        number,
        expiry: Secret::new(expiry.map(|(text, _)| text).unwrap_or_default()),
        code: Secret::new(code.unwrap_or_default().to_string()),
        holder: Secret::new(holder(notes).unwrap_or_default().to_string()),
    })
}

/// The last four digits of a found number, for the palette's line.
pub fn last4(full: &Full) -> String {
    let digits: Vec<char> = full.number.expose().chars().collect();
    digits[digits.len().saturating_sub(4)..].iter().collect()
}

fn luhn(digits: &[u8]) -> bool {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            let d = u32::from(d);
            if i % 2 == 1 {
                let twice = d * 2;
                if twice > 9 {
                    twice - 9
                } else {
                    twice
                }
            } else {
                d
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// The first card number: digits with single spaces or dashes between
/// them. A run may go on into other digits ("… 4242 123"), so a start of
/// it that ends on a group and passes the Luhn check is taken.
fn number(text: &str) -> Option<(Secret, std::ops::Range<usize>)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        let mut digits: Vec<u8> = Vec::new();
        // (digit count, byte end) at each end of a group.
        let mut ends: Vec<(usize, usize)> = Vec::new();
        let mut j = i;
        loop {
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                digits.push(bytes[j] - b'0');
                j += 1;
            }
            ends.push((digits.len(), j));
            let joined = j + 1 < bytes.len()
                && matches!(bytes[j], b' ' | b'-')
                && bytes[j + 1].is_ascii_digit();
            if !joined {
                break;
            }
            j += 1;
        }
        let valid: Vec<&(usize, usize)> = ends
            .iter()
            .rev()
            .filter(|(count, _)| (13..=19).contains(count) && luhn(&digits[..*count]))
            .collect();
        // Most cards have 16 digits, Amex 15; a longer run that also passes
        // is often the number with the code or a year after it.
        let found = [16, 15]
            .iter()
            .find_map(|want| valid.iter().find(|(count, _)| count == want))
            .or(valid.first())
            .copied();
        if let Some(&(count, end)) = found {
            let number: String = digits[..count]
                .iter()
                .map(|d| char::from(b'0' + d))
                .collect();
            digits.iter_mut().for_each(|d| *d = 0);
            return Some((Secret::new(number), start..end));
        }
        digits.iter_mut().for_each(|d| *d = 0);
        i = j;
    }
    None
}

fn digit_run(bytes: &[u8], from: usize) -> usize {
    bytes[from..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count()
}

fn overlaps(a: &std::ops::Range<usize>, b: &std::ops::Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// The first "MM/YY", "MM/YYYY", "MM-YY", "MM.YY" or "MM-YYYY" outside the
/// number, as "MM/YYYY". A full date ("12.05.2024") is not an expiry.
fn expiry(text: &str, number: &std::ops::Range<usize>) -> Option<(String, std::ops::Range<usize>)> {
    let bytes = text.as_bytes();
    let separator = |at: usize| at < bytes.len() && matches!(bytes[at], b'/' | b'-' | b'.');
    let digit = |at: usize| at < bytes.len() && bytes[at].is_ascii_digit();
    let mut i = 0;
    while i < bytes.len() {
        let starts = digit(i) && (i == 0 || !bytes[i - 1].is_ascii_digit());
        if !starts || digit_run(bytes, i) != 2 || !separator(i + 2) {
            i += 1;
            continue;
        }
        let year_len = digit_run(bytes, i + 3);
        let end = i + 3 + year_len;
        let after_date = i >= 2 && separator(i - 1) && bytes[i - 2].is_ascii_digit();
        let before_date = separator(end) && digit(end + 1);
        let month = &text[i..i + 2];
        let year = &text[i + 3..end];
        let good_month = matches!(month.parse::<u8>(), Ok(1..=12));
        let good_year = year_len == 2 || (year_len == 4 && year.starts_with("20"));
        if good_month && good_year && !after_date && !before_date && !overlaps(&(i..end), number) {
            return Some((card::expiry(month, year), i..end));
        }
        i += 1;
    }
    None
}

/// Where `label` (lower case) starts in `line`, any case, as a whole word;
/// returns the byte just after it.
fn find_label(line: &str, label: &str) -> Option<(usize, usize)> {
    for (start, _) in line.char_indices() {
        let before = line[..start].chars().next_back();
        if before.is_some_and(char::is_alphanumeric) {
            continue;
        }
        let mut rest = line[start..].char_indices();
        let mut matched = true;
        for wanted in label.chars() {
            match rest.next() {
                Some((_, got)) if got.to_lowercase().eq(std::iter::once(wanted)) => {}
                _ => {
                    matched = false;
                    break;
                }
            }
        }
        if !matched {
            continue;
        }
        let end = rest.next().map_or(line.len(), |(at, _)| start + at);
        if line[end..]
            .chars()
            .next()
            .is_some_and(char::is_alphanumeric)
        {
            continue;
        }
        return Some((start, end));
    }
    None
}

/// What follows a label: spaces, one optional ':', '-' or '=', spaces.
fn after_label(text: &str) -> &str {
    let text = text.trim_start();
    text.strip_prefix([':', '-', '='])
        .unwrap_or(text)
        .trim_start()
}

/// The last word before `at` in `line`, lower case.
fn word_before(line: &str, at: usize) -> String {
    line[..at]
        .trim_end_matches(|c: char| c.is_whitespace() || c == '-')
        .rsplit(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_lowercase()
}

/// 3 or 4 digits after a code label, anywhere in a line.
fn labelled_code(text: &str) -> Option<&str> {
    for line in text.lines() {
        for label in CODE_LABELS {
            let Some((start, end)) = find_label(line, label) else {
                continue;
            };
            if NOT_A_CODE.contains(&word_before(line, start).as_str()) {
                continue;
            }
            let value = after_label(&line[end..]);
            let count = digit_run(value.as_bytes(), 0);
            if (3..=4).contains(&count) {
                return Some(&value[..count]);
            }
        }
    }
    None
}

/// The one 3-digit group outside the number and the expiry; None when
/// there are none or several.
fn lone_code<'a>(text: &'a str, taken: &[std::ops::Range<usize>]) -> Option<&'a str> {
    let bytes = text.as_bytes();
    let mut found = None;
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let count = digit_run(bytes, i);
        let at = i..i + count;
        if count == 3 && !taken.iter().any(|span| overlaps(span, &at)) {
            if found.is_some() {
                return None;
            }
            found = Some(&text[at]);
        }
        i += count;
    }
    found
}

/// The rest of the first line that starts with a name label.
fn holder(text: &str) -> Option<&str> {
    for line in text.lines() {
        let line = line.trim_start_matches(|c: char| c.is_whitespace() || "-*\u{2022}".contains(c));
        for label in NAME_LABELS {
            if let Some((0, end)) = find_label(line, label) {
                let value = after_label(&line[end..]).trim_end();
                if !value.is_empty() {
                    return Some(value);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
