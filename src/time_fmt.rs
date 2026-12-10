//! Human-facing time formatting. All durations are clamped at zero so a
//! clock change can never render a negative age.

use chrono::{DateTime, Datelike, Local, Utc};

use crate::settings::Clock;

fn elapsed(from: DateTime<Utc>, now: DateTime<Utc>) -> i64 {
    (now - from).num_seconds().max(0)
}

/// Compact age used by todo rows: `now`, `2m`, `3h`, `5d`, `2w`.
pub fn age(from: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let seconds = elapsed(from, now);
    if seconds < 60 {
        "now".to_owned()
    } else if seconds < 3_600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h", seconds / 3_600)
    } else if seconds < 7 * 86_400 {
        format!("{}d", seconds / 86_400)
    } else {
        format!("{}w", seconds / (7 * 86_400))
    }
}

/// Relative time used by note rows: `just now`, `12m ago`, `3h ago`, `4d ago`.
pub fn relative(from: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let seconds = elapsed(from, now);
    if seconds < 60 {
        "just now".to_owned()
    } else if seconds < 3_600 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h ago", seconds / 3_600)
    } else if seconds < 7 * 86_400 {
        format!("{}d ago", seconds / 86_400)
    } else {
        format!("{}w ago", seconds / (7 * 86_400))
    }
}

/// Archive meta: `done 9:12 AM` today, `done 9 Dec` this year, otherwise with
/// year. The clock only changes today's time.
pub fn done_meta(done_at: DateTime<Utc>, now: DateTime<Local>, clock: Clock) -> String {
    let local = done_at.with_timezone(&Local);
    if local.date_naive() == now.date_naive() {
        let time = match clock {
            Clock::TwelveHour => local.format("%-I:%M %p").to_string(),
            Clock::TwentyFourHour => local.format("%H:%M").to_string(),
        };
        format!("done {time}")
    } else if local.year() == now.year() {
        format!("done {}", local.format("%-d %b"))
    } else {
        format!("done {}", local.format("%-d %b %Y"))
    }
}

/// Compact duration for averages: `42m`, `3h`, `3h 20m`, `2d`, `2d 4h`.
pub fn duration_compact(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds < 60 {
        "under a minute".to_owned()
    } else if seconds < 3_600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        let hours = seconds / 3_600;
        let minutes = (seconds % 3_600) / 60;
        if minutes == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {minutes}m")
        }
    } else {
        let days = seconds / 86_400;
        let hours = (seconds % 86_400) / 3_600;
        if hours == 0 {
            format!("{days}d")
        } else {
            format!("{days}d {hours}h")
        }
    }
}

/// Signed duration for delta lines: `+1h`, `-30m`, or `no change` under a minute.
pub fn signed_duration(seconds: i64) -> String {
    if seconds.abs() < 60 {
        "no change".to_owned()
    } else if seconds > 0 {
        format!("+{}", duration_compact(seconds))
    } else {
        format!("-{}", duration_compact(seconds.abs()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(seconds: i64) -> (DateTime<Utc>, DateTime<Utc>) {
        let now = Utc.with_ymd_and_hms(2026, 5, 12, 9, 30, 0).unwrap();
        (now - chrono::Duration::seconds(seconds), now)
    }

    #[test]
    fn compact_age_buckets() {
        assert_eq!(age(at(0).0, at(0).1), "now");
        assert_eq!(age(at(59).0, at(59).1), "now");
        assert_eq!(age(at(60).0, at(60).1), "1m");
        assert_eq!(age(at(3_600).0, at(3_600).1), "1h");
        assert_eq!(age(at(86_400).0, at(86_400).1), "1d");
        assert_eq!(age(at(14 * 86_400).0, at(14 * 86_400).1), "2w");
    }

    #[test]
    fn relative_sentences() {
        assert_eq!(relative(at(0).0, at(0).1), "just now");
        assert_eq!(relative(at(60).0, at(60).1), "1m ago");
        assert_eq!(relative(at(7_200).0, at(7_200).1), "2h ago");
    }

    #[test]
    fn future_clock_skew_is_clamped() {
        let now = Utc.with_ymd_and_hms(2026, 5, 12, 9, 30, 0).unwrap();
        let future = now + chrono::Duration::hours(3);
        assert_eq!(age(future, now), "now");
        assert_eq!(relative(future, now), "just now");
    }

    #[test]
    fn durations_are_compact() {
        assert_eq!(duration_compact(0), "under a minute");
        assert_eq!(duration_compact(42 * 60), "42m");
        assert_eq!(duration_compact(9 * 3_600), "9h");
        assert_eq!(duration_compact(3 * 3_600 + 20 * 60), "3h 20m");
        assert_eq!(duration_compact(2 * 86_400 + 4 * 3_600), "2d 4h");
    }

    #[test]
    fn signed_durations() {
        assert_eq!(signed_duration(3_600), "+1h");
        assert_eq!(signed_duration(-1_800), "-30m");
        assert_eq!(signed_duration(30), "no change");
    }

    #[test]
    fn archive_time_follows_the_clock_setting() {
        let done_local = Local.with_ymd_and_hms(2026, 5, 12, 13, 4, 0).unwrap();
        let now = Local.with_ymd_and_hms(2026, 5, 12, 18, 0, 0).unwrap();
        assert_eq!(
            done_meta(done_local.to_utc(), now, Clock::TwelveHour),
            "done 1:04 PM"
        );
        assert_eq!(
            done_meta(done_local.to_utc(), now, Clock::TwentyFourHour),
            "done 13:04"
        );
    }
}
