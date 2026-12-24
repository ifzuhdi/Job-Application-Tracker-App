use chrono::{DateTime, Utc};
use chrono_tz::Europe::Berlin;

/// "Today" is the calendar date in German time, as `YYYY-MM-DD`.
pub(crate) fn today(now: DateTime<Utc>) -> String {
    now.with_timezone(&Berlin).format("%Y-%m-%d").to_string()
}

/// The German calendar date of a stored time stamp.
pub(crate) fn day_of(stamp: &str) -> Option<String> {
    DateTime::parse_from_rfc3339(stamp).ok().map(|time| today(time.with_timezone(&Utc)))
}

/// A stored `YYYY-MM-DD` date.
pub(crate) fn parse(date: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()
}

/// Whole days from one `YYYY-MM-DD` date to another, never below zero.
pub(crate) fn days_between(from: &str, to: &str) -> Option<i64> {
    Some((parse(to)? - parse(from)?).num_days().max(0))
}
