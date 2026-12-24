//! The figures on the overview. They are worked out here so they can be tested; the screen
//! only draws them.

use chrono::{Datelike, Days, NaiveDate};
use serde::Serialize;

use crate::{dates, find::counts, Counts, Result, Store};

/// Whole weeks before this one that the calendar shows.
const WEEKS_BACK: u64 = 51;

#[derive(Debug, Serialize)]
pub struct Overview {
    /// `YYYY-MM-DD`, in German time.
    pub today: String,
    /// Applied from this Monday on.
    pub this_week: usize,
    /// Applied in the whole week before.
    pub last_week: usize,
    pub counts: Counts,
    /// Every day from a Monday 51 weeks back to today, oldest first.
    pub days: Vec<Day>,
}

#[derive(Debug, Serialize)]
pub struct Day {
    /// `YYYY-MM-DD`
    pub date: String,
    /// The applications applied for that day.
    pub ids: Vec<String>,
}

impl Store {
    pub fn overview(&self) -> Result<Overview> {
        let apps = self.list()?;
        let today = dates::today((self.outside.clock)());
        let day = NaiveDate::parse_from_str(&today, "%Y-%m-%d").expect("today is a date");
        let monday = day - Days::new(u64::from(day.weekday().num_days_from_monday()));
        let applied = |app: &crate::Application| {
            app.applied_date.as_deref().and_then(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        };
        let between = |from: NaiveDate, to: NaiveDate| {
            apps.iter().filter_map(applied).filter(|date| *date >= from && *date < to).count()
        };
        let first = monday - Days::new(7 * WEEKS_BACK);
        let days = first
            .iter_days()
            .take_while(|date| *date <= day)
            .map(|date| Day {
                date: date.format("%Y-%m-%d").to_string(),
                ids: apps.iter().filter(|app| applied(app) == Some(date)).map(|app| app.id.clone()).collect(),
            })
            .collect();
        Ok(Overview {
            this_week: between(monday, day + Days::new(1)),
            last_week: between(monday - Days::new(7), monday),
            counts: counts(&apps),
            today,
            days,
        })
    }
}
