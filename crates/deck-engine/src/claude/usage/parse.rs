//! One transcript line to one reply's tokens. Only assistant lines carry a
//! `message.usage`; a cheap text search finds them before serde reads the
//! small usage object. A line of another shape, or a broken one, is no
//! reply: it is skipped, never an error.

use serde::Deserialize;

pub use crate::agent::tokens::Tokens;
use crate::time::timestamp_ms;

use super::prices;

/// The start of a line that holds the message's role, model and id.
const HEAD: usize = 800;
const USAGE_KEY: &str = "\"usage\":{";

impl Tokens {
    /// The tokens weighed by the model's price, in dollars. A model the
    /// table does not know weighs as the current Sonnet: a weight to compare
    /// with others, not a price to show.
    pub fn weight(&self, model: &str) -> f64 {
        let rates = prices::of(model);
        let write_1h = self.write_1h.min(self.write);
        let write_5m = self.write - write_1h;
        (self.input as f64 * rates.input
            + self.output as f64 * rates.output
            + self.read as f64 * rates.cache_read
            + write_5m as f64 * rates.write_5m()
            + write_1h as f64 * rates.write_1h())
            / 1_000_000.0
    }
}

/// One reply of Claude, as its line tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The API message id. A reply with several blocks is written as
    /// several lines with the same id and the same usage.
    pub id: Option<String>,
    pub model: String,
    pub at_ms: u64,
    pub tokens: Tokens,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    input_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
    #[serde(default)]
    cache_read_input_tokens: Option<u64>,
    #[serde(default)]
    cache_creation_input_tokens: Option<u64>,
    #[serde(default)]
    cache_creation: Option<Creation>,
}

#[derive(Deserialize)]
struct Creation {
    #[serde(default)]
    ephemeral_1h_input_tokens: Option<u64>,
}

/// The cheap test: could this line be a reply with tokens?
pub fn may_have_usage(line: &str) -> bool {
    line.contains(USAGE_KEY)
}

fn head(line: &str) -> &str {
    let mut end = line.len().min(HEAD);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    &line[..end]
}

fn value_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let from = text.find(key)? + key.len();
    let rest = &text[from..];
    Some(&rest[..rest.find('"')?])
}

/// The reply a line holds; None for any other line, a broken one, or a
/// reply with no tokens (a failed or made-up one).
pub fn reply(line: &str) -> Option<Reply> {
    if !may_have_usage(line) {
        return None;
    }
    let head = head(line);
    if !head.contains("\"role\":\"assistant\"") {
        return None;
    }
    let model = value_after(head, "\"model\":\"")?;
    if model.starts_with('<') {
        return None;
    }
    let id = value_after(head, "\"id\":\"msg_").map(|id| format!("msg_{id}"));
    let at = line.rfind(USAGE_KEY)? + USAGE_KEY.len() - 1;
    let usage = serde_json::Deserializer::from_str(&line[at..])
        .into_iter::<Usage>()
        .next()?
        .ok()?;
    let write = usage.cache_creation_input_tokens.unwrap_or(0);
    let tokens = Tokens {
        input: usage.input_tokens.unwrap_or(0),
        output: usage.output_tokens.unwrap_or(0),
        read: usage.cache_read_input_tokens.unwrap_or(0),
        write,
        write_1h: usage
            .cache_creation
            .and_then(|c| c.ephemeral_1h_input_tokens)
            .unwrap_or(0)
            .min(write),
    };
    if tokens.total() == 0 {
        return None;
    }
    // The line's own time comes after the message, so it is the last one.
    let stamp = line.rfind("\"timestamp\":\"")?;
    let at_ms = timestamp_ms(&line[stamp..])?;
    Some(Reply {
        id,
        model: model.to_string(),
        at_ms,
        tokens,
    })
}
