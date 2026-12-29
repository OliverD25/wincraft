//! The palette's rows behind `bw `: one row for a vault that cannot be
//! searched yet, or the items that match, with the keys that copy from them.

use crate::search::{Action, Choice, Glyph, IconRef, ResultItem};

use super::card::Full;
use super::notes_card;
use super::parse::{host_of, web_address, Item, Kind};
use super::search_words;
use super::vault::Phase;
use super::work::Fetch;
use super::ID;

pub const GROUP: &str = "Bitwarden";
pub const NOT_INSTALLED: &str = "Bitwarden CLI is not installed";
pub const INSTALL_COMMAND: &str = "winget install Bitwarden.CLI";
pub const SIGN_IN: &str = "Sign in to Bitwarden first";
pub const LOGIN_COMMAND: &str = "bw login";
pub const UNLOCK: &str = "Unlock Bitwarden";
pub const UNLOCK_NOTE: &str = "Type your master password in a WinCraft box";
pub const CHECKING: &str = "Checking Bitwarden\u{2026}";
pub const LOADING: &str = "Reading your vault\u{2026}";
pub const FAILED: &str = "Bitwarden did not answer";
pub const COPY_PASSWORD: &str = "Copy password";
pub const COPY_USERNAME: &str = "Copy username";
pub const COPY_TOTP: &str = "Copy 2FA code";
pub const OPEN_SITE: &str = "Open site";
pub const COPY_NOTES: &str = "Copy notes";
pub const COPY_CARD_NUMBER: &str = "Copy card number";
pub const COPY_EXPIRY: &str = "Copy expiry";
pub const COPY_CODE: &str = "Copy security code";
pub const COPY_HOLDER: &str = "Copy cardholder name";
pub const NOTE_LINE: &str = "Secure note";
pub const CARD_IN_NOTES: &str = "Card in notes";
pub const SHOW: &str = "Show";

/// What a row's `Action::Provider` asks the provider for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Unlock,
    Retry,
    Password(String),
    Username(String),
    Totp(String),
    Notes(String),
    /// A card field: `Fetch::CardNumber` and the others.
    Card(Fetch, String),
    /// A card field found in the item's notes, read from memory.
    NotesCard(Fetch, String),
    /// Opens the Show window on the item.
    Show(String),
}

/// The words of the card fields in a command's text.
const CARD_WORDS: [(&str, Fetch); 4] = [
    ("card-number", Fetch::CardNumber),
    ("card-expiry", Fetch::CardExpiry),
    ("card-code", Fetch::CardCode),
    ("card-name", Fetch::CardName),
];

const NOTES_CARD_WORDS: [(&str, Fetch); 4] = [
    ("notes-card-number", Fetch::CardNumber),
    ("notes-card-expiry", Fetch::CardExpiry),
    ("notes-card-code", Fetch::CardCode),
    ("notes-card-name", Fetch::CardName),
];

fn card_word(words: &[(&'static str, Fetch)], what: Fetch) -> &'static str {
    words
        .iter()
        .find(|(_, field)| *field == what)
        .map_or(words[0].0, |(word, _)| word)
}

fn card_field(words: &[(&str, Fetch)], word: &str) -> Option<Fetch> {
    words
        .iter()
        .find(|(card, _)| *card == word)
        .map(|(_, what)| *what)
}

impl Command {
    pub fn text(&self) -> String {
        match self {
            Command::Unlock => "unlock".to_string(),
            Command::Retry => "retry".to_string(),
            Command::Password(id) => format!("password:{id}"),
            Command::Username(id) => format!("username:{id}"),
            Command::Totp(id) => format!("totp:{id}"),
            Command::Notes(id) => format!("notes:{id}"),
            Command::Show(id) => format!("show:{id}"),
            Command::Card(what, id) => format!("{}:{id}", card_word(&CARD_WORDS, *what)),
            Command::NotesCard(what, id) => {
                format!("{}:{id}", card_word(&NOTES_CARD_WORDS, *what))
            }
        }
    }

    pub fn parse(text: &str) -> Option<Command> {
        match text.split_once(':') {
            Some(("password", id)) => Some(Command::Password(id.to_string())),
            Some(("username", id)) => Some(Command::Username(id.to_string())),
            Some(("totp", id)) => Some(Command::Totp(id.to_string())),
            Some(("notes", id)) => Some(Command::Notes(id.to_string())),
            Some(("show", id)) => Some(Command::Show(id.to_string())),
            Some((word, id)) => card_field(&CARD_WORDS, word)
                .map(|what| Command::Card(what, id.to_string()))
                .or_else(|| {
                    card_field(&NOTES_CARD_WORDS, word)
                        .map(|what| Command::NotesCard(what, id.to_string()))
                }),
            None if text == "unlock" => Some(Command::Unlock),
            None if text == "retry" => Some(Command::Retry),
            None => None,
        }
    }
}

fn provider(label: &str, command: Command) -> Choice {
    Choice {
        label: label.to_string(),
        action: Action::Provider {
            provider: ID.to_string(),
            command: command.text(),
        },
    }
}

fn copy(label: &str, text: &str) -> Choice {
    Choice {
        label: label.to_string(),
        action: Action::Copy(text.to_string()),
    }
}

fn state(title: &str, subtitle: String, enter: Option<Choice>) -> ResultItem {
    ResultItem {
        group: GROUP.to_string(),
        title: title.to_string(),
        subtitle,
        icon: IconRef::Glyph(Glyph::Command),
        enter,
        ..Default::default()
    }
}

/// The one row for a vault that cannot be searched now; None when it can.
pub fn state_row(phase: &Phase) -> Option<ResultItem> {
    let row = match phase {
        Phase::Ready => return None,
        Phase::Unknown | Phase::Checking => state(CHECKING, String::new(), None),
        Phase::Loading => state(LOADING, String::new(), None),
        Phase::NotInstalled => state(
            NOT_INSTALLED,
            format!("Run: {INSTALL_COMMAND}"),
            Some(copy("Copy command", INSTALL_COMMAND)),
        ),
        Phase::SignedOut => state(
            SIGN_IN,
            format!("Run: {LOGIN_COMMAND} in a terminal"),
            Some(copy("Copy command", LOGIN_COMMAND)),
        ),
        Phase::Locked => state(
            UNLOCK,
            UNLOCK_NOTE.to_string(),
            Some(provider("Unlock", Command::Unlock)),
        ),
        Phase::Failed(error) => state(
            FAILED,
            error.clone(),
            Some(provider("Try again", Command::Retry)),
        ),
    };
    Some(row)
}

/// How well an item matches what is typed, or None when it does not.
pub fn score(item: &Item, text: &str) -> Option<i32> {
    search_words::score(item, text)
}

fn row(item: &Item, subtitle: String, icon: Glyph, score: i32) -> ResultItem {
    ResultItem {
        group: GROUP.to_string(),
        title: item.name.clone(),
        subtitle,
        icon: IconRef::Glyph(icon),
        score,
        // No usage_key: the palette would save picks and typed text to disk.
        ..Default::default()
    }
}

/// The palette's row for an item.
pub fn item_row(item: &Item, score: i32) -> ResultItem {
    match item.kind {
        Kind::Login => login_row(item, score),
        Kind::Note => note_row(item, score),
        Kind::Card => card_row(item, score),
    }
}

fn notes_choice(item: &Item) -> Choice {
    provider(COPY_NOTES, Command::Notes(item.id.clone()))
}

fn show_choice(item: &Item) -> Choice {
    provider(SHOW, Command::Show(item.id.clone()))
}

/// "Card in notes · •••• 4242".
fn notes_card_line(card: &Full) -> String {
    format!(
        "{CARD_IN_NOTES} \u{b7} \u{2022}\u{2022}\u{2022}\u{2022} {}",
        notes_card::last4(card)
    )
}

/// The copies of a card found in the notes, the number only when it is
/// not on Enter; fields the notes do not hold are left out.
fn notes_card_choices(item: &Item, card: &Full, number: bool) -> Vec<Choice> {
    [
        (COPY_CARD_NUMBER, Fetch::CardNumber, &card.number, number),
        (COPY_EXPIRY, Fetch::CardExpiry, &card.expiry, true),
        (COPY_CODE, Fetch::CardCode, &card.code, true),
        (COPY_HOLDER, Fetch::CardName, &card.holder, true),
    ]
    .into_iter()
    .filter(|(_, _, text, wanted)| *wanted && !text.is_empty())
    .map(|(label, what, _, _)| provider(label, Command::NotesCard(what, item.id.clone())))
    .collect()
}

fn login_row(item: &Item, score: i32) -> ResultItem {
    let host = item.uri.as_deref().and_then(host_of);
    let in_notes = notes_card::find(item.notes.expose());
    let subtitle = [
        Some(item.username.clone()),
        host,
        in_notes.as_ref().map(notes_card_line),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" \u{b7} ");
    let site = item.uri.as_deref().and_then(web_address);
    let notes = !item.notes.is_empty();
    // A login kept only for its notes copies those on Enter.
    let notes_first = notes && !item.password;
    let card_first = notes_first && in_notes.is_some();
    let enter = if card_first {
        provider(
            COPY_CARD_NUMBER,
            Command::NotesCard(Fetch::CardNumber, item.id.clone()),
        )
    } else if notes_first {
        notes_choice(item)
    } else {
        provider(COPY_PASSWORD, Command::Password(item.id.clone()))
    };
    let mut more = in_notes
        .as_ref()
        .map(|card| notes_card_choices(item, card, !card_first))
        .unwrap_or_default();
    if notes && (card_first || !notes_first) {
        more.push(notes_choice(item));
    }
    ResultItem {
        enter: Some(enter),
        show: notes.then(|| show_choice(item)),
        shift_enter: (!item.username.is_empty())
            .then(|| provider(COPY_USERNAME, Command::Username(item.id.clone()))),
        ctrl_enter: item
            .totp
            .then(|| provider(COPY_TOTP, Command::Totp(item.id.clone()))),
        tab_action: site.map(|site| Choice {
            label: OPEN_SITE.to_string(),
            action: Action::OpenUrl(site.to_string()),
        }),
        more,
        ..row(item, subtitle, Glyph::Globe, score)
    }
}

fn with_folder(line: String, item: &Item) -> String {
    if item.folder.is_empty() {
        line
    } else {
        format!("{line} \u{b7} {}", item.folder)
    }
}

fn note_row(item: &Item, score: i32) -> ResultItem {
    let mut subtitle = with_folder(NOTE_LINE.to_string(), item);
    let (enter, more) = match notes_card::find(item.notes.expose()) {
        Some(card) => {
            subtitle = format!("{subtitle} \u{b7} {}", notes_card_line(&card));
            let number = Command::NotesCard(Fetch::CardNumber, item.id.clone());
            let mut more = notes_card_choices(item, &card, false);
            more.push(notes_choice(item));
            (provider(COPY_CARD_NUMBER, number), more)
        }
        None => (notes_choice(item), Vec::new()),
    };
    ResultItem {
        enter: Some(enter),
        show: Some(show_choice(item)),
        more,
        ..row(item, subtitle, Glyph::Command, score)
    }
}

fn card_row(item: &Item, score: i32) -> ResultItem {
    let line = item.card.clone().unwrap_or_default().line();
    let card = |label: &str, what: Fetch| provider(label, Command::Card(what, item.id.clone()));
    let mut more = vec![
        card(COPY_EXPIRY, Fetch::CardExpiry),
        card(COPY_CODE, Fetch::CardCode),
        card(COPY_HOLDER, Fetch::CardName),
    ];
    if !item.notes.is_empty() {
        more.push(notes_choice(item));
    }
    ResultItem {
        enter: Some(card(COPY_CARD_NUMBER, Fetch::CardNumber)),
        show: Some(show_choice(item)),
        more,
        ..row(item, line, Glyph::Command, score)
    }
}

/// The rows for what is typed after `bw `, best first; every item, by
/// name, for nothing typed.
pub fn item_rows(items: &[Item], text: &str, limit: usize) -> Vec<ResultItem> {
    let mut found: Vec<(i32, &Item)> = items
        .iter()
        .filter_map(|item| score(item, text).map(|score| (score, item)))
        .collect();
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found
        .into_iter()
        .take(limit.max(1))
        .map(|(score, item)| item_row(item, score))
        .collect()
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_command: Command {
        Command::Unlock => to::row("bitwarden.unlock"),
        Command::Retry => to::no(to::LOOKS),
        Command::Password(_) | Command::Username(_) | Command::Totp(_) | Command::Notes(_) | Command::Card(..) | Command::NotesCard(..) | Command::Show(_) => to::row("bitwarden.secrets"),
    }
}
