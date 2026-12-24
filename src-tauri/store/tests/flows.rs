mod common;
use common::*;
use std::collections::BTreeMap;
use tempfile::tempdir;
use tracker_store::{Fields, Overview, Store};

/// Wednesday 16 December 2026 in Germany.
fn wednesday() -> chrono::DateTime<chrono::Utc> {
    at(2026, 12, 16, 10, 0)
}

fn applied(store: &mut Store, title: &str, date: &str) -> String {
    store.create(Fields { job_title: title.into(), applied_date: date.into(), ..Default::default() }).unwrap().id
}

/// Each link as "from > to" with the titles that took it, so a test reads like the diagram.
fn links(store: &Store, overview: &Overview) -> BTreeMap<String, Vec<String>> {
    let apps = store.list().unwrap();
    let title = |id: &String| apps.iter().find(|app| &app.id == id).unwrap().job_title.clone();
    overview
        .flows
        .iter()
        .map(|link| {
            let mut titles: Vec<String> = link.ids.iter().map(title).collect();
            titles.sort();
            (format!("{} > {}", link.from, link.to), titles)
        })
        .collect()
}

fn expect(pairs: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    pairs.iter().map(|(link, titles)| (link.to_string(), titles.iter().map(|t| t.to_string()).collect())).collect()
}

#[test]
fn every_application_flows_from_applied_through_its_interviews_to_one_end() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    applied(&mut store, "Open", "2026-12-06");
    let rejected = applied(&mut store, "Rejected", "2026-11-20");
    store.set_status(&rejected, "rejected", "2026-12-01", "").unwrap();
    let talked = applied(&mut store, "Talked then rejected", "2026-11-01");
    store.set_status(&talked, "interview_1", "2026-11-10", "").unwrap();
    store.set_status(&talked, "rejected", "2026-11-20", "").unwrap();
    let hired = applied(&mut store, "Hired", "2026-10-01");
    store.set_status(&hired, "interview_1", "2026-10-10", "").unwrap();
    store.set_status(&hired, "interview_2", "2026-10-20", "").unwrap();
    store.set_status(&hired, "accepted", "2026-11-01", "").unwrap();
    applied(&mut store, "Silent", "2026-10-07");
    let talking = applied(&mut store, "Talking", "2026-12-01");
    store.set_status(&talking, "interview_1", "2026-12-10", "").unwrap();

    let overview = store.overview("all").unwrap();
    assert_eq!(
        links(&store, &overview),
        expect(&[
            ("applied > interview_1", &["Hired", "Talked then rejected", "Talking"]),
            ("applied > no_reply", &["Silent"]),
            ("applied > open", &["Open"]),
            ("applied > rejected", &["Rejected"]),
            ("interview_1 > interview_2", &["Hired"]),
            ("interview_1 > open", &["Talking"]),
            ("interview_1 > rejected", &["Talked then rejected"]),
            ("interview_2 > accepted", &["Hired"]),
        ])
    );
}

#[test]
fn no_reply_starts_at_60_days_and_leaves_the_status_alone() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    // 59 and 60 days before 16 December.
    applied(&mut store, "Day 59", "2026-10-18");
    let silent = applied(&mut store, "Day 60", "2026-10-17");

    let overview = store.overview("all").unwrap();
    assert_eq!(
        links(&store, &overview),
        expect(&[("applied > no_reply", &["Day 60"]), ("applied > open", &["Day 59"])])
    );
    let app = store.list().unwrap().into_iter().find(|app| app.id == silent).unwrap();
    assert_eq!(app.status, "no_answer");
}

#[test]
fn a_later_interview_counts_the_earlier_ones_even_without_their_dates() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    let id = applied(&mut store, "Straight to the second", "2026-12-01");
    store.set_status(&id, "interview_2", "2026-12-08", "").unwrap();

    let overview = store.overview("all").unwrap();
    assert_eq!(
        links(&store, &overview),
        expect(&[
            ("applied > interview_1", &["Straight to the second"]),
            ("interview_1 > interview_2", &["Straight to the second"]),
            ("interview_2 > open", &["Straight to the second"]),
        ])
    );
}

#[test]
fn the_period_counts_applications_by_their_applied_date() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    applied(&mut store, "This month", "2026-12-01");
    applied(&mut store, "Autumn", "2026-10-01");
    applied(&mut store, "Last year", "2025-06-01");

    let titles = |period: &str| -> Vec<String> {
        let overview = store.overview(period).unwrap();
        let mut all: Vec<String> = links(&store, &overview)
            .into_iter()
            .filter(|(link, _)| link.starts_with("applied >"))
            .flat_map(|(_, titles)| titles)
            .collect();
        all.sort();
        all
    };
    assert_eq!(titles("all"), ["Autumn", "Last year", "This month"]);
    assert_eq!(titles("90"), ["Autumn", "This month"]);
    assert_eq!(titles("30"), ["This month"]);
    assert_eq!(store.overview("7").unwrap_err().to_string(), "Unknown period");
}

#[test]
fn waiting_longest_lists_up_to_five_open_applications_under_60_days_longest_first() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    for (title, date) in [
        ("10 days", "2026-12-06"),
        ("58 days", "2026-10-19"),
        ("20 days", "2026-11-26"),
        ("2 days", "2026-12-14"),
        ("40 days", "2026-11-06"),
        ("30 days", "2026-11-16"),
        ("75 days", "2026-10-02"),
        ("90 days", "2026-09-17"),
    ] {
        applied(&mut store, title, date);
    }
    let answered = applied(&mut store, "Answered", "2026-10-20");
    store.set_status(&answered, "rejected", "", "").unwrap();

    let overview = store.overview("30").unwrap();
    let apps = store.list().unwrap();
    let title = |id: &String| apps.iter().find(|app| &app.id == id).unwrap().job_title.clone();
    let waits: Vec<(String, i64)> = overview.waits.iter().map(|w| (title(&w.id), w.days)).collect();
    assert_eq!(
        waits,
        [("58 days".into(), 58), ("40 days".into(), 40), ("30 days".into(), 30), ("20 days".into(), 20), ("10 days".into(), 10)]
    );
    // Not limited by the period: the longest waits are older than 30 days.
    let mut past: Vec<String> = overview.no_reply.iter().map(title).collect();
    past.sort();
    assert_eq!(past, ["75 days", "90 days"]);
}

#[test]
fn with_no_applications_there_are_no_flows_or_waits() {
    let dir = tempdir().unwrap();
    let store = open(&dir, wednesday());
    let overview = store.overview("all").unwrap();
    assert!(overview.flows.is_empty() && overview.waits.is_empty() && overview.no_reply.is_empty());
}
