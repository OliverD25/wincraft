//! Cards. While the vault is unlocked WinCraft keeps only a card's brand
//! and last four digits; the full number, the expiry, the security code and
//! the cardholder's name are read with `bw get item` when the user copies or
//! shows one, and dropped (wiped) right after.

use serde::{Deserialize, Deserializer};

use super::secret::{wipe, Secret};

/// What the palette shows of a card: "Visa · •••• 4242".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brief {
    pub brand: String,
    /// Empty when the card has no number.
    pub last4: String,
}

impl Brief {
    /// The row's second line: "Visa · •••• 4242".
    pub fn line(&self) -> String {
        let brand = if self.brand.trim().is_empty() {
            "Card"
        } else {
            self.brand.trim()
        };
        if self.last4.is_empty() {
            brand.to_string()
        } else {
            format!(
                "{brand} \u{b7} \u{2022}\u{2022}\u{2022}\u{2022} {}",
                self.last4
            )
        }
    }
}

/// The last four digits of the number `bw list items` prints; the number
/// itself is wiped as soon as they are taken.
struct LastFour(String);

impl<'de> Deserialize<'de> for LastFour {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut number = Option::<String>::deserialize(deserializer)?.unwrap_or_default();
        let digits: Vec<char> = number.chars().filter(char::is_ascii_digit).collect();
        let last4 = if digits.len() >= 4 {
            digits[digits.len() - 4..].iter().collect()
        } else {
            String::new()
        };
        wipe(&mut number);
        Ok(LastFour(last4))
    }
}

/// The card part of an item in `bw list items`: only the brand and the last
/// four digits are kept; every other field is skipped unread.
#[derive(Deserialize)]
pub struct RawBrief {
    #[serde(default)]
    brand: Option<String>,
    #[serde(default)]
    number: Option<LastFour>,
}

impl RawBrief {
    pub fn brief(self) -> Brief {
        Brief {
            brand: self.brand.unwrap_or_default(),
            last4: self.number.map(|last| last.0).unwrap_or_default(),
        }
    }
}

/// Every field of one card, read for one copy or one Show window.
#[derive(Debug, Default)]
pub struct Full {
    pub number: Secret,
    /// "MM/YYYY", or empty when the card has no expiry.
    pub expiry: Secret,
    pub code: Secret,
    pub holder: Secret,
}

#[derive(Deserialize)]
struct RawItem {
    #[serde(default)]
    card: Option<RawFull>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFull {
    #[serde(default)]
    cardholder_name: Option<String>,
    #[serde(default)]
    number: Option<String>,
    #[serde(default)]
    exp_month: Option<String>,
    #[serde(default)]
    exp_year: Option<String>,
    #[serde(default)]
    code: Option<String>,
}

/// The card in `bw get item`'s JSON; None when it is not a card.
pub fn full(stdout: &[u8]) -> Option<Full> {
    let raw: RawItem = serde_json::from_slice(stdout).ok()?;
    let card = raw.card?;
    let mut month = card.exp_month.unwrap_or_default();
    let mut year = card.exp_year.unwrap_or_default();
    let expiry = expiry(&month, &year);
    wipe(&mut month);
    wipe(&mut year);
    Some(Full {
        number: secret(card.number),
        expiry: Secret::new(expiry),
        code: secret(card.code),
        holder: secret(card.cardholder_name),
    })
}

/// The text as a secret, its untrimmed copy wiped.
fn secret(text: Option<String>) -> Secret {
    let mut text = text.unwrap_or_default();
    let trimmed = text.trim().to_string();
    wipe(&mut text);
    Secret::new(trimmed)
}

/// "MM/YYYY" from Bitwarden's month ("1" or "01") and year ("2027" or
/// "27"); empty when either is missing.
pub fn expiry(month: &str, year: &str) -> String {
    let (month, year) = (month.trim(), year.trim());
    if month.is_empty() || year.is_empty() {
        return String::new();
    }
    let month = if month.len() == 1 {
        format!("0{month}")
    } else {
        month.to_string()
    };
    let year = if year.len() == 2 {
        format!("20{year}")
    } else {
        year.to_string()
    };
    format!("{month}/{year}")
}
