//! The figures on the overview. They are worked out here so they can be tested; the screen
//! only draws them.

use std::collections::BTreeMap;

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
    /// How many applications go out on a day, for the box plot.
    pub per_day: PerDay,
    /// How long answers take: applied to an interview, applied to a rejection without an
    /// interview, and the last interview to a rejection.
    pub answers: Vec<Answer>,
}

/// The calendar days from `from` to `to`, as the median over the applications counted.
#[derive(Debug, Serialize)]
pub struct Answer {
    pub from: &'static str,
    pub to: &'static str,
    /// None when no application has taken this step yet.
    pub median: Option<f64>,
    pub ids: Vec<String>,
}

/// Applications per day, every calendar day in German time, over the period. A day
/// without any counts as 0.
#[derive(Debug, Default, Serialize)]
pub struct PerDay {
    pub days: usize,
    pub with_none: usize,
    /// The middle half runs from `low` to `high`.
    pub low: f64,
    pub median: f64,
    pub high: f64,
    /// The furthest days within one and a half box widths of the box.
    pub whisker_low: usize,
    pub whisker_high: usize,
    /// Days beyond the whiskers: how many applications, on how many days. Fewest first.
    pub outliers: Vec<Outlier>,
    /// The busiest day of all time, so every period shares one scale.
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
        let day = crate::dates::parse(&today).expect("today is a date");
        let monday = day - Days::new(u64::from(day.weekday().num_days_from_monday()));
        // Each applied date read once, for the week, the calendar and the box plot.
        let mut by_day: BTreeMap<NaiveDate, Vec<String>> = BTreeMap::new();
        for app in &apps {
            if let Some(date) = applied(app) {
                by_day.entry(date).or_default().push(app.id.clone());
            }
        }
        let between = |from: NaiveDate, to: NaiveDate| by_day.range(from..to).map(|(_, ids)| ids.len()).sum::<usize>();
        let first = monday - Days::new(7 * WEEKS_BACK);
        let days = first
            .iter_days()
            .take_while(|date| *date <= day)
            .map(|date| Day { date: date.format("%Y-%m-%d").to_string(), ids: by_day.get(&date).cloned().unwrap_or_default() })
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
            per_day: per_day(&by_day, since, day),
            answers: answers(&in_period),
        })
    }
}

fn applied(app: &Application) -> Option<NaiveDate> {
    app.applied_date.as_deref().and_then(crate::dates::parse)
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

/// When `app` reached `status`: its newest timeline entry for it, or else its status date. Old
/// records brought in from the first app may carry only the status date.
fn reached_on(app: &Application, status: &str) -> Option<NaiveDate> {
    let entry = app.events.iter().filter(|e| e.status == status).map(|e| e.date.as_str()).max();
    let date = entry.or_else(|| app.status_date.as_deref().filter(|_| app.status == status))?;
    crate::dates::parse(date)
}

/// One answer time while it is counted: from, to, and each application with its days.
type Step = (&'static str, &'static str, Vec<(String, i64)>);

fn answers(apps: &[&Application]) -> Vec<Answer> {
    let mut steps: [Step; 3] =
        [("applied", "interview", Vec::new()), ("applied", "rejected", Vec::new()), ("interview", "rejected", Vec::new())];
    for app in apps {
        let Some(sent) = applied(app) else { continue };
        let interviews: Vec<NaiveDate> = INTERVIEWS.iter().filter_map(|status| reached_on(app, status)).collect();
        let rejected = reached_on(app, "rejected").filter(|_| app.status == "rejected");
        let mut add = |step: usize, from: NaiveDate, to: NaiveDate| {
            let days = (to - from).num_days();
            if days >= 0 {
                steps[step].2.push((app.id.clone(), days));
            }
        };
        if let Some(first) = interviews.iter().min() {
            add(0, sent, *first);
        }
        match (rejected, interviews.iter().filter(|date| Some(**date) <= rejected).max()) {
            (Some(rejected), None) if interviews.is_empty() => add(1, sent, rejected),
            (Some(rejected), Some(last)) => add(2, *last, rejected),
            _ => {}
        }
    }
    steps
        .into_iter()
        .map(|(from, to, taken)| {
            let mut days: Vec<usize> = taken.iter().map(|(_, days)| *days as usize).collect();
            days.sort_unstable();
            let median = (!days.is_empty()).then(|| quantile(&days, 0.5));
            Answer { from, to, median, ids: taken.into_iter().map(|(id, _)| id).collect() }
        })
        .collect()
}

/// From the first applied date, or the period's first day if later, to today.
fn per_day(by_day: &BTreeMap<NaiveDate, Vec<String>>, since: Option<NaiveDate>, today: NaiveDate) -> PerDay {
    let tally = |from: NaiveDate| -> Vec<usize> {
        from.iter_days().take_while(|date| *date <= today).map(|date| by_day.get(&date).map_or(0, Vec::len)).collect()
    };
    let Some(first) = by_day.keys().next().copied().filter(|first| *first <= today) else {
        return PerDay::default();
    };
    let busiest = tally(first).into_iter().max().unwrap_or(0);
    let from = since.map_or(first, |since| since.max(first));
    let mut values = tally(from);
    values.sort_unstable();
    if values.is_empty() {
        return PerDay { busiest, ..PerDay::default() };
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
        days: values.len(),
        with_none: values.iter().filter(|value| **value == 0).count(),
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
