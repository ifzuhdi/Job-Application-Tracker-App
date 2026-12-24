use chrono::{DateTime, Utc};
use chrono_tz::Europe::Berlin;

/// "Today" is the calendar date in German time, as `YYYY-MM-DD`.
pub(crate) fn today(now: DateTime<Utc>) -> String {
    now.with_timezone(&Berlin).format("%Y-%m-%d").to_string()
}
