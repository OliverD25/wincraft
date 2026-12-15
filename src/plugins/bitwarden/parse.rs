//! Reading what `bw` prints. From the vault list only the fields the palette
//! shows and searches are kept: the name, username, first address, folder,
//! notes, and a card's brand and last four digits. Never a password, a TOTP
//! secret, a full card number or code: the parser skips or wipes those.

use std::collections::HashMap;

use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer};

use super::card::{Brief, RawBrief};
use super::secret::{wipe, Secret};

/// What `bw status` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// "unauthenticated": nobody signed in with `bw login`.
    SignedOut,
    Locked,
    Unlocked,
}

#[derive(Deserialize)]
struct RawStatus {
    status: String,
}

/// The status in `bw status`'s JSON; None for anything else.
pub fn status(stdout: &[u8]) -> Option<Status> {
    let text = String::from_utf8_lossy(stdout);
    // A line printed before the JSON, such as an update note, is skipped.
    let json = &text[text.find('{')?..];
    let raw: RawStatus = serde_json::from_str(json.trim()).ok()?;
    match raw.status.as_str() {
        "unauthenticated" => Some(Status::SignedOut),
        "locked" => Some(Status::Locked),
        "unlocked" => Some(Status::Unlocked),
        _ => None,
    }
}

/// What kind of vault item a row stands for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Login,
    Note,
    Card,
}

/// One item of the vault, as much as the palette needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// Empty when the login has none.
    pub username: String,
    /// The first address saved with the login.
    pub uri: Option<String>,
    /// The login has a 2FA (TOTP) secret; the secret itself is not kept.
    pub totp: bool,
    /// The login has a password; the password itself is not kept.
    pub password: bool,
    /// The folder's name; empty for none.
    pub folder: String,
    /// Kept for search and for "Copy notes"; wiped when the vault locks.
    pub notes: Secret,
    /// A card's brand and last four digits.
    pub card: Option<Brief>,
}

/// Bitwarden's numbers for the kinds WinCraft lists. Identities (4) are
/// left out: they have many fields and nothing one key could copy.
const LOGIN_TYPE: u8 = 1;
const NOTE_TYPE: u8 = 2;
const CARD_TYPE: u8 = 3;

/// Whether a text field had any text; the text itself is wiped at once.
struct Present(bool);

impl<'de> Deserialize<'de> for Present {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut text = Option::<String>::deserialize(deserializer)?.unwrap_or_default();
        let present = !text.is_empty();
        wipe(&mut text);
        Ok(Present(present))
    }
}

#[derive(Deserialize)]
struct RawItem {
    id: String,
    #[serde(rename = "type")]
    kind: u8,
    #[serde(default)]
    name: String,
    #[serde(default, rename = "folderId")]
    folder_id: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    login: Option<RawLogin>,
    #[serde(default)]
    card: Option<RawBrief>,
}

#[derive(Deserialize)]
struct RawLogin {
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    password: Option<Present>,
    #[serde(default)]
    uris: Option<Vec<RawUri>>,
    #[serde(default)]
    totp: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct RawUri {
    #[serde(default)]
    uri: Option<String>,
}

#[derive(Deserialize)]
struct RawFolder {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: String,
}

/// Folder names by id, from `bw list folders`' JSON; None when it is not
/// that list. "No Folder", which has no id, is left out.
pub fn folders(stdout: &[u8]) -> Option<HashMap<String, String>> {
    let raw: Vec<RawFolder> = serde_json::from_slice(stdout).ok()?;
    Some(
        raw.into_iter()
            .filter_map(|folder| Some((folder.id?, folder.name)))
            .collect(),
    )
}

/// The logins, notes and cards in `bw list items`' JSON, with their folder
/// names from `folders`; None when it is not that list.
pub fn items(stdout: &[u8], folders: &HashMap<String, String>) -> Option<Vec<Item>> {
    let raw: Vec<RawItem> = serde_json::from_slice(stdout).ok()?;
    let mut items: Vec<Item> = raw
        .into_iter()
        .filter(|item| valid_id(&item.id))
        .filter_map(|item| {
            let mut kept = Item {
                id: item.id,
                name: item.name,
                folder: item
                    .folder_id
                    .and_then(|id| folders.get(&id).cloned())
                    .unwrap_or_default(),
                notes: Secret::new(item.notes.unwrap_or_default()),
                ..Item::default()
            };
            match item.kind {
                LOGIN_TYPE => {
                    let login = item.login?;
                    kept.username = login.username.unwrap_or_default();
                    kept.uri = login
                        .uris
                        .unwrap_or_default()
                        .into_iter()
                        .find_map(|uri| uri.uri.filter(|uri| !uri.trim().is_empty()));
                    kept.totp = login.totp.is_some();
                    kept.password = login.password.is_some_and(|present| present.0);
                }
                NOTE_TYPE => kept.kind = Kind::Note,
                CARD_TYPE => {
                    kept.kind = Kind::Card;
                    kept.card = Some(item.card.map(RawBrief::brief).unwrap_or_default());
                }
                _ => return None,
            }
            Some(kept)
        })
        .collect();
    items.sort_by_key(|item| item.name.to_lowercase());
    Some(items)
}

/// Only an id like Bitwarden's (letters, digits and dashes) is passed to
/// `bw` as an argument.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The host of an address, for the row's second line: "github.com" for
/// "https://www.github.com/login". An address saved without a scheme is
/// read as a host too.
pub fn host_of(uri: &str) -> Option<String> {
    let uri = uri.trim();
    let rest = uri.split_once("://").map_or(uri, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default().to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    (!host.is_empty()).then_some(host)
}

/// The address, when it is one a browser may open: http or https only.
pub fn web_address(uri: &str) -> Option<&str> {
    let uri = uri.trim();
    let lower = uri.to_ascii_lowercase();
    let web = lower.starts_with("https://") || lower.starts_with("http://");
    (web && host_of(uri).is_some()).then_some(uri)
}
