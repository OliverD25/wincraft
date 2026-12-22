//! Unix time and calendar dates. The local time zone is not known here:
//! the caller asks its system for it.

use std::time::{SystemTime, UNIX_EPOCH};

/// Now in Unix milliseconds.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

/// The months as their three-letter names.
/// A local day (days since 1970-01-01 in local time) and hour.
pub type Slot = (i32, u8);

pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A moment's local date and time, for words like "Today, 09:12".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

/// "Today, 09:12", "Yesterday, 18:40" or "21 Sep, 09:12".
pub fn day_and_time(then: LocalTime, today: LocalTime, yesterday: LocalTime) -> String {
    let same_day =
        |a: LocalTime, b: LocalTime| (a.year, a.month, a.day) == (b.year, b.month, b.day);
    let day = if same_day(then, today) {
        "Today".to_string()
    } else if same_day(then, yesterday) {
        "Yesterday".to_string()
    } else {
        let month = MONTHS
            .get(usize::from(then.month).saturating_sub(1))
            .copied()
            .unwrap_or("");
        format!("{} {month}", then.day)
    };
    format!("{day}, {:02}:{:02}", then.hour, then.minute)
}

pub fn iso_with_offset(secs: i64, offset: i64) -> String {
    let local = secs + offset;
    let (year, month, day) = civil_from_days(local.div_euclid(86_400));
    let rest = local.rem_euclid(86_400);
    let sign = if offset < 0 { '-' } else { '+' };
    let zone = offset.abs() / 60;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60,
        zone / 60,
        zone % 60
    )
}

/// A JSON line's `"timestamp":"2026-11-11T08:30:00.123Z"` as Unix ms.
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

/// Reads a time written by `local_iso`, or the UTC form with `Z` that older
/// files have, as seconds since 1970.
pub fn parse_iso(text: &str) -> Option<i64> {
    let text = text.trim();
    let stamp = text.get(..19)?;
    let zone = text.get(19..)?;
    let bytes = stamp.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' || bytes[13] != b':' {
        return None;
    }
    if bytes[16] != b':' {
        return None;
    }
    let number = |text: &str| -> Option<i64> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        text.parse().ok()
    };
    let year = number(&stamp[0..4])?;
    let month = number(&stamp[5..7])?;
    let day = number(&stamp[8..10])?;
    let hour = number(&stamp[11..13])?;
    let minute = number(&stamp[14..16])?;
    let second = number(&stamp[17..19])?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    let offset = match zone {
        "Z" => 0,
        _ if zone.len() == 6 && zone.as_bytes()[3] == b':' => {
            let sign = match zone.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            sign * (number(zone.get(1..3)?)? * 3600 + number(zone.get(4..6)?)? * 60)
        }
        _ => return None,
    };
    Some(
        days_from_civil(year, month as u32, day as u32) * 86_400
            + hour * 3600
            + minute * 60
            + second
            - offset,
    )
}

/// Howard Hinnant's days-to-date algorithm for the proleptic Gregorian
/// calendar; the same one build.rs uses for the build date.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The inverse of `civil_from_days`, from the same source.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let month = i64::from(month);
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The local day number of a local date: days since 1970-01-01.
pub fn day_number(year: i32, month: u32, day: u32) -> i32 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = month as i32;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The weekday of a day number, 0 for Monday.
pub fn weekday(day: i32) -> u32 {
    // 1970-01-01 was a Thursday.
    (day + 3).rem_euclid(7) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_days_count_from_1970_and_know_the_weekday() {
        assert_eq!(day_number(1970, 1, 1), 0);
        assert_eq!(day_number(2026, 11, 18), 20_775);
        assert_eq!(weekday(day_number(2026, 11, 18)), 2, "a Wednesday");
    }

    #[test]
    fn both_the_new_and_the_old_form_read_back_as_the_same_moment() {
        let moment = 1_790_000_000;
        assert_eq!(parse_iso("2026-09-21T14:13:20Z"), Some(moment));
        assert_eq!(parse_iso("2026-09-21T17:13:20+03:00"), Some(moment));
        assert_eq!(parse_iso("2026-09-21T08:43:20-05:30"), Some(moment));
        assert_eq!(parse_iso("2000-02-29T00:00:00+00:00"), Some(951_782_400));
        for offset in [0, 3 * 3600, -8 * 3600, 5 * 3600 + 45 * 60] {
            assert_eq!(parse_iso(&iso_with_offset(moment, offset)), Some(moment));
        }
        for broken in [
            "",
            "t1",
            "2026-09-21 14:13:20Z",
            "2026-13-21T14:13:20Z",
            "2026-09-21T14:13:20",
            "2026-09-21T14:13:20+0300",
            "2026-09-21T14:13:20*03:00",
            "2026-09-2xT14:13:20Z",
        ] {
            assert_eq!(parse_iso(broken), None, "{broken:?}");
        }
    }

    fn at(year: u16, month: u16, day: u16, hour: u16, minute: u16) -> LocalTime {
        LocalTime {
            year,
            month,
            day,
            hour,
            minute,
        }
    }

    #[test]
    fn a_pick_time_reads_as_today_yesterday_or_a_date() {
        let today = at(2026, 10, 26, 12, 0);
        let yesterday = at(2026, 10, 25, 12, 0);
        assert_eq!(
            day_and_time(at(2026, 10, 26, 9, 12), today, yesterday),
            "Today, 09:12"
        );
        assert_eq!(
            day_and_time(at(2026, 10, 25, 18, 40), today, yesterday),
            "Yesterday, 18:40"
        );
        assert_eq!(
            day_and_time(at(2026, 9, 21, 7, 5), today, yesterday),
            "21 Sep, 07:05"
        );
    }

    #[test]
    fn the_timestamp_is_read_as_unix_milliseconds() {
        let at = timestamp_ms("\"timestamp\":\"1970-01-02T00:00:01.250Z\"");
        assert_eq!(at, Some(86_400_000 + 1250));
        assert_eq!(timestamp_ms("\"timestamp\":\"2026-13-01T00:00:00Z\""), None);
        assert_eq!(timestamp_ms("no stamp"), None);
    }
}
