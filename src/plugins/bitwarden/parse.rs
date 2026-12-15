//! Reading what `bw` prints. From the vault list only the fields the palette
//! shows are kept: never a password, a note, a TOTP secret or any other
//! field. The JSON parser skips those without storing them.

use serde::de::IgnoredAny;
use serde::Deserialize;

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

/// One login of the vault, as much as the palette needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// Empty when the login has none.
    pub username: String,
    /// The first address saved with the login.
    pub uri: Option<String>,
    /// The login has a 2FA (TOTP) secret; the secret itself is not kept.
    pub totp: bool,
}

/// Bitwarden's number for a login; notes, cards and identities have no
/// password to copy.
const LOGIN_TYPE: u8 = 1;

#[derive(Deserialize)]
struct RawItem {
    id: String,
    #[serde(rename = "type")]
    kind: u8,
    #[serde(default)]
    name: String,
    #[serde(default)]
    login: Option<RawLogin>,
}

#[derive(Deserialize)]
struct RawLogin {
    #[serde(default)]
    username: Option<String>,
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

/// The logins in `bw list items`' JSON; None when it is not that list.
pub fn items(stdout: &[u8]) -> Option<Vec<Item>> {
    let raw: Vec<RawItem> = serde_json::from_slice(stdout).ok()?;
    let mut items: Vec<Item> = raw
        .into_iter()
        .filter(|item| item.kind == LOGIN_TYPE && valid_id(&item.id))
        .filter_map(|item| {
            let login = item.login?;
            let uri = login
                .uris
                .unwrap_or_default()
                .into_iter()
                .find_map(|uri| uri.uri.filter(|uri| !uri.trim().is_empty()));
            Some(Item {
                id: item.id,
                name: item.name,
                username: login.username.unwrap_or_default(),
                uri,
                totp: login.totp.is_some(),
            })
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
