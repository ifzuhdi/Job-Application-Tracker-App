//! The figures on the overview. They are worked out here so they can be tested; the screen
//! only draws them.

use chrono::{Datelike, Days, NaiveDate};
use serde::Serialize;

use crate::{find::counts, Application, Counts, Error, Result, Store};

/// Whole weeks before this one that the calendar shows.
const WEEKS_BACK: u64 = 51;
/// Days without an answer after which an application counts as No reply.
pub const NO_REPLY_DAYS: i64 = 60;
/// How many of the longest waits are listed.
const WAITS: usize = 5;
const INTERVIEWS: [&str; 3] = ["interview_1", "interview_2", "interview_3"];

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
    /// How far the applications of the period got, as the Sankey diagram's bands.
    pub flows: Vec<Flow>,
    /// Up to five applications without an answer and under 60 days, longest first.
    pub waits: Vec<Wait>,
    /// Applications without an answer for 60 days or more.
    pub no_reply: Vec<String>,
    /// How many applications go out on a business day, for the box plot.
    pub per_day: PerDay,
}

/// Applications per business day, Monday to Friday in German time, over the period. A day
/// without any counts as 0.
#[derive(Debug, Default, Serialize)]
pub struct PerDay {
    pub business_days: usize,
    pub with_none: usize,
    /// Applications sent on a Saturday or Sunday in the period; not in the box.
    pub weekend: usize,
    /// The middle half runs from `low` to `high`.
    pub low: f64,
    pub median: f64,
    pub high: f64,
    /// The furthest days within one and a half box widths of the box.
    pub whisker_low: usize,
    pub whisker_high: usize,
    /// Days beyond the whiskers: how many applications, on how many days. Fewest first.
    pub outliers: Vec<Outlier>,
    /// The busiest business day of all time, so every period shares one scale.
    pub busiest: usize,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Outlier {
    pub count: usize,
    pub days: usize,
}

#[derive(Debug, Serialize)]
pub struct Day {
    /// `YYYY-MM-DD`
    pub date: String,
    /// The applications applied for that day.
    pub ids: Vec<String>,
}

/// One band: from `applied` or an interview, to the next interview or an end:
/// `accepted`, `open`, `no_reply` or `rejected`.
#[derive(Debug, Serialize)]
pub struct Flow {
    pub from: &'static str,
    pub to: &'static str,
    pub ids: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Wait {
    pub id: String,
    pub days: i64,
}

impl Store {
    /// `period` is `all`, `90` or `30`: the days back from today, by applied date.
    pub fn overview(&self, period: &str) -> Result<Overview> {
        let back = match period {
            "all" => None,
            "90" => Some(90),
            "30" => Some(30),
            _ => return Err(Error::refused("Unknown period")),
        };
        let apps = self.list()?;
        let today = crate::dates::today((self.outside.clock)());
        let day = NaiveDate::parse_from_str(&today, "%Y-%m-%d").expect("today is a date");
        let monday = day - Days::new(u64::from(day.weekday().num_days_from_monday()));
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

        let since = back.map(|back| day - Days::new(back));
        let in_period: Vec<&Application> = apps
            .iter()
            .filter(|app| since.is_none_or(|since| applied(app).is_some_and(|date| date >= since)))
            .collect();

        let mut waiting: Vec<Wait> = apps
            .iter()
            .filter(|app| silent(app))
            .filter_map(|app| Some(Wait { id: app.id.clone(), days: app.waiting_days? }))
            .collect();
        waiting.sort_by_key(|wait| std::cmp::Reverse(wait.days));
        let (no_reply, waits): (Vec<Wait>, Vec<Wait>) = waiting.into_iter().partition(|w| w.days >= NO_REPLY_DAYS);

        Ok(Overview {
            this_week: between(monday, day + Days::new(1)),
            last_week: between(monday - Days::new(7), monday),
            counts: counts(&apps),
            today,
            days,
            flows: flows(&in_period),
            waits: waits.into_iter().take(WAITS).collect(),
            no_reply: no_reply.into_iter().map(|w| w.id).collect(),
            per_day: per_day(&apps, since, day),
        })
    }
}

fn applied(app: &Application) -> Option<NaiveDate> {
    app.applied_date.as_deref().and_then(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
}

/// No answer and never an interview: waiting, or after 60 days No reply.
fn silent(app: &Application) -> bool {
    app.status == "no_answer" && reached(app) == 0
}

/// The furthest interview the timeline or the status shows. A later one passes the earlier.
fn reached(app: &Application) -> usize {
    let level = |status: &str| INTERVIEWS.iter().position(|i| *i == status).map_or(0, |at| at + 1);
    app.events.iter().map(|e| level(&e.status)).chain([level(&app.status)]).max().unwrap_or(0)
}

/// Where an application ends: its status, with a long silence counted as No reply.
fn end(app: &Application) -> &'static str {
    match app.status.as_str() {
        "accepted" => "accepted",
        "rejected" => "rejected",
        _ if silent(app) && app.waiting_days.is_some_and(|days| days >= NO_REPLY_DAYS) => "no_reply",
        _ => "open",
    }
}

fn flows(apps: &[&Application]) -> Vec<Flow> {
    let stages = ["applied", INTERVIEWS[0], INTERVIEWS[1], INTERVIEWS[2]];
    let mut flows: Vec<Flow> = Vec::new();
    let mut add = |from: &'static str, to: &'static str, id: &str| {
        match flows.iter_mut().find(|flow| flow.from == from && flow.to == to) {
            Some(flow) => flow.ids.push(id.to_string()),
            None => flows.push(Flow { from, to, ids: vec![id.to_string()] }),
        }
    };
    for app in apps {
        let level = reached(app);
        for step in 0..level {
            add(stages[step], stages[step + 1], &app.id);
        }
        add(stages[level], end(app), &app.id);
    }
    flows
}

/// From the first applied date, or the period's first day if later, to today.
fn per_day(apps: &[Application], since: Option<NaiveDate>, today: NaiveDate) -> PerDay {
    let dates: Vec<NaiveDate> = apps.iter().filter_map(applied).filter(|date| *date <= today).collect();
    let business = |date: &NaiveDate| date.weekday().num_days_from_monday() < 5;
    let tally = |from: NaiveDate| -> Vec<usize> {
        from.iter_days()
            .take_while(|date| *date <= today)
            .filter(business)
            .map(|date| dates.iter().filter(|applied| **applied == date).count())
            .collect()
    };
    let Some(first) = dates.iter().min().copied() else {
        return PerDay::default();
    };
    let busiest = tally(first).into_iter().max().unwrap_or(0);
    let from = since.map_or(first, |since| since.max(first));
    let mut values = tally(from);
    values.sort_unstable();
    let weekend = dates.iter().filter(|date| **date >= from && !business(date)).count();
    if values.is_empty() {
        return PerDay { weekend, busiest, ..PerDay::default() };
    }
    let (low, median, high) = (quantile(&values, 0.25), quantile(&values, 0.5), quantile(&values, 0.75));
    let reach = 1.5 * (high - low);
    let inside = |value: &&usize| (low - reach..=high + reach).contains(&(**value as f64));
    let mut outliers: Vec<Outlier> = Vec::new();
    for value in values.iter().filter(|value| !inside(value)) {
        match outliers.last_mut() {
            Some(last) if last.count == *value => last.days += 1,
            _ => outliers.push(Outlier { count: *value, days: 1 }),
        }
    }
    PerDay {
        business_days: values.len(),
        with_none: values.iter().filter(|value| **value == 0).count(),
        weekend,
        low,
        median,
        high,
        whisker_low: values.iter().find(inside).copied().unwrap_or(0),
        whisker_high: values.iter().rev().find(inside).copied().unwrap_or(0),
        outliers,
        busiest,
    }
}

/// The value a share of the way along sorted values, between neighbours where it falls between.
fn quantile(sorted: &[usize], share: f64) -> f64 {
    let at = share * (sorted.len() - 1) as f64;
    let (below, above) = (sorted[at.floor() as usize] as f64, sorted[at.ceil() as usize] as f64);
    below + (above - below) * at.fract()
}
