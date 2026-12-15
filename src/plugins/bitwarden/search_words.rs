//! How well a vault item matches what is typed after `bw `. Every word
//! must match somewhere, in any order: the name ranks first, then the
//! username and the site, then the folder, then the notes. A word of four
//! letters or more may have one typo; such an item ranks below every item
//! that matched without one.

use crate::ui::fuzzy;

use super::parse::{host_of, Item};

/// Where in an item a word matched.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Name,
    /// The username or the site.
    Other,
    Folder,
    Notes,
}

/// A match in the name ranks above one in the username or the site.
pub const NOT_IN_NAME: i32 = 5;
/// Folder and notes matches score in bands of their own below every name,
/// username or site match: the band's top, and how much of the letters'
/// score (up to `BAND_FROM`) lifts a match inside it.
const FOLDER_TOP: i32 = -5;
const NOTES_TOP: i32 = -15;
const BAND_FROM: i32 = 100;
const BAND_STEP: i32 = 20;
/// Words shorter than this must match without a typo: one wrong letter in
/// three is a different word.
pub const TYPO_FROM: usize = 4;
/// Taken off once per word found only with a typo, so such items sort below
/// every item found without one.
const TYPO: i32 = 100_000;

impl Place {
    fn points(self, letters: i32) -> i32 {
        let band = letters.clamp(0, BAND_FROM) / BAND_STEP - BAND_FROM / BAND_STEP;
        match self {
            Place::Name => letters,
            Place::Other => letters - NOT_IN_NAME,
            Place::Folder => FOLDER_TOP + band,
            Place::Notes => NOTES_TOP + band,
        }
    }
}

/// The score of `item` for `text`, or None when a word matches nowhere.
pub fn score(item: &Item, text: &str) -> Option<i32> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Some(0);
    }
    let host = item.uri.as_deref().and_then(host_of).unwrap_or_default();
    let fields = [
        (item.name.as_str(), Place::Name),
        (item.username.as_str(), Place::Other),
        (host.as_str(), Place::Other),
        (item.folder.as_str(), Place::Folder),
        (item.notes.expose(), Place::Notes),
    ];
    let mut total: i32 = 0;
    let mut typos: i32 = 0;
    for word in words {
        if let Some(points) = best(word, &fields) {
            total = total.saturating_add(points);
        } else {
            total = total.saturating_add(typo(word, &fields)?);
            typos = typos.saturating_add(1);
        }
    }
    let total = total.clamp(1 - TYPO / 2, TYPO / 2 - 1);
    Some(total.saturating_sub(typos.saturating_mul(TYPO)))
}

/// The best score of one word in the fields, letters in order. In the notes
/// the word must appear whole inside one of its words: scattered letters in
/// a long text would match almost anything.
fn best(word: &str, fields: &[(&str, Place)]) -> Option<i32> {
    let lower = word.to_lowercase();
    fields
        .iter()
        .filter(|(text, _)| !text.is_empty())
        .filter_map(|&(text, place)| {
            let letters = if place == Place::Notes {
                text.split_whitespace()
                    .filter(|part| part.to_lowercase().contains(&lower))
                    .filter_map(|part| fuzzy::score(word, part))
                    .max()
            } else {
                fuzzy::score(word, text)
            };
            letters.map(|letters| place.points(letters))
        })
        .max()
}

/// The score of a word that matches a word of a field, or its start, with
/// one typo; None for short words and for no such match.
fn typo(word: &str, fields: &[(&str, Place)]) -> Option<i32> {
    let length = word.chars().count();
    if length < TYPO_FROM {
        return None;
    }
    fields
        .iter()
        .filter(|&&(text, _)| words_of(text).any(|part| near(word, length, part)))
        .map(|&(_, place)| place.points(0))
        .max()
}

/// `part`, or its start as long as `word` give or take a letter, is within
/// one typo of `word`.
fn near(word: &str, length: usize, part: &str) -> bool {
    if fuzzy::within_one_edit(word, part) {
        return true;
    }
    let chars: Vec<char> = part.chars().collect();
    (length - 1..=length + 1)
        .filter(|&cut| cut < chars.len())
        .any(|cut| fuzzy::within_one_edit(word, &chars[..cut].iter().collect::<String>()))
}

/// The words of a field: runs of letters and digits.
fn words_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
}
