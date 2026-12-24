mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::{Fields, Query, Store};

fn applied(store: &mut Store, title: &str, date: &str) -> String {
    store.create(Fields { job_title: title.into(), applied_date: date.into(), ..Default::default() }).unwrap().id
}

/// Wednesday 16 December 2026, 11:00 in Germany.
fn wednesday() -> chrono::DateTime<chrono::Utc> {
    at(2026, 12, 16, 10, 0)
}

#[test]
fn this_week_counts_from_monday_against_the_whole_week_before() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    for (title, date) in [
        ("Monday", "2026-12-14"),
        ("Today", "2026-12-16"),
        ("Last Sunday", "2026-12-13"),
        ("Last Monday", "2026-12-07"),
        ("Last Thursday", "2026-12-10"),
        ("Two weeks ago", "2026-12-06"),
    ] {
        applied(&mut store, title, date);
    }

    let overview = store.overview("all").unwrap();
    assert_eq!((overview.this_week, overview.last_week), (2, 3));
}

#[test]
fn a_new_week_starts_at_midnight_german_time() {
    let dir = tempdir().unwrap();
    // Sunday 23:30 in London is already Monday 00:30 in Germany.
    let mut store = open(&dir, at(2026, 12, 20, 23, 30));
    applied(&mut store, "Sunday", "2026-12-20");
    applied(&mut store, "Monday", "2026-12-21");

    let overview = store.overview("all").unwrap();
    assert_eq!(overview.today, "2026-12-21");
    assert_eq!((overview.this_week, overview.last_week), (1, 1));
}

#[test]
fn the_calendar_runs_from_a_monday_a_year_back_to_today_and_lists_each_days_applications() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    let first = applied(&mut store, "Tester", "2026-12-15");
    let second = applied(&mut store, "Analyst", "2026-12-15");
    applied(&mut store, "Old", "2025-01-10");

    let overview = store.overview("all").unwrap();
    // 51 whole weeks before this one, and this one up to Wednesday.
    assert_eq!(overview.days.len(), 51 * 7 + 3);
    assert_eq!(overview.days.first().unwrap().date, "2025-12-22");
    assert_eq!(overview.days.last().unwrap().date, "2026-12-16");

    let tuesday = overview.days.iter().find(|day| day.date == "2026-12-15").unwrap();
    let mut ids = tuesday.ids.clone();
    ids.sort();
    let mut expected = vec![first, second];
    expected.sort();
    assert_eq!(ids, expected);
    assert_eq!(overview.days.iter().map(|day| day.ids.len()).sum::<usize>(), 2);
}

#[test]
fn an_application_without_an_applied_date_is_left_out_of_week_and_calendar() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    let id = applied(&mut store, "Dated", "2026-12-16");
    // The form fills today's date; an imported record may still have none.
    let mut fields = Fields { job_title: "Dated".into(), ..Default::default() };
    fields.applied_date = String::new();
    store.update(&id, fields).unwrap();

    let overview = store.overview("all").unwrap();
    assert_eq!(overview.this_week, 0);
    assert!(overview.days.iter().all(|day| day.ids.is_empty()));
    assert_eq!(overview.counts.total, 1);
}

#[test]
fn the_five_counters_match_the_lists_counters() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    let a = applied(&mut store, "One", "2026-12-01");
    let b = applied(&mut store, "Two", "2026-12-02");
    applied(&mut store, "Three", "2026-12-03");
    store.set_status(&a, "interview_1", "", "").unwrap();
    store.set_status(&b, "rejected", "", "").unwrap();

    let counts = store.overview("all").unwrap().counts;
    let listed = store.find(&Query::default()).unwrap().counts;
    assert_eq!(
        (counts.total, counts.waiting, counts.interviews, counts.accepted, counts.rejected),
        (listed.total, listed.waiting, listed.interviews, listed.accepted, listed.rejected)
    );
    assert_eq!((counts.total, counts.waiting, counts.interviews, counts.rejected), (3, 1, 1, 1));
}

#[test]
fn with_no_applications_everything_is_zero_and_the_calendar_is_still_there() {
    let dir = tempdir().unwrap();
    let store = open(&dir, wednesday());
    let overview = store.overview("all").unwrap();
    assert_eq!((overview.this_week, overview.last_week, overview.counts.total), (0, 0, 0));
    assert_eq!(overview.days.len(), 51 * 7 + 3);
}
