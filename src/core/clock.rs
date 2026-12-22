use std::time::{SystemTime, UNIX_EPOCH};

use deck_engine::time::{days_from_civil, iso_with_offset, MONTHS};

use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::Storage::FileSystem::FileTimeToLocalFileTime;
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};
use windows_sys::Win32::System::Time::FileTimeToSystemTime;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

pub use deck_engine::time::{day_and_time, now_ms, parse_iso, LocalTime};

/// After this long with no key or mouse input, moving things on screen
/// stand still: nobody is watching them.
pub const WATCHED_MS: u64 = 60_000;

/// How long ago the user last pressed a key or moved the mouse, in ms.
/// 0 when Windows cannot tell, so nothing waits on a failed call.
pub fn input_idle_ms() -> u64 {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return 0;
    }
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount() };
    u64::from(now.wrapping_sub(info.dwTime))
}

/// Milliseconds since Windows started, for timing that must not jump when
/// the user changes the clock.
pub fn tick_ms() -> u64 {
    unsafe { GetTickCount64() }
}

/// Local wall-clock time as "14:02", for "updated 14:02" in the store.
pub fn now_hours_minutes() -> String {
    let mut now: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut now) };
    format!("{:02}:{:02}", now.wHour, now.wMinute)
}

/// A moment as the local date "21 Sep", for "the cached copy from 21 Sep".
pub fn day_month(time: SystemTime) -> String {
    let Some(local) = local_system_time(time) else {
        return String::from("an earlier visit");
    };
    let month = MONTHS
        .get(usize::from(local.wMonth).saturating_sub(1))
        .copied()
        .unwrap_or("");
    format!("{} {month}", local.wDay)
}

/// Unix seconds as local time; None before 1970 or when Windows cannot say.
pub fn local(unix: i64) -> Option<LocalTime> {
    let seconds = u64::try_from(unix).ok()?;
    let local = local_system_time(UNIX_EPOCH + std::time::Duration::from_secs(seconds))?;
    Some(LocalTime {
        year: local.wYear,
        month: local.wMonth,
        day: local.wDay,
        hour: local.wHour,
        minute: local.wMinute,
    })
}

/// The local month of a moment as one number, 202610 for October 2026,
/// so "this month" can be compared; 0 when it cannot be read.
pub fn month_key(unix: i64) -> u32 {
    local(unix).map_or(0, |time| u32::from(time.year) * 100 + u32::from(time.month))
}

/// `day_and_time` for a moment in unix seconds, against the clock now.
pub fn when(unix: i64, now: i64) -> String {
    match (local(unix), local(now), local(now - 86_400)) {
        (Some(then), Some(today), Some(yesterday)) => day_and_time(then, today, yesterday),
        _ => "earlier".to_string(),
    }
}

/// A moment as local time with its UTC offset, "2026-09-25T02:48:11+03:00",
/// for files a person may open: it reads as the clock on the wall and is
/// still one exact moment.
pub fn local_iso(time: SystemTime) -> String {
    let secs = unix_seconds(time);
    let offset = local_system_time(time)
        .map(|local| {
            let local_secs = days_from_civil(
                i64::from(local.wYear),
                u32::from(local.wMonth),
                u32::from(local.wDay),
            ) * 86_400
                + i64::from(local.wHour) * 3600
                + i64::from(local.wMinute) * 60
                + i64::from(local.wSecond);
            // Time zones are whole minutes; rounding absorbs the second
            // that can tick over between the two readings.
            (local_secs - secs + 30).div_euclid(60) * 60
        })
        .unwrap_or(0);
    iso_with_offset(secs, offset)
}

fn unix_seconds(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs() as i64)
        .unwrap_or(0)
}

/// FILETIME counts 100 ns steps since 1601; the Unix epoch is 11,644,473,600
/// seconds after that.
fn local_system_time(time: SystemTime) -> Option<SYSTEMTIME> {
    let since_unix = time.duration_since(UNIX_EPOCH).ok()?;
    let ticks = (since_unix.as_secs() + 11_644_473_600) * 10_000_000
        + u64::from(since_unix.subsec_nanos() / 100);
    let utc = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut local: FILETIME = unsafe { std::mem::zeroed() };
    if unsafe { FileTimeToLocalFileTime(&utc, &mut local) } == 0 {
        return None;
    }
    let mut out: SYSTEMTIME = unsafe { std::mem::zeroed() };
    if unsafe { FileTimeToSystemTime(&local, &mut out) } == 0 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_moment_formats_as_day_and_month() {
        // 2026-09-21 14:13 UTC is in September in every time zone.
        let moment = UNIX_EPOCH + std::time::Duration::from_secs(1_790_000_000);
        let text = day_month(moment);
        assert!(text.ends_with("Sep"), "{text}");
    }

    #[test]
    fn moments_format_as_iso_8601_with_their_offset() {
        assert_eq!(
            iso_with_offset(1_790_000_000, 3 * 3600),
            "2026-09-21T17:13:20+03:00"
        );
        assert_eq!(
            iso_with_offset(1_790_000_000, -(5 * 3600 + 30 * 60)),
            "2026-09-21T08:43:20-05:30"
        );
        assert_eq!(iso_with_offset(951_782_400, 0), "2000-02-29T00:00:00+00:00");
        // Crossing midnight moves the date too.
        assert_eq!(iso_with_offset(0, 2 * 3600), "1970-01-01T02:00:00+02:00");
        assert_eq!(iso_with_offset(0, -3600), "1969-12-31T23:00:00-01:00");
    }

    #[test]
    fn the_local_time_now_reads_back_as_now() {
        let now = SystemTime::now();
        let text = local_iso(now);
        assert_eq!(text.len(), 25, "{text}");
        assert_eq!(parse_iso(&text), Some(unix_seconds(now)));
    }

    #[test]
    fn a_month_key_orders_months() {
        // 2026-09-21 14:13 UTC is in September in every time zone.
        assert_eq!(month_key(1_790_000_000), 202609);
        assert_eq!(month_key(-5), 0);
        assert!(when(1_790_000_000, 1_790_000_000).starts_with("Today, "));
    }

    #[test]
    fn the_clock_reads_as_hours_and_minutes() {
        let text = now_hours_minutes();
        assert_eq!(text.len(), 5);
        assert_eq!(&text[2..3], ":");
    }
}
