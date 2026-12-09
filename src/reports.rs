//! Report aggregation and CSV export. Reports are derived from the entry list
//! every time they are shown; nothing about a report is persisted.

use std::collections::HashMap;

use chrono::{DateTime, Local, NaiveDate, TimeZone, Utc};

use crate::model::{Entry, Kind};
use crate::time_fmt;

/// Hard cap so an all-time chart can never build an unbounded series.
const MAX_DAYS: i64 = 3_650;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Last7Days,
    Last30Days,
    AllTime,
}

impl Period {
    pub fn label(self) -> &'static str {
        match self {
            Period::Last7Days => "Last 7 days",
            Period::Last30Days => "Last 30 days",
            Period::AllTime => "All time",
        }
    }

    pub fn csv_key(self) -> &'static str {
        match self {
            Period::Last7Days => "7d",
            Period::Last30Days => "30d",
            Period::AllTime => "all",
        }
    }

    pub fn days(self) -> Option<i64> {
        match self {
            Period::Last7Days => Some(7),
            Period::Last30Days => Some(30),
            Period::AllTime => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Period::Last7Days => Period::Last30Days,
            Period::Last30Days => Period::AllTime,
            Period::AllTime => Period::Last7Days,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayCount {
    pub date: NaiveDate,
    pub count: u32,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub period: Period,
    pub completed: u32,
    pub previous_completed: Option<u32>,
    pub still_open: u32,
    pub open_older_than_week: u32,
    pub notes_written: u32,
    pub previous_notes: Option<u32>,
    pub average_secs: Option<i64>,
    pub previous_average_secs: Option<i64>,
    pub days: Vec<DayCount>,
    pub first_entry: Option<NaiveDate>,
}

impl Report {
    pub fn total_completed(&self) -> u32 {
        self.days.iter().map(|day| day.count).sum()
    }

    /// `+6 vs previous 7 days` style delta, or `since 5 Dec` for all time.
    pub fn delta_line(&self, current: u32, previous: Option<u32>) -> String {
        let Some(previous) = previous else {
            return match self.first_entry {
                Some(date) => format!("since {}", date.format("%-d %b")),
                None => "all time".to_owned(),
            };
        };
        let suffix = match self.period {
            Period::Last7Days => "vs previous 7 days",
            Period::Last30Days => "vs previous 30 days",
            Period::AllTime => "all time",
        };
        if current == previous {
            format!("no change {suffix}")
        } else if current > previous {
            format!("+{} {suffix}", current - previous)
        } else {
            format!("-{} {suffix}", previous - current)
        }
    }

    pub fn average_delta_line(&self) -> String {
        let Some(current) = self.average_secs else {
            return "nothing completed yet".to_owned();
        };
        if self.period == Period::AllTime {
            return format!("across {} completed", self.completed);
        }
        let Some(previous) = self.previous_average_secs else {
            return "no earlier period".to_owned();
        };
        let suffix = match self.period {
            Period::Last7Days => "vs previous 7 days",
            Period::Last30Days => "vs previous 30 days",
            Period::AllTime => "all time",
        };
        let delta = time_fmt::signed_duration(current - previous);
        if delta == "no change" {
            format!("no change {suffix}")
        } else {
            format!("{delta} {suffix}")
        }
    }
}

pub fn build(entries: &[Entry], period: Period, now: DateTime<Local>) -> Report {
    let today = now.date_naive();
    let first_entry = entries
        .iter()
        .map(|entry| local_date(entry.created_at))
        .min()
        .map(|date| date.min(today));

    let earliest_activity = entries
        .iter()
        .filter_map(|entry| entry.done_at)
        .map(local_date)
        .chain(first_entry)
        .min();

    let requested_start = match period {
        Period::Last7Days => today - chrono::Duration::days(6),
        Period::Last30Days => today - chrono::Duration::days(29),
        Period::AllTime => earliest_activity.unwrap_or(today),
    };
    let window_start = requested_start.max(today - chrono::Duration::days(MAX_DAYS));
    let window_start_at = start_of_day(window_start);
    let previous_start_at = window_start_at - (now - window_start_at);
    let has_previous = period != Period::AllTime;

    let in_window = |moment: DateTime<Utc>| {
        let local = moment.with_timezone(&Local);
        local >= window_start_at && local <= now
    };
    let in_previous = |moment: DateTime<Utc>| {
        let local = moment.with_timezone(&Local);
        local >= previous_start_at && local < window_start_at
    };

    let mut completed = 0_u32;
    let mut previous_completed = 0_u32;
    let mut notes_written = 0_u32;
    let mut previous_notes = 0_u32;
    let mut durations = Vec::new();
    let mut previous_durations = Vec::new();
    let mut still_open = 0_u32;
    let mut open_older_than_week = 0_u32;
    let mut per_day: HashMap<NaiveDate, u32> = HashMap::new();

    let week_ago = now - chrono::Duration::days(7);

    for entry in entries {
        match entry.kind {
            Kind::Todo => {
                if let Some(done_at) = entry.done_at {
                    if in_window(done_at) {
                        completed += 1;
                        durations.push(elapsed_secs(entry.created_at, done_at));
                        *per_day.entry(local_date(done_at)).or_default() += 1;
                    } else if has_previous && in_previous(done_at) {
                        previous_completed += 1;
                        previous_durations.push(elapsed_secs(entry.created_at, done_at));
                    }
                }
                if !entry.done {
                    still_open += 1;
                    if entry.created_at.with_timezone(&Local) < week_ago {
                        open_older_than_week += 1;
                    }
                }
            }
            Kind::Note => {
                if in_window(entry.created_at) {
                    notes_written += 1;
                } else if has_previous && in_previous(entry.created_at) {
                    previous_notes += 1;
                }
            }
        }
    }

    let mut days = Vec::new();
    let mut date = window_start;
    while date <= today {
        let count = per_day.get(&date).copied().unwrap_or(0);
        days.push(DayCount { date, count });
        date += chrono::Duration::days(1);
    }

    Report {
        period,
        completed,
        previous_completed: has_previous.then_some(previous_completed),
        still_open,
        open_older_than_week,
        notes_written,
        previous_notes: has_previous.then_some(previous_notes),
        average_secs: mean(&durations),
        previous_average_secs: mean(&previous_durations),
        days,
        first_entry,
    }
}

/// RFC 4180 rows: CRLF, comma-separated, quoted where needed.
pub fn csv(report: &Report, now: DateTime<Local>) -> String {
    let mut out = String::new();
    push_row(&mut out, &["report".to_owned(), "entries".to_owned()]);
    push_row(
        &mut out,
        &["period".to_owned(), report.period.label().to_owned()],
    );
    push_row(
        &mut out,
        &["period_key".to_owned(), report.period.csv_key().to_owned()],
    );
    push_row(
        &mut out,
        &[
            "generated".to_owned(),
            now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        ],
    );
    push_row(
        &mut out,
        &["completed".to_owned(), report.completed.to_string()],
    );
    push_row(
        &mut out,
        &["still_open".to_owned(), report.still_open.to_string()],
    );
    push_row(
        &mut out,
        &["notes_written".to_owned(), report.notes_written.to_string()],
    );
    push_row(
        &mut out,
        &[
            "average_time_to_done".to_owned(),
            report
                .average_secs
                .map(time_fmt::duration_compact)
                .unwrap_or_default(),
        ],
    );
    push_row(&mut out, &["date".to_owned(), "completed".to_owned()]);
    for day in &report.days {
        push_row(&mut out, &[day.date.to_string(), day.count.to_string()]);
    }
    out
}

fn push_row(out: &mut String, fields: &[String]) {
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&escape(field));
    }
    out.push_str("\r\n");
}

fn escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

fn local_date(moment: DateTime<Utc>) -> NaiveDate {
    moment.with_timezone(&Local).date_naive()
}

fn start_of_day(date: NaiveDate) -> DateTime<Local> {
    let midnight = date.and_hms_opt(0, 0, 0).expect("midnight is valid");
    Local
        .from_local_datetime(&midnight)
        .earliest()
        .unwrap_or_else(|| Local.from_utc_datetime(&midnight))
}

fn elapsed_secs(created_at: DateTime<Utc>, done_at: DateTime<Utc>) -> i64 {
    (done_at - created_at).num_seconds().max(0)
}

fn mean(values: &[i64]) -> Option<i64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<i64>() / values.len() as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Kind;

    fn now() -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 5, 12, 12, 0, 0)
            .single()
            .expect("valid local noon")
    }

    fn todo(id: &str, created_hours_ago: i64, done_hours_ago: Option<i64>) -> Entry {
        let now = now();
        Entry {
            id: id.to_owned(),
            text: format!("entry {id}"),
            kind: Kind::Todo,
            done: done_hours_ago.is_some(),
            created_at: (now - chrono::Duration::hours(created_hours_ago)).to_utc(),
            done_at: done_hours_ago.map(|hours| (now - chrono::Duration::hours(hours)).to_utc()),
        }
    }

    fn note(id: &str, created_hours_ago: i64) -> Entry {
        let now = now();
        Entry {
            id: id.to_owned(),
            text: format!("note {id}"),
            kind: Kind::Note,
            done: false,
            created_at: (now - chrono::Duration::hours(created_hours_ago)).to_utc(),
            done_at: None,
        }
    }

    #[test]
    fn seven_day_window_excludes_older_completions() {
        let entries = vec![
            todo("recent", 5, Some(1)),
            todo("old", 24 * 20, Some(24 * 10)),
        ];

        let week = build(&entries, Period::Last7Days, now());
        assert_eq!(week.completed, 1);
        assert_eq!(week.previous_completed, Some(1));

        let month = build(&entries, Period::Last30Days, now());
        assert_eq!(month.completed, 2);
        assert_eq!(month.previous_completed, Some(0));

        let all = build(&entries, Period::AllTime, now());
        assert_eq!(all.completed, 2);
        assert_eq!(all.previous_completed, None);
    }

    #[test]
    fn counters_cover_open_notes_and_average() {
        let entries = vec![
            todo("a", 4, Some(1)),
            todo("b", 9, Some(3)),
            todo("open", 24 * 10, None),
            note("n", 2),
            note("old-note", 24 * 40),
        ];

        let report = build(&entries, Period::Last7Days, now());
        assert_eq!(report.completed, 2);
        assert_eq!(report.notes_written, 1);
        assert_eq!(report.still_open, 1);
        assert_eq!(report.open_older_than_week, 1);
        // (3h + 6h) / 2
        assert_eq!(report.average_secs, Some((3 * 3_600 + 6 * 3_600) / 2));
    }

    #[test]
    fn chart_has_one_column_per_day_and_sums_to_completed() {
        let entries = vec![todo("a", 30, Some(1)), todo("b", 30, Some(25))];

        for period in [Period::Last7Days, Period::Last30Days, Period::AllTime] {
            let report = build(&entries, period, now());
            let expected_days = match period {
                Period::Last7Days => 7,
                Period::Last30Days => 30,
                Period::AllTime => report.days.len(),
            };
            assert!(!report.days.is_empty());
            if period != Period::AllTime {
                assert_eq!(report.days.len(), expected_days);
            }
            assert_eq!(report.total_completed(), report.completed);
            assert_eq!(report.days.last().unwrap().date, now().date_naive());
        }
    }

    #[test]
    fn all_time_copy_references_the_first_entry() {
        let entries = vec![todo("a", 4, Some(1))];
        let report = build(&entries, Period::AllTime, now());
        assert_eq!(
            report.delta_line(report.completed, report.previous_completed),
            format!("since {}", now().date_naive().format("%-d %b"))
        );
        assert_eq!(report.average_delta_line(), "across 1 completed");
    }

    #[test]
    fn csv_is_rfc4180_with_a_header_and_one_row_per_day() {
        let entries = vec![todo("a", 5, Some(1))];
        let report = build(&entries, Period::Last7Days, now());
        let text = csv(&report, now());

        assert!(text.ends_with("\r\n"));
        assert!(text.starts_with("report,entries\r\n"));
        assert!(text.contains("\r\nperiod,Last 7 days\r\n"));
        assert!(text.contains("\r\nperiod_key,7d\r\n"));
        assert!(text.contains("\r\ncompleted,1\r\n"));
        assert!(text.contains("\r\ndate,completed\r\n"));
        let day_rows = text
            .lines()
            .skip_while(|line| *line != "date,completed")
            .skip(1)
            .count();
        assert_eq!(day_rows, report.days.len());
        // Values are all plain; quoting must not be added unnecessarily.
        assert!(!text.contains('"'));
    }
}
