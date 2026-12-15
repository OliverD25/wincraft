//! The palette's rows behind `bw `: one row for a vault that cannot be
//! searched yet, or the items that match, with the keys that copy from them.

use crate::search::{Action, Choice, Glyph, IconRef, ResultItem};
use crate::ui::fuzzy;

use super::parse::{host_of, web_address, Item};
use super::vault::Phase;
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

/// What a row's `Action::Provider` asks the provider for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Unlock,
    Retry,
    Password(String),
    Username(String),
    Totp(String),
}

impl Command {
    pub fn text(&self) -> String {
        match self {
            Command::Unlock => "unlock".to_string(),
            Command::Retry => "retry".to_string(),
            Command::Password(id) => format!("password:{id}"),
            Command::Username(id) => format!("username:{id}"),
            Command::Totp(id) => format!("totp:{id}"),
        }
    }

    pub fn parse(text: &str) -> Option<Command> {
        match text.split_once(':') {
            Some(("password", id)) => Some(Command::Password(id.to_string())),
            Some(("username", id)) => Some(Command::Username(id.to_string())),
            Some(("totp", id)) => Some(Command::Totp(id.to_string())),
            None if text == "unlock" => Some(Command::Unlock),
            None if text == "retry" => Some(Command::Retry),
            _ => None,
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

/// A match in the name ranks above one in the username or the address.
const NOT_IN_NAME: i32 = 5;

/// How well an item matches what is typed, or None when it does not.
pub fn score(item: &Item, text: &str) -> Option<i32> {
    let text = text.trim();
    let others = [
        Some(item.username.as_str()),
        item.uri.as_deref().and_then(host_of).as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|words| !words.is_empty())
    .filter_map(|words| fuzzy::score(text, words))
    .max()
    .map(|score| score - NOT_IN_NAME);
    fuzzy::score(text, &item.name).max(others)
}

/// The palette's row for an item.
pub fn item_row(item: &Item, score: i32) -> ResultItem {
    let host = item.uri.as_deref().and_then(host_of);
    let subtitle = [Some(item.username.clone()), host]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
    let site = item.uri.as_deref().and_then(web_address);
    ResultItem {
        group: GROUP.to_string(),
        title: item.name.clone(),
        subtitle,
        icon: IconRef::Glyph(Glyph::Globe),
        score,
        enter: Some(provider(COPY_PASSWORD, Command::Password(item.id.clone()))),
        shift_enter: (!item.username.is_empty())
            .then(|| provider(COPY_USERNAME, Command::Username(item.id.clone()))),
        ctrl_enter: item
            .totp
            .then(|| provider(COPY_TOTP, Command::Totp(item.id.clone()))),
        tab_action: site.map(|site| Choice {
            label: OPEN_SITE.to_string(),
            action: Action::OpenUrl(site.to_string()),
        }),
        // No usage_key: the palette would save picks and typed text to disk.
        ..Default::default()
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
