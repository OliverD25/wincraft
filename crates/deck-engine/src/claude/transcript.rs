//! What every reader of a Claude Code transcript needs of one line.

/// A copy of an earlier message that Claude Code keeps for its API
/// requests: `{"type":"api-request-blob","sessionId":..,"hash":..,
/// "message":..}`, seen from 2026-11 on. It has no time, and what it
/// holds happened before, so no reader may take its tool calls or task
/// ids as new. Only the line's head is looked at: the copied message
/// comes after it.
pub fn is_request_copy(line: &str) -> bool {
    let mut end = line.len().min(COPY_HEAD);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    line[..end].contains("\"type\":\"api-request-blob\"")
}

/// How much of a line's start holds its top-level type.
pub const COPY_HEAD: usize = 200;

/// The line's `"timestamp":"2026-11-11T08:30:00.123Z"` as Unix ms.
pub fn timestamp_ms(text: &str) -> Option<u64> {
    let key = "\"timestamp\":\"";
    let at = text.find(key)? + key.len();
    let stamp = text.get(at..at + 19)?;
    let num = |from: usize, to: usize| -> Option<i64> { stamp.get(from..to)?.parse().ok() };
    let (year, month, day) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (hour, minute, second) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let millis = text
        .get(at + 19..)
        .and_then(|s| s.strip_prefix('.'))
        .and_then(|s| s.get(..3))
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);
    // Days since 1970-01-01 (the civil-date algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hour * 3600 + minute * 60 + second;
    u64::try_from(secs * 1000 + millis).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timestamp_is_read_as_unix_milliseconds() {
        let at = timestamp_ms("\"timestamp\":\"1970-01-02T00:00:01.250Z\"");
        assert_eq!(at, Some(86_400_000 + 1250));
        assert_eq!(timestamp_ms("\"timestamp\":\"2026-13-01T00:00:00Z\""), None);
        assert_eq!(timestamp_ms("no stamp"), None);
    }
}
